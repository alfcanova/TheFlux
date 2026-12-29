//! String operations, TLS UTF-8 cursor cache, arena-backed multi-concat & LLVM escaping (13 ABI symbols).

use crate::ffi_alloc::{c_malloc_str, strcmp, strlen};
use crate::mem::arena::{flux_tls_str_alloc, flux_tls_str_dup, tls_str_from_bytes};
use crate::mem::probe::{flux_is_immortal_ptr, flux_is_readable_ptr};
use std::cell::RefCell;
use std::ffi::{c_char, c_int, c_void};
use std::ptr;

#[no_mangle]
pub unsafe extern "C" fn flux_str_concat(a: *const c_char, b: *const c_char) -> *mut c_char {
    let _buf_a;
    let _buf_b;

    let sa: &[u8] = if a.is_null() {
        b""
    } else if !flux_is_readable_ptr(a as *const c_void, 1) {
        _buf_a = format!("{}", a as isize);
        _buf_a.as_bytes()
    } else {
        std::slice::from_raw_parts(a as *const u8, strlen(a))
    };

    let sb: &[u8] = if b.is_null() {
        b""
    } else if !flux_is_readable_ptr(b as *const c_void, 1) {
        _buf_b = format!("{}", b as isize);
        _buf_b.as_bytes()
    } else {
        std::slice::from_raw_parts(b as *const u8, strlen(b))
    };

    let total = sa.len() + sb.len();
    let res = flux_tls_str_alloc(total + 1) as *mut u8;
    if res.is_null() {
        return ptr::null_mut();
    }
    if !sa.is_empty() {
        ptr::copy_nonoverlapping(sa.as_ptr(), res, sa.len());
    }
    if !sb.is_empty() {
        ptr::copy_nonoverlapping(sb.as_ptr(), res.add(sa.len()), sb.len());
    }
    *res.add(total) = 0;
    res as *mut c_char
}

#[no_mangle]
pub unsafe extern "C" fn flux_rt_str_slice(
    s: *const c_char,
    mut start: i64,
    mut end: i64,
) -> *mut c_char {
    if s.is_null() || !flux_is_readable_ptr(s as *const c_void, 1) {
        return tls_str_from_bytes(b"");
    }
    let len = strlen(s) as i64;
    if start < 0 {
        start = 0;
    }
    if end > len {
        end = len;
    }
    if start >= end {
        return tls_str_from_bytes(b"");
    }
    let slice_len = (end - start) as usize;
    let bytes = std::slice::from_raw_parts((s as *const u8).add(start as usize), slice_len);
    tls_str_from_bytes(bytes)
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_len(s: *const c_char) -> i64 {
    if !s.is_null() && flux_is_readable_ptr(s as *const c_void, 1) {
        strlen(s) as i64
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_string_byte_length(s: *const c_char) -> i64 {
    flux_str_len(s)
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_utf8_len(s: *const c_char) -> i64 {
    if s.is_null() {
        return 0;
    }
    let mut count: i64 = 0;
    let mut p = s as *const u8;
    while *p != 0 {
        if (*p & 0xC0) != 0x80 {
            count += 1;
        }
        p = p.add(1);
    }
    count
}

#[derive(Copy, Clone)]
struct FluxUtf8Cursor {
    ptr: usize,
    byte_len: usize,
    cp_len: i64,
    is_ascii: bool,
    head_sig: u64,
    tail_sig: u64,
    last_cp: i64,
    last_byte: usize,
    last_used: u64,
}

impl Default for FluxUtf8Cursor {
    fn default() -> Self {
        Self {
            ptr: 0,
            byte_len: 0,
            cp_len: 0,
            is_ascii: true,
            head_sig: 0,
            tail_sig: 0,
            last_cp: 0,
            last_byte: 0,
            last_used: 0,
        }
    }
}

const FLUX_UTF8_CACHE_SLOTS: usize = 8;

struct Utf8CacheState {
    slots: [FluxUtf8Cursor; FLUX_UTF8_CACHE_SLOTS],
    clock: u64,
}

thread_local! {
    static UTF8_CACHE: RefCell<Utf8CacheState> = RefCell::new(Utf8CacheState {
        slots: [FluxUtf8Cursor::default(); FLUX_UTF8_CACHE_SLOTS],
        clock: 0,
    });
}

#[inline]
unsafe fn compute_sigs(p: *const u8, blen: usize) -> (u64, u64) {
    let mut h: u64 = 0;
    let mut t: u64 = 0;
    let hcopy = blen.min(8);
    if hcopy > 0 {
        ptr::copy_nonoverlapping(p, &mut h as *mut u64 as *mut u8, hcopy);
    }
    if blen > 0 {
        let tcopy = blen.min(8);
        ptr::copy_nonoverlapping(p.add(blen - tcopy), &mut t as *mut u64 as *mut u8, tcopy);
    }
    (h, t)
}

unsafe fn utf8_cursor_match(p: *const c_char) -> Option<usize> {
    if p.is_null() {
        return None;
    }
    let p_addr = p as usize;
    let pu = p as *const u8;
    UTF8_CACHE.with(|cell| {
        let mut st = cell.borrow_mut();
        for i in 0..FLUX_UTF8_CACHE_SLOTS {
            if st.slots[i].ptr == p_addr {
                let blen = st.slots[i].byte_len;
                let imm = flux_is_immortal_ptr(p as *const c_void, blen + 1);
                if !imm {
                    let edge = blen.min(8);
                    if !flux_is_readable_ptr(p as *const c_void, if edge > 0 { edge } else { 1 }) {
                        continue;
                    }
                    if !flux_is_readable_ptr(pu.add(blen - edge) as *const c_void, edge + 1) {
                        continue;
                    }
                }
                let (hsig, tsig) = compute_sigs(pu, blen);
                if hsig == st.slots[i].head_sig && tsig == st.slots[i].tail_sig && *pu.add(blen) == 0 {
                    st.clock += 1;
                    st.slots[i].last_used = st.clock;
                    return Some(i);
                }
            }
        }
        None
    })
}

unsafe fn utf8_cursor_populate(p: *const c_char) -> Option<usize> {
    if p.is_null() || !flux_is_readable_ptr(p as *const c_void, 1) {
        return None;
    }
    let pu = p as *const u8;
    let mut u = pu;
    let mut cp: i64 = 0;
    let mut ascii = true;
    let mut first_byte: usize = 0;
    let mut found_first = false;
    while *u != 0 {
        let c = *u;
        if c >= 0x80 {
            ascii = false;
        }
        if (c & 0xC0) != 0x80 {
            if !found_first {
                first_byte = (u as usize) - (pu as usize);
                found_first = true;
            }
            cp += 1;
        }
        u = u.add(1);
    }
    let blen = (u as usize) - (pu as usize);
    let (hsig, tsig) = compute_sigs(pu, blen);

    Some(UTF8_CACHE.with(|cell| {
        let mut st = cell.borrow_mut();
        let mut victim = 0usize;
        let mut min_used = st.slots[0].last_used;
        for i in 0..FLUX_UTF8_CACHE_SLOTS {
            if st.slots[i].ptr == 0 {
                victim = i;
                break;
            }
            if st.slots[i].last_used < min_used {
                min_used = st.slots[i].last_used;
                victim = i;
            }
        }
        st.clock += 1;
        st.slots[victim] = FluxUtf8Cursor {
            ptr: p as usize,
            byte_len: blen,
            cp_len: cp,
            is_ascii: ascii,
            head_sig: hsig,
            tail_sig: tsig,
            last_cp: 1,
            last_byte: first_byte,
            last_used: st.clock,
        };
        victim
    }))
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_char_len(s: *const c_char) -> i64 {
    if s.is_null() || !flux_is_readable_ptr(s as *const c_void, 1) {
        return 0;
    }
    if let Some(idx) = utf8_cursor_match(s) {
        return UTF8_CACHE.with(|c| c.borrow().slots[idx].cp_len);
    }
    let u = s as *const u8;
    let mut cp: i64 = 0;
    let mut i: usize = 0;
    while *u.add(i) != 0 && i < 64 {
        if (*u.add(i) & 0xC0) != 0x80 {
            cp += 1;
        }
        i += 1;
    }
    if *u.add(i) == 0 {
        return cp;
    }
    if let Some(idx) = utf8_cursor_populate(s) {
        return UTF8_CACHE.with(|c| c.borrow().slots[idx].cp_len);
    }
    while *u.add(i) != 0 {
        if (*u.add(i) & 0xC0) != 0x80 {
            cp += 1;
        }
        i += 1;
    }
    cp
}

unsafe fn str_slice_uncached(p: *const c_char, s: i64, e: i64) -> *mut c_char {
    let u = p as *const u8;
    let mut cur: i64 = 0;
    let mut start_byte: usize = 0;
    let mut end_byte: usize = 0;
    let mut start_found = false;
    let mut pos: usize = 0;
    while *u.add(pos) != 0 {
        if (*u.add(pos) & 0xC0) != 0x80 {
            cur += 1;
            if !start_found && cur == s {
                start_byte = pos;
                start_found = true;
            } else if start_found && e > 0 && cur > e {
                end_byte = pos;
                break;
            }
        }
        pos += 1;
    }
    if !start_found {
        return tls_str_from_bytes(b"");
    }
    if end_byte == 0 {
        end_byte = pos;
    }
    if start_byte >= end_byte {
        return tls_str_from_bytes(b"");
    }
    let len = end_byte - start_byte;
    tls_str_from_bytes(std::slice::from_raw_parts(u.add(start_byte), len))
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_slice(p: *const c_char, mut s: i64, mut e: i64) -> *mut c_char {
    if p.is_null() || !flux_is_readable_ptr(p as *const c_void, 1) {
        return tls_str_from_bytes(b"");
    }
    if s <= 0 && e <= 0 && s == e {
        return tls_str_from_bytes(b"");
    }
    if s < 1 {
        s = 1;
    }
    if e > 0 && s > e {
        return tls_str_from_bytes(b"");
    }

    let u = p as *const u8;
    // Single-pass fast path: ASCII <= 64 bytes or UTF-8 with s, e <= 64
    if s <= 64 && e <= 64 {
        let mut i: usize = 0;
        let mut ascii = true;
        while i < 64 && *u.add(i) != 0 {
            if *u.add(i) >= 0x80 {
                ascii = false;
                break;
            }
            i += 1;
        }
        if (e > 0
            && (e < i as i64
                || (e == i as i64 && (*u.add(i) == 0 || (*u.add(i) & 0xC0) != 0x80))))
            || (ascii && *u.add(i) == 0)
        {
            let total = i as i64;
            let ee = if e <= 0 || e > total { total } else { e };
            if s > ee {
                return tls_str_from_bytes(b"");
            }
            let start_byte = (s - 1) as usize;
            let len = (ee - s + 1) as usize;
            return tls_str_from_bytes(std::slice::from_raw_parts(u.add(start_byte), len));
        }
        if e > 0 {
            let mut cur = i as i64;
            let mut start_byte: usize = 0;
            let mut end_byte: usize = 0;
            let mut start_found = false;
            if s <= cur {
                start_byte = (s - 1) as usize;
                start_found = true;
            }
            let mut pos = i;
            while *u.add(pos) != 0 {
                if (*u.add(pos) & 0xC0) != 0x80 {
                    cur += 1;
                    if !start_found && cur == s {
                        start_byte = pos;
                        start_found = true;
                    } else if start_found && cur > e {
                        end_byte = pos;
                        break;
                    }
                }
                pos += 1;
            }
            if !start_found {
                return tls_str_from_bytes(b"");
            }
            if end_byte == 0 {
                end_byte = pos;
            }
            if start_byte >= end_byte {
                return tls_str_from_bytes(b"");
            }
            let len = end_byte - start_byte;
            return tls_str_from_bytes(std::slice::from_raw_parts(u.add(start_byte), len));
        }
    }

    let slot_idx = match utf8_cursor_match(p).or_else(|| utf8_cursor_populate(p)) {
        Some(idx) => idx,
        None => return str_slice_uncached(p, s, e),
    };

    let (start_byte, end_byte) = UTF8_CACHE.with(|cell| {
        let mut st = cell.borrow_mut();
        let c = &mut st.slots[slot_idx];
        if e <= 0 || e > c.cp_len {
            e = c.cp_len;
        }
        if s > c.cp_len || s > e {
            return (0usize, 0usize);
        }
        if c.is_ascii {
            return ((s - 1) as usize, e as usize);
        }
        let blen = c.byte_len;
        let mut cur = c.last_cp;
        let mut idx = c.last_byte;

        if s >= cur {
            while cur < s && idx < blen {
                idx += 1;
                while idx < blen && (*u.add(idx) & 0xC0) == 0x80 {
                    idx += 1;
                }
                cur += 1;
            }
        } else if (cur - s) < s {
            while cur > s && idx > 0 {
                idx -= 1;
                while idx > 0 && (*u.add(idx) & 0xC0) == 0x80 {
                    idx -= 1;
                }
                cur -= 1;
            }
        } else {
            cur = 1;
            idx = 0;
            while idx < blen && (*u.add(idx) & 0xC0) == 0x80 {
                idx += 1;
            }
            while cur < s && idx < blen {
                idx += 1;
                while idx < blen && (*u.add(idx) & 0xC0) == 0x80 {
                    idx += 1;
                }
                cur += 1;
            }
        }

        c.last_cp = cur;
        c.last_byte = idx;
        let sb = idx;

        let mut eidx = idx;
        let mut rem = e - s + 1;
        while rem > 0 && eidx < blen {
            eidx += 1;
            while eidx < blen && (*u.add(eidx) & 0xC0) == 0x80 {
                eidx += 1;
            }
            rem -= 1;
        }
        (sb, eidx)
    });

    if start_byte >= end_byte {
        return tls_str_from_bytes(b"");
    }
    let len = end_byte - start_byte;
    tls_str_from_bytes(std::slice::from_raw_parts(u.add(start_byte), len))
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_compare(a: *const c_char, b: *const c_char) -> c_int {
    let pa = if !a.is_null() && flux_is_readable_ptr(a as *const c_void, 1) {
        a
    } else {
        b"\0".as_ptr() as *const c_char
    };
    let pb = if !b.is_null() && flux_is_readable_ptr(b as *const c_void, 1) {
        b
    } else {
        b"\0".as_ptr() as *const c_char
    };
    strcmp(pa, pb)
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_equals(a: *const c_char, b: *const c_char) -> bool {
    flux_str_compare(a, b) == 0
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_hash(s: *const c_char) -> u32 {
    if s.is_null() || !flux_is_readable_ptr(s as *const c_void, 1) {
        return 0;
    }
    let mut hash: u32 = 2166136261u32;
    let mut p = s as *const u8;
    while *p != 0 {
        hash ^= *p as u32;
        hash = hash.wrapping_mul(16777619u32);
        p = p.add(1);
    }
    hash
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_string_llvm_escape(s: *const c_char) -> *mut c_char {
    if s.is_null() || !flux_is_readable_ptr(s as *const c_void, 1) {
        return flux_tls_str_dup(b"\0".as_ptr() as *const c_char);
    }
    let len = strlen(s);
    let res = flux_tls_str_alloc(len * 4 + 1) as *mut u8;
    if res.is_null() {
        return ptr::null_mut();
    }
    let src = std::slice::from_raw_parts(s as *const u8, len);
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut d = res;
    for &c in src {
        match c {
            b'\\' => {
                *d = b'\\';
                *d.add(1) = b'5';
                *d.add(2) = b'C';
                d = d.add(3);
            }
            b'"' => {
                *d = b'\\';
                *d.add(1) = b'2';
                *d.add(2) = b'2';
                d = d.add(3);
            }
            b'\n' => {
                *d = b'\\';
                *d.add(1) = b'0';
                *d.add(2) = b'A';
                d = d.add(3);
            }
            b'\r' => {
                *d = b'\\';
                *d.add(1) = b'0';
                *d.add(2) = b'D';
                d = d.add(3);
            }
            b'\t' => {
                *d = b'\\';
                *d.add(1) = b'0';
                *d.add(2) = b'9';
                d = d.add(3);
            }
            c if c < 32 || c >= 127 => {
                *d = b'\\';
                *d.add(1) = HEX[(c >> 4) as usize];
                *d.add(2) = HEX[(c & 0x0F) as usize];
                d = d.add(3);
            }
            _ => {
                *d = c;
                d = d.add(1);
            }
        }
    }
    *d = 0;
    res as *mut c_char
}

#[inline]
unsafe fn safe_str_slice<'a>(s: *const c_char) -> &'a [u8] {
    if s.is_null() || (s as usize) < 0x10000 {
        return &[];
    }
    std::slice::from_raw_parts(s as *const u8, strlen(s))
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_concat3(
    a: *const c_char,
    b: *const c_char,
    c: *const c_char,
) -> *mut c_char {
    let sa = safe_str_slice(a);
    let sb = safe_str_slice(b);
    let sc = safe_str_slice(c);
    let total = sa.len() + sb.len() + sc.len();
    let out = flux_tls_str_alloc(total + 1) as *mut u8;
    if out.is_null() {
        return c_malloc_str("");
    }
    let mut dst = out;
    if !sa.is_empty() {
        ptr::copy_nonoverlapping(sa.as_ptr(), dst, sa.len());
        dst = dst.add(sa.len());
    }
    if !sb.is_empty() {
        ptr::copy_nonoverlapping(sb.as_ptr(), dst, sb.len());
        dst = dst.add(sb.len());
    }
    if !sc.is_empty() {
        ptr::copy_nonoverlapping(sc.as_ptr(), dst, sc.len());
        dst = dst.add(sc.len());
    }
    *dst = 0;
    out as *mut c_char
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_concat4(
    a: *const c_char,
    b: *const c_char,
    c: *const c_char,
    d: *const c_char,
) -> *mut c_char {
    let sa = safe_str_slice(a);
    let sb = safe_str_slice(b);
    let sc = safe_str_slice(c);
    let sd = safe_str_slice(d);
    let total = sa.len() + sb.len() + sc.len() + sd.len();
    let out = flux_tls_str_alloc(total + 1) as *mut u8;
    if out.is_null() {
        return c_malloc_str("");
    }
    let mut dst = out;
    if !sa.is_empty() {
        ptr::copy_nonoverlapping(sa.as_ptr(), dst, sa.len());
        dst = dst.add(sa.len());
    }
    if !sb.is_empty() {
        ptr::copy_nonoverlapping(sb.as_ptr(), dst, sb.len());
        dst = dst.add(sb.len());
    }
    if !sc.is_empty() {
        ptr::copy_nonoverlapping(sc.as_ptr(), dst, sc.len());
        dst = dst.add(sc.len());
    }
    if !sd.is_empty() {
        ptr::copy_nonoverlapping(sd.as_ptr(), dst, sd.len());
        dst = dst.add(sd.len());
    }
    *dst = 0;
    out as *mut c_char
}
