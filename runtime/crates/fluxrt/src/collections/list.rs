//! Dynamic Vector/List, Set-row operations, Tag Ring, Value conversion & Float formatting (62 ABI symbols).

use crate::collections::map::flux_map_to_str;
use crate::core::complex::{flux_complex_to_str, FluxComplex};
use crate::core::panic::panic_str;
use crate::ffi_alloc::{
    c_bytes_unchecked, c_malloc_bytes, c_malloc_str, calloc, format_c_g, free, malloc, parse_c_f64,
    parse_c_i64, realloc, strcmp, strlen, FluxSimdList, FluxSimdRow,
};
use crate::mem::arena::{flux_tls_obj_alloc, flux_tls_str_alloc};
use crate::mem::probe::flux_is_readable_ptr;
use crate::strings::{flux_str_hash, flux_str_len, flux_str_slice};
use std::cell::RefCell;
use std::ffi::{c_char, c_void};
use std::io::{self, Write};
use std::ptr;

pub const FLUX_LIST_OBJ_MAGIC: u64 = 0x464C_5354_4944_5831;
pub const FLUX_MAP_OBJ_MAGIC: u64 = 0x464D_4150_4944_5831;
pub const FLUX_MAX_COLLECTION_CAP: i64 = 16_777_216;
const FLUX_SET_HASH_THRESHOLD: i64 = 8;
const FLUX_FLOAT_RING_SIZE: usize = 16;

#[repr(C)]
struct FluxSetRowIndex {
    slots: *mut i64, // 0 = empty, >0 = row_idx + 1
    elem_hashes: *mut u64,
    bucket_cap: u32, // power of 2
    elem_cap: u32,
}

#[repr(C)]
struct FluxListObj {
    hdr: FluxSimdList,
    magic: u64,
    set_idx: *mut FluxSetRowIndex,
}

#[no_mangle]
pub unsafe extern "C" fn flux_is_collection_ptr(p: *const c_void, expected_kind: i64) -> bool {
    if p.is_null() || ((p as usize) & 7) != 0 {
        return false;
    }
    let has_magic_span =
        flux_is_readable_ptr(p, std::mem::size_of::<FluxSimdList>() + std::mem::size_of::<u64>());
    if !has_magic_span && !flux_is_readable_ptr(p, std::mem::size_of::<FluxSimdList>()) {
        return false;
    }
    let list = p as *const FluxSimdList;
    if expected_kind >= 0 {
        if (*list).kind != expected_kind {
            return false;
        }
    } else if (*list).kind < 0 || (*list).kind > 2 {
        return false;
    }
    if (*list).len < 0 || (*list).len > FLUX_MAX_COLLECTION_CAP {
        return false;
    }
    if (*list).cap <= 0 || (*list).cap < (*list).len || (*list).cap > FLUX_MAX_COLLECTION_CAP {
        return false;
    }
    if (*list).data_ptr != 0 && has_magic_span {
        let mut magic: u64 = 0;
        ptr::copy_nonoverlapping(
            (p as *const u8).add(std::mem::size_of::<FluxSimdList>()),
            &mut magic as *mut u64 as *mut u8,
            std::mem::size_of::<u64>(),
        );
        if ((*list).kind != 2 && magic == FLUX_LIST_OBJ_MAGIC)
            || ((*list).kind == 2 && magic == FLUX_MAP_OBJ_MAGIC)
        {
            return true;
        }
    }
    flux_is_readable_ptr((*list).data_ptr as usize as *const c_void, 1)
}

unsafe fn is_printable_cstr(p: *const c_void) -> bool {
    if !flux_is_readable_ptr(p, 1) {
        return false;
    }
    let s = p as *const u8;
    for c in 0..64usize {
        if c > 0 && ((s.add(c) as usize) & 0xFFF) == 0 {
            if !flux_is_readable_ptr(s.add(c) as *const c_void, 1) {
                return false;
            }
        }
        let ch = *s.add(c);
        if ch == 0 {
            return true;
        }
        if ch < 32 && ch != b'\n' && ch != b'\t' && ch != b'\r' {
            return false;
        }
    }
    true
}

#[no_mangle]
pub unsafe extern "C" fn flux_is_cstr_ptr(p: *const c_void) -> bool {
    is_printable_cstr(p)
}

struct TagRingState {
    last_tag: i64,
    last_val: i64,
    float_ring: [i64; FLUX_FLOAT_RING_SIZE],
    float_head: usize,
    float_count: usize,
    int_ring: [i64; FLUX_FLOAT_RING_SIZE],
    int_head: usize,
    int_count: usize,
}

impl Default for TagRingState {
    fn default() -> Self {
        Self {
            last_tag: -1,
            last_val: 0,
            float_ring: [0; FLUX_FLOAT_RING_SIZE],
            float_head: 0,
            float_count: 0,
            int_ring: [0; FLUX_FLOAT_RING_SIZE],
            int_head: 0,
            int_count: 0,
        }
    }
}

thread_local! {
    static TAG_STATE: RefCell<TagRingState> = RefCell::new(TagRingState::default());
}

fn ring_remove(ring: &mut [i64; FLUX_FLOAT_RING_SIZE], head: &mut usize, count: &mut usize, val: i64) {
    let n = *count;
    if n == 0 {
        return;
    }
    let mask = FLUX_FLOAT_RING_SIZE - 1;
    let start = head.wrapping_sub(n) & mask;
    for i in 0..n {
        let cur = (start + i) & mask;
        if ring[cur] == val {
            for j in i..(n - 1) {
                let dst = (start + j) & mask;
                let src = (start + j + 1) & mask;
                ring[dst] = ring[src];
            }
            *head = head.wrapping_sub(1) & mask;
            *count = n - 1;
            return;
        }
    }
}

fn ring_push(ring: &mut [i64; FLUX_FLOAT_RING_SIZE], head: &mut usize, count: &mut usize, val: i64) {
    let mask = FLUX_FLOAT_RING_SIZE - 1;
    if *count > 0 && ring[head.wrapping_sub(1) & mask] == val {
        return;
    }
    ring_remove(ring, head, count, val);
    ring[*head] = val;
    *head = (*head + 1) & mask;
    if *count < FLUX_FLOAT_RING_SIZE {
        *count += 1;
    }
}

fn ring_contains(ring: &[i64; FLUX_FLOAT_RING_SIZE], head: usize, count: usize, val: i64) -> bool {
    let mask = FLUX_FLOAT_RING_SIZE - 1;
    let mut idx = head;
    for _ in 0..count {
        idx = idx.wrapping_sub(1) & mask;
        if ring[idx] == val {
            return true;
        }
    }
    false
}

#[no_mangle]
pub extern "C" fn flux_set_last_tag(tag: i64, val: i64) {
    TAG_STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if st.last_tag == tag && st.last_val == val {
            return;
        }
        st.last_tag = tag;
        st.last_val = val;
        if tag == 0 || tag >= 4 {
            return;
        }
        let exp = (((val as u64) >> 52) & 0x7FF) as u32;
        if exp == 0 || exp == 0x7FF {
            return;
        }
        let s = &mut *st;
        if tag == 3 {
            ring_remove(&mut s.int_ring, &mut s.int_head, &mut s.int_count, val);
            ring_push(&mut s.float_ring, &mut s.float_head, &mut s.float_count, val);
        } else if tag == 2 || tag == 1 {
            ring_remove(&mut s.float_ring, &mut s.float_head, &mut s.float_count, val);
            if (0x380..=0x47F).contains(&exp) {
                ring_push(&mut s.int_ring, &mut s.int_head, &mut s.int_count, val);
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn flux_get_last_tag(val: i64) -> i64 {
    TAG_STATE.with(|cell| {
        let st = cell.borrow();
        if st.last_tag >= 0 && st.last_val == val {
            return st.last_tag;
        }
        let exp = (((val as u64) >> 52) & 0x7FF) as u32;
        if (0x001..=0x7FE).contains(&exp)
            && ring_contains(&st.float_ring, st.float_head, st.float_count, val)
        {
            return 3;
        }
        if (0x380..=0x47F).contains(&exp)
            && ring_contains(&st.int_ring, st.int_head, st.int_count, val)
        {
            return 2;
        }
        -1
    })
}

#[no_mangle]
pub unsafe extern "C" fn flux_infer_tag(tag: i64, val: i64) -> i64 {
    if tag != 0 {
        return tag;
    }
    if (-0x10000..0x10000).contains(&val) {
        let cached = TAG_STATE.with(|cell| {
            let st = cell.borrow();
            if st.last_tag > 0 && st.last_val == val {
                Some(st.last_tag)
            } else {
                None
            }
        });
        return cached.unwrap_or(2);
    }
    let last_t = flux_get_last_tag(val);
    if last_t == 1 || last_t == 2 || last_t == 3 {
        return last_t;
    }
    let vp = val as usize as *const c_void;
    if flux_is_readable_ptr(vp, 1) {
        if flux_is_collection_ptr(vp, -1) {
            let c = vp as *const FluxSimdList;
            if (*c).kind == 0 {
                return 5;
            }
            if (*c).kind == 1 {
                return 7;
            }
            if (*c).kind == 2 {
                return 6;
            }
        }
        if is_printable_cstr(vp) {
            return 4;
        }
    }
    if last_t > 0 {
        return last_t;
    }
    let exp = (((val as u64) >> 52) & 0x7FF) as u32;
    if (0x380..=0x47F).contains(&exp) {
        return 3;
    }
    2
}

#[no_mangle]
pub unsafe extern "C" fn flux_is_list(p: *mut c_void) -> bool {
    flux_is_collection_ptr(p as *const c_void, 0)
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_build(n: i64, tag: i64) -> *mut c_void {
    if !(0..=FLUX_MAX_COLLECTION_CAP).contains(&n) {
        panic_str(&format!(
            "flux_list_build: invalid size {} (max={})",
            n, FLUX_MAX_COLLECTION_CAP
        ));
    }
    let obj = flux_tls_obj_alloc(std::mem::size_of::<FluxListObj>()) as *mut FluxListObj;
    if obj.is_null() {
        panic_str("flux_list_build: failed to allocate FluxListObj");
    }
    let cap = (n + 1).max(1);
    let alloc_bytes = (cap as usize) * std::mem::size_of::<FluxSimdRow>();
    let d = malloc(alloc_bytes) as *mut FluxSimdRow;
    if d.is_null() {
        panic_str(&format!(
            "flux_list_build: out of memory allocating {} bytes (cap={})",
            alloc_bytes, cap
        ));
    }
    (*obj).hdr = FluxSimdList {
        len: n,
        cap,
        tag,
        data_ptr: d as usize as i64,
        kind: 0,
    };
    (*obj).magic = FLUX_LIST_OBJ_MAGIC;
    (*obj).set_idx = ptr::null_mut();
    &mut (*obj).hdr as *mut FluxSimdList as *mut c_void
}

unsafe fn list_grow(lst: *mut FluxSimdList, min_cap: i64) {
    if lst.is_null() || min_cap <= 0 {
        return;
    }
    if min_cap > FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_list: capacity exceeded (requested={}, max={})",
            min_cap, FLUX_MAX_COLLECTION_CAP
        ));
    }
    if (*lst).cap >= min_cap {
        return;
    }
    let mut new_cap = (*lst).cap.saturating_mul(2);
    if new_cap < min_cap {
        new_cap = min_cap;
    }
    if new_cap > FLUX_MAX_COLLECTION_CAP {
        new_cap = FLUX_MAX_COLLECTION_CAP;
    }
    let alloc_bytes = (new_cap as usize) * std::mem::size_of::<FluxSimdRow>();
    let new_rows = realloc((*lst).data_ptr as usize as *mut c_void, alloc_bytes) as *mut FluxSimdRow;
    if new_rows.is_null() {
        panic_str(&format!(
            "flux_list: out of memory growing to {} bytes (cap={})",
            alloc_bytes, new_cap
        ));
    }
    (*lst).data_ptr = new_rows as usize as i64;
    (*lst).cap = new_cap;
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_create(initial_cap: usize) -> *mut c_void {
    let lst = flux_list_build(0, 0) as *mut FluxSimdList;
    if !lst.is_null() && initial_cap > 1 {
        list_grow(lst, initial_cap as i64);
    }
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_new(initial_cap: i64) -> *mut c_void {
    let cap = if initial_cap > 4 { initial_cap as usize } else { 4 };
    let s = flux_list_create(cap) as *mut FluxSimdList;
    if !s.is_null() {
        (*s).kind = 1;
    }
    s as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_push(
    list: *mut c_void,
    tag: i64,
    ival: i64,
    sval: *const c_char,
) -> *mut c_void {
    if list.is_null() {
        return ptr::null_mut();
    }
    let l = list as *mut FluxSimdList;
    if (*l).len >= FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_list_push: capacity exceeded (requested={}, max={})",
            (*l).len + 1,
            FLUX_MAX_COLLECTION_CAP
        ));
    }
    list_grow(l, (*l).len + 1);
    if (*l).cap < (*l).len + 1 {
        return list;
    }
    let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
    if rows.is_null() {
        return list;
    }
    let n = (*l).len as usize;
    let actual_val = if tag == 4 && !sval.is_null() {
        sval as usize as i64
    } else {
        ival
    };
    let actual_tag = if tag != 0 {
        tag
    } else {
        flux_infer_tag(0, actual_val)
    };
    let r = rows.add(n);
    (*r).tag = actual_tag;
    (*r).val = actual_val;
    (*r).sval = sval as usize as i64;
    (*l).len = (n as i64) + 1;
    list
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_push_val(list: *mut c_void, val: i64) {
    let _ = flux_list_push(list, 2, val, ptr::null());
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_push_tagged(list: *mut c_void, tag: i64, val: i64) {
    let _ = flux_list_push(list, tag, val, ptr::null());
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_push_back_copy(
    src: *mut c_void,
    tag: i64,
    val: i64,
) -> *mut c_void {
    let mut n: i64 = 0;
    let mut src_rows: *const FluxSimdRow = ptr::null();
    let mut src_tag: i64 = 0;
    if !src.is_null() && flux_is_collection_ptr(src as *const c_void, -1) {
        let l = src as *const FluxSimdList;
        n = (*l).len;
        src_tag = (*l).tag;
        src_rows = (*l).data_ptr as usize as *const FluxSimdRow;
    }
    if n >= FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_list_push_back_copy: capacity exceeded (requested={}, max={})",
            n + 1,
            FLUX_MAX_COLLECTION_CAP
        ));
    }
    let res = flux_list_build(n + 1, src_tag) as *mut FluxSimdList;
    if res.is_null() {
        return ptr::null_mut();
    }
    let dst_rows = (*res).data_ptr as usize as *mut FluxSimdRow;
    if !dst_rows.is_null() {
        if n > 0 && !src_rows.is_null() {
            ptr::copy_nonoverlapping(src_rows, dst_rows, n as usize);
        }
        let actual_tag = if tag != 0 {
            tag
        } else {
            flux_infer_tag(0, val)
        };
        let slot = dst_rows.add(n as usize);
        (*slot).tag = actual_tag;
        (*slot).val = val;
        (*slot).sval = if actual_tag == 4 { val } else { 0 };
    }
    res as *mut c_void
}

#[inline]
unsafe fn list_get_val_impl(list: *mut c_void, index: i64) -> i64 {
    if list.is_null() || (list as usize) < 0x10000 {
        flux_set_last_tag(0, 0);
        return 0;
    }
    let has_magic_span = flux_is_readable_ptr(
        list as *const c_void,
        std::mem::size_of::<FluxSimdList>() + std::mem::size_of::<u64>(),
    );
    if !has_magic_span
        && !flux_is_readable_ptr(list as *const c_void, std::mem::size_of::<FluxSimdList>())
    {
        flux_set_last_tag(0, 0);
        return 0;
    }
    let l = list as *const FluxSimdList;
    if ((*l).kind != 0 && (*l).kind != 1) || (*l).len <= 0 || (*l).len > FLUX_MAX_COLLECTION_CAP {
        flux_set_last_tag(0, 0);
        return 0;
    }
    let mut trusted_list = false;
    if has_magic_span {
        let mut magic: u64 = 0;
        ptr::copy_nonoverlapping(
            (list as *const u8).add(std::mem::size_of::<FluxSimdList>()),
            &mut magic as *mut u64 as *mut u8,
            std::mem::size_of::<u64>(),
        );
        trusted_list = magic == FLUX_LIST_OBJ_MAGIC;
    }
    if index >= 1 && index <= (*l).len {
        let rows = (*l).data_ptr as usize as *const FluxSimdRow;
        if rows.is_null()
            || (!trusted_list
                && !flux_is_readable_ptr(
                    rows as *const c_void,
                    (index as usize) * std::mem::size_of::<FluxSimdRow>(),
                ))
        {
            flux_set_last_tag(0, 0);
            return 0;
        }
        let r = *rows.add((index - 1) as usize);
        flux_set_last_tag(r.tag, r.val);
        return r.val;
    }
    if index == 0 && (*l).len > 0 {
        let rows = (*l).data_ptr as usize as *const FluxSimdRow;
        if rows.is_null()
            || (!trusted_list
                && !flux_is_readable_ptr(
                    rows as *const c_void,
                    std::mem::size_of::<FluxSimdRow>(),
                ))
        {
            flux_set_last_tag(0, 0);
            return 0;
        }
        let r = *rows;
        flux_set_last_tag(r.tag, r.val);
        return r.val;
    }
    flux_set_last_tag(0, 0);
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_get_val(list: *mut c_void, index: i64) -> i64 {
    list_get_val_impl(list, index)
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_get_val_fast(list: *mut c_void, index: i64) -> i64 {
    list_get_val_impl(list, index)
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_get_i64_trusted(list: *mut c_void, index: i64) -> i64 {
    if list.is_null() {
        return 0;
    }
    let l = list as *const FluxSimdList;
    if index >= 1 && index <= (*l).len {
        let rows = (*l).data_ptr as usize as *const FluxSimdRow;
        if !rows.is_null() {
            return (*rows.add((index - 1) as usize)).val;
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_set_i64_trusted(list: *mut c_void, index: i64, val: i64) {
    if list.is_null() || index < 1 {
        return;
    }
    if index > FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_list_set_i64_trusted: index {} exceeds max {}",
            index, FLUX_MAX_COLLECTION_CAP
        ));
    }
    let l = list as *mut FluxSimdList;
    if index > (*l).len {
        flux_list_set(list, index, val);
        return;
    }
    let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
    if !rows.is_null() {
        (*rows.add((index - 1) as usize)).val = val;
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_set(list: *mut c_void, index: i64, val: i64) {
    if list.is_null() || index < 0 {
        return;
    }
    if index > FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_list_set: index {} exceeds max {}",
            index, FLUX_MAX_COLLECTION_CAP
        ));
    }
    let l = list as *mut FluxSimdList;
    if index >= 1 && index <= (*l).len {
        let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
        if !rows.is_null() {
            (*rows.add((index - 1) as usize)).val = val;
        }
        return;
    }
    if index == 0 && (*l).len > 0 {
        let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
        if !rows.is_null() {
            (*rows).val = val;
        }
        return;
    }
    if index > (*l).len {
        list_grow(l, index);
        if (*l).cap < index {
            return;
        }
        let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
        if !rows.is_null() {
            for i in (*l).len..index {
                let r = rows.add(i as usize);
                (*r).tag = 2;
                (*r).val = 0;
                (*r).sval = 0;
            }
            (*rows.add((index - 1) as usize)).val = val;
            (*l).len = index;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_set_tagged(list: *mut c_void, index: i64, tag: i64, val: i64) {
    if list.is_null() || index < 0 {
        return;
    }
    if index > FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_list_set_tagged: index {} exceeds max {}",
            index, FLUX_MAX_COLLECTION_CAP
        ));
    }
    let l = list as *mut FluxSimdList;
    let actual_tag = if tag != 0 {
        tag
    } else {
        flux_infer_tag(0, val)
    };
    if index >= 1 && index <= (*l).len {
        let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
        if !rows.is_null() {
            let r = rows.add((index - 1) as usize);
            (*r).tag = actual_tag;
            (*r).val = val;
        }
        return;
    }
    if index == 0 && (*l).len > 0 {
        let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
        if !rows.is_null() {
            (*rows).tag = actual_tag;
            (*rows).val = val;
        }
        return;
    }
    if index > (*l).len {
        list_grow(l, index);
        if (*l).cap < index {
            return;
        }
        let rows = (*l).data_ptr as usize as *mut FluxSimdRow;
        if !rows.is_null() {
            for i in (*l).len..index {
                let r = rows.add(i as usize);
                (*r).tag = 2;
                (*r).val = 0;
                (*r).sval = 0;
            }
            let r = rows.add((index - 1) as usize);
            (*r).tag = actual_tag;
            (*r).val = val;
            (*l).len = index;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_slice(list: *mut c_void, mut start: i64, mut end: i64) -> *mut c_void {
    if list.is_null() {
        return flux_list_build(0, 0);
    }
    let l = list as *const FluxSimdList;
    if start < 1 {
        start = 1;
    }
    if end <= 0 || end > (*l).len {
        end = (*l).len;
    }
    if start > end || start > (*l).len {
        return flux_list_build(0, (*l).tag);
    }
    let count = (end - start + 1).min(FLUX_MAX_COLLECTION_CAP);
    let sub = flux_list_build(count, (*l).tag) as *mut FluxSimdList;
    if sub.is_null() {
        return flux_list_build(0, (*l).tag);
    }
    let src_rows = (*l).data_ptr as usize as *const FluxSimdRow;
    let dst_rows = (*sub).data_ptr as usize as *mut FluxSimdRow;
    if !src_rows.is_null() && !dst_rows.is_null() {
        ptr::copy_nonoverlapping(src_rows.add((start - 1) as usize), dst_rows, count as usize);
    }
    sub as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_len(list: *mut c_void) -> i64 {
    if list.is_null()
        || !flux_is_readable_ptr(list as *const c_void, std::mem::size_of::<FluxSimdList>())
    {
        return 0;
    }
    let l = list as *const FluxSimdList;
    if (*l).kind < 0 || (*l).kind > 2 {
        return 0;
    }
    (*l).len
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_len_fast(list: *mut c_void) -> i64 {
    if list.is_null()
        || (list as usize) < 0x10000
        || !flux_is_readable_ptr(list as *const c_void, std::mem::size_of::<FluxSimdList>())
    {
        return 0;
    }
    let l = list as *const FluxSimdList;
    if (*l).kind != 0 && (*l).kind != 1 {
        return 0;
    }
    if (*l).len < 0 || (*l).len > FLUX_MAX_COLLECTION_CAP {
        return 0;
    }
    (*l).len
}

#[no_mangle]
pub unsafe extern "C" fn flux_collection_len(p: *const c_void) -> i64 {
    if p.is_null() {
        return 0;
    }
    if ((p as usize) & 7) == 0 && flux_is_readable_ptr(p, std::mem::size_of::<FluxSimdList>()) {
        let l = p as *const FluxSimdList;
        if (*l).kind >= 0
            && (*l).kind <= 2
            && (*l).len >= 0
            && (*l).len <= FLUX_MAX_COLLECTION_CAP
            && (*l).cap > 0
            && (*l).cap >= (*l).len
            && (*l).cap <= FLUX_MAX_COLLECTION_CAP
        {
            return (*l).len;
        }
    }
    flux_str_len(p as *const c_char)
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_contains(list: *mut c_void, val: i64) -> i64 {
    if list.is_null()
        || !flux_is_readable_ptr(list as *const c_void, std::mem::size_of::<FluxSimdList>())
    {
        return 0;
    }
    let l = list as *const FluxSimdList;
    let rows = (*l).data_ptr as usize as *const FluxSimdRow;
    if rows.is_null() {
        return 0;
    }
    for i in 0..(*l).len {
        if flux_val_equals((*rows.add(i as usize)).val, val) {
            return 1;
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_print(p: *mut c_void) {
    let s = flux_list_to_str(p);
    let mut out = io::stdout().lock();
    if !s.is_null() {
        let _ = out.write_all(c_bytes_unchecked(s));
        let _ = out.write_all(b"\n");
        let _ = out.flush();
        free(s as *mut c_void);
    } else {
        let _ = out.write_all(b"[]\n");
        let _ = out.flush();
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_val_to_str(val: i64) -> *mut c_char {
    let last_t = flux_get_last_tag(val);
    if val == 0 && last_t == 0 {
        return c_malloc_str("None");
    }
    if last_t == 1 && (val == 0 || val == 1) {
        return c_malloc_str(if val != 0 { "true" } else { "false" });
    }
    if last_t == 2 {
        return c_malloc_str(&format!("{}", val));
    }
    if last_t == 3 {
        return flux_float_to_str(f64::from_bits(val as u64));
    }
    let vp = val as usize as *const c_void;
    if flux_is_collection_ptr(vp, -1) {
        let list = vp as *const FluxSimdList;
        if (*list).kind == 0 {
            return flux_list_to_str(val as usize as *mut c_void);
        }
        if (*list).kind == 1 {
            return flux_set_to_str(val as usize as *mut c_void);
        }
        if (*list).kind == 2 {
            return flux_map_to_str(val as usize as *mut c_void);
        }
    }
    if is_printable_cstr(vp) {
        let s = vp as *const c_char;
        let slen = strlen(s);
        if slen <= 500_000_000 {
            return c_malloc_bytes(std::slice::from_raw_parts(s as *const u8, slen));
        }
    }
    if last_t != 2 {
        let exp = (((val as u64) >> 52) & 0x7FF) as u32;
        if (0x380..=0x47F).contains(&exp) {
            return flux_float_to_str(f64::from_bits(val as u64));
        }
    }
    c_malloc_str(&format!("{}", val))
}

#[no_mangle]
pub unsafe extern "C" fn flux_val_print(val: i64) {
    let s = flux_val_to_str(val);
    let mut out = io::stdout().lock();
    if !s.is_null() {
        let _ = out.write_all(c_bytes_unchecked(s));
        let _ = out.write_all(b"\n");
        let _ = out.flush();
        free(s as *mut c_void);
    } else {
        let _ = out.write_all(b"\n");
        let _ = out.flush();
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_to_str_bracket(
    p: *mut c_void,
    open_ch: c_char,
    close_ch: c_char,
) -> *mut c_char {
    if p.is_null() {
        let b = [open_ch as u8, close_ch as u8];
        return c_malloc_bytes(&b);
    }
    if !flux_is_readable_ptr(p as *const c_void, std::mem::size_of::<FluxSimdList>()) {
        return c_malloc_str(&format!("{}", p as usize as i64));
    }
    let list = p as *const FluxSimdList;
    if !flux_is_readable_ptr((*list).data_ptr as usize as *const c_void, 1)
        || (*list).len < 0
        || (*list).len > FLUX_MAX_COLLECTION_CAP
    {
        return c_malloc_str(&format!("{}", p as usize as i64));
    }
    let rows = (*list).data_ptr as usize as *const FluxSimdRow;
    let mut out = Vec::<u8>::with_capacity(256);
    out.push(open_ch as u8);

    for i in 0..(*list).len {
        if i > 0 {
            out.extend_from_slice(b", ");
        }
        let r = *rows.add(i as usize);
        let tag = r.tag;
        let val = r.val;
        let vp = val as usize as *const c_void;

        if tag == 5 && flux_is_collection_ptr(vp, 0) {
            let s = flux_list_to_str(val as usize as *mut c_void);
            if !s.is_null() {
                out.extend_from_slice(c_bytes_unchecked(s));
                free(s as *mut c_void);
            } else {
                out.extend_from_slice(b"[]");
            }
        } else if tag == 6 && flux_is_collection_ptr(vp, 2) {
            let s = flux_map_to_str(val as usize as *mut c_void);
            if !s.is_null() {
                out.extend_from_slice(c_bytes_unchecked(s));
                free(s as *mut c_void);
            } else {
                out.extend_from_slice(b"{}");
            }
        } else if tag == 7
            && (flux_is_collection_ptr(vp, 1) || flux_is_collection_ptr(vp, 0))
        {
            let s = flux_set_to_str(val as usize as *mut c_void);
            if !s.is_null() {
                out.extend_from_slice(c_bytes_unchecked(s));
                free(s as *mut c_void);
            } else {
                out.extend_from_slice(b"{}");
            }
        } else if (tag == 10 || tag == 8) && flux_is_readable_ptr(vp, 16) {
            let s = flux_complex_to_str(val as usize as *const FluxComplex);
            if !s.is_null() {
                out.extend_from_slice(c_bytes_unchecked(s));
                free(s as *mut c_void);
            } else {
                out.extend_from_slice(b"0.0 + 0.0i");
            }
        } else if tag == 4 {
            if !flux_is_readable_ptr(vp, 1) {
                out.extend_from_slice(format!("{}", val).as_bytes());
            } else {
                out.extend_from_slice(c_bytes_unchecked(vp as *const c_char));
            }
        } else if tag == 3 {
            let s = flux_float_to_str(f64::from_bits(val as u64));
            if !s.is_null() {
                out.extend_from_slice(c_bytes_unchecked(s));
                free(s as *mut c_void);
            } else {
                out.extend_from_slice(b"0.0");
            }
        } else if tag == 1 {
            out.extend_from_slice(if val != 0 { b"true" } else { b"false" });
        } else if flux_is_collection_ptr(vp, -1) {
            let sub = vp as *const FluxSimdList;
            let (s, fallback): (*mut c_char, &[u8]) = if (*sub).kind == 0 {
                (flux_list_to_str(val as usize as *mut c_void), b"[]")
            } else if (*sub).kind == 1 {
                (flux_set_to_str(val as usize as *mut c_void), b"{}")
            } else {
                (flux_map_to_str(val as usize as *mut c_void), b"{}")
            };
            if !s.is_null() {
                out.extend_from_slice(c_bytes_unchecked(s));
                free(s as *mut c_void);
            } else {
                out.extend_from_slice(fallback);
            }
        } else if is_printable_cstr(vp) {
            out.extend_from_slice(c_bytes_unchecked(vp as *const c_char));
        } else {
            out.extend_from_slice(format!("{}", val).as_bytes());
        }
    }
    out.push(close_ch as u8);
    c_malloc_bytes(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_to_str(p: *mut c_void) -> *mut c_char {
    flux_list_to_str_bracket(p, b'[' as c_char, b']' as c_char)
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_to_str(p: *mut c_void) -> *mut c_char {
    flux_list_to_str_bracket(p, b'{' as c_char, b'}' as c_char)
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_print(p: *mut c_void) {
    let s = flux_set_to_str(p);
    if !s.is_null() {
        let mut out = io::stdout().lock();
        let _ = out.write_all(c_bytes_unchecked(s));
        let _ = out.write_all(b"\n");
        let _ = out.flush();
        free(s as *mut c_void);
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_extend(dst: *mut c_void, src: *mut c_void) -> *mut c_void {
    if dst.is_null() && src.is_null() {
        return flux_list_build(0, 0);
    }
    if dst.is_null() {
        return src;
    }
    if src.is_null() {
        return dst;
    }
    let d = dst as *mut FluxSimdList;
    let s = src as *const FluxSimdList;
    if (*s).len == 0 {
        return dst;
    }
    let need = (*d).len + (*s).len;
    if need > FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_list_extend: capacity exceeded (requested={}, max={})",
            need, FLUX_MAX_COLLECTION_CAP
        ));
    }
    list_grow(d, need);
    if (*d).cap < need {
        return dst;
    }
    let d_rows = (*d).data_ptr as usize as *mut FluxSimdRow;
    let s_rows = (*s).data_ptr as usize as *const FluxSimdRow;
    if !d_rows.is_null() && !s_rows.is_null() {
        ptr::copy_nonoverlapping(s_rows, d_rows.add((*d).len as usize), (*s).len as usize);
        (*d).len = need;
    }
    dst
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_concat(a: *mut c_void, b: *mut c_void) -> *mut c_void {
    let na = if !a.is_null() && flux_is_collection_ptr(a as *const c_void, -1) {
        (*(a as *const FluxSimdList)).len
    } else {
        0
    };
    let nb = if !b.is_null() && flux_is_collection_ptr(b as *const c_void, -1) {
        (*(b as *const FluxSimdList)).len
    } else {
        0
    };
    let cap = (na + nb).max(4) as usize;
    let res = flux_list_create(cap);
    if res.is_null() {
        return ptr::null_mut();
    }
    if !a.is_null() && flux_is_collection_ptr(a as *const c_void, -1) {
        flux_list_extend(res, a);
    }
    if !b.is_null() && flux_is_collection_ptr(b as *const c_void, -1) {
        flux_list_extend(res, b);
    }
    res
}

#[no_mangle]
pub unsafe extern "C" fn flux_slice(p: *mut c_void, start: i64, end: i64) -> *mut c_void {
    if p.is_null() {
        return flux_list_build(0, 0);
    }
    if flux_is_collection_ptr(p as *const c_void, 0) {
        return flux_list_slice(p, start, end);
    }
    if flux_is_readable_ptr(p as *const c_void, 1) {
        return flux_str_slice(p as *const c_char, start, end) as *mut c_void;
    }
    flux_list_build(0, 0)
}

#[inline]
fn mix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

unsafe fn set_hash_elem(tag: i64, val: i64) -> (u64, bool) {
    if tag == 4 && flux_is_readable_ptr(val as usize as *const c_void, 1) {
        let h = 0xA5A5_0000_0000_0000u64 | (flux_str_hash(val as usize as *const c_char) as u64);
        (h, true)
    } else {
        let h = mix64((tag as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (val as u64));
        (h, false)
    }
}

unsafe fn as_list_obj(l: *mut FluxSimdList) -> *mut FluxListObj {
    if l.is_null() || ((*l).kind != 0 && (*l).kind != 1) {
        return ptr::null_mut();
    }
    let obj = l as *mut FluxListObj;
    if (*obj).magic == FLUX_LIST_OBJ_MAGIC {
        obj
    } else {
        ptr::null_mut()
    }
}

unsafe fn set_index_rehash(obj: *mut FluxListObj, new_bcap: u32) -> bool {
    if obj.is_null() {
        return false;
    }
    let l = &(*obj).hdr;
    let need_ecap = if l.cap > 16 { l.cap as u32 } else { 16u32 };
    let mut idx = (*obj).set_idx;
    let rows = l.data_ptr as usize as *const FluxSimdRow;
    if idx.is_null() {
        idx = calloc(1, std::mem::size_of::<FluxSetRowIndex>()) as *mut FluxSetRowIndex;
        if idx.is_null() {
            return false;
        }
        (*idx).elem_cap = need_ecap;
        (*idx).elem_hashes = malloc((need_ecap as usize) * std::mem::size_of::<u64>()) as *mut u64;
        if (*idx).elem_hashes.is_null() {
            free(idx as *mut c_void);
            return false;
        }
        for i in 0..l.len {
            let h = if !rows.is_null() {
                let r = *rows.add(i as usize);
                set_hash_elem(r.tag, r.val).0
            } else {
                0
            };
            *(*idx).elem_hashes.add(i as usize) = h;
        }
        (*obj).set_idx = idx;
    } else if need_ecap > (*idx).elem_cap {
        let nh = realloc(
            (*idx).elem_hashes as *mut c_void,
            (need_ecap as usize) * std::mem::size_of::<u64>(),
        ) as *mut u64;
        if nh.is_null() {
            return false;
        }
        (*idx).elem_hashes = nh;
        (*idx).elem_cap = need_ecap;
    }

    let new_slots = calloc(new_bcap as usize, std::mem::size_of::<i64>()) as *mut i64;
    if new_slots.is_null() {
        return false;
    }
    let mask = new_bcap - 1;
    for i in 0..l.len {
        let mut pos = ((*(*idx).elem_hashes.add(i as usize)) as u32) & mask;
        while *new_slots.add(pos as usize) != 0 {
            pos = (pos + 1) & mask;
        }
        *new_slots.add(pos as usize) = i + 1;
    }
    free((*idx).slots as *mut c_void);
    (*idx).slots = new_slots;
    (*idx).bucket_cap = new_bcap;
    true
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_add_tagged(set: *mut c_void, mut tag: i64, val: i64) {
    if set.is_null() {
        return;
    }
    if tag == 0 {
        tag = flux_infer_tag(0, val);
    }
    let l = set as *mut FluxSimdList;
    if (*l).len >= FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_set_add_tagged: capacity exceeded (requested={}, max={})",
            (*l).len + 1,
            FLUX_MAX_COLLECTION_CAP
        ));
    }
    let rows = (*l).data_ptr as usize as *const FluxSimdRow;
    let obj = as_list_obj(l);

    if !obj.is_null()
        && !(*obj).set_idx.is_null()
        && !(*(*obj).set_idx).slots.is_null()
        && (*(*obj).set_idx).bucket_cap > 0
        && !rows.is_null()
    {
        let (h, is_cstr) = set_hash_elem(tag, val);
        let idx = (*obj).set_idx;
        let mask = (*idx).bucket_cap - 1;
        let mut pos = (h as u32) & mask;
        loop {
            let sv = *(*idx).slots.add(pos as usize);
            if sv == 0 {
                break;
            }
            let eidx = (sv - 1) as usize;
            if *(*idx).elem_hashes.add(eidx) == h {
                let r = *rows.add(eidx);
                if r.tag == tag && r.val == val {
                    return;
                }
                if is_cstr
                    && r.tag == 4
                    && flux_is_readable_ptr(r.val as usize as *const c_void, 1)
                    && strcmp(
                        r.val as usize as *const c_char,
                        val as usize as *const c_char,
                    ) == 0
                {
                    return;
                }
            }
            pos = (pos + 1) & mask;
        }
        let n = (*l).len;
        flux_list_push_tagged(set, tag, val);
        if (*l).len == n + 1 {
            if (n as u32) >= (*idx).elem_cap {
                let nc = if (*l).cap > 16 { (*l).cap as u32 } else { 16u32 };
                let nh = realloc(
                    (*idx).elem_hashes as *mut c_void,
                    (nc as usize) * std::mem::size_of::<u64>(),
                ) as *mut u64;
                if nh.is_null() {
                    return;
                }
                (*idx).elem_hashes = nh;
                (*idx).elem_cap = nc;
            }
            *(*idx).elem_hashes.add(n as usize) = h;
            if (*l).len * 10 >= ((*idx).bucket_cap as i64) * 7 {
                set_index_rehash(obj, (*idx).bucket_cap * 2);
            } else {
                let mut p2 = (h as u32) & mask;
                while *(*idx).slots.add(p2 as usize) != 0 {
                    p2 = (p2 + 1) & mask;
                }
                *(*idx).slots.add(p2 as usize) = n + 1;
            }
        }
        return;
    }

    if !rows.is_null() {
        let is_cstr = tag == 4 && flux_is_readable_ptr(val as usize as *const c_void, 1);
        for i in 0..(*l).len {
            let r = *rows.add(i as usize);
            if r.tag == tag && r.val == val {
                return;
            }
            if is_cstr
                && r.tag == 4
                && flux_is_readable_ptr(r.val as usize as *const c_void, 1)
                && strcmp(
                    r.val as usize as *const c_char,
                    val as usize as *const c_char,
                ) == 0
            {
                return;
            }
            if flux_val_equals(r.val, val) {
                return;
            }
        }
    }
    flux_list_push_tagged(set, tag, val);
    if !obj.is_null() && (*obj).set_idx.is_null() && (*l).len > FLUX_SET_HASH_THRESHOLD {
        let mut bcap: u32 = 32;
        while (bcap as i64) * 7 < (*l).len * 10 {
            bcap *= 2;
        }
        set_index_rehash(obj, bcap);
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_to_set(src: *mut c_void) -> *mut c_void {
    if src.is_null() {
        return flux_set_new(4);
    }
    if !flux_is_collection_ptr(src as *const c_void, -1) {
        let d = flux_set_new(4);
        let v = src as usize as i64;
        flux_set_add_tagged(d, flux_infer_tag(0, v), v);
        return d;
    }
    let s = src as *const FluxSimdList;
    let d = flux_set_new((*s).len.max(4));
    let s_rows = (*s).data_ptr as usize as *const FluxSimdRow;
    if !s_rows.is_null() && !d.is_null() {
        for i in 0..(*s).len {
            let r = *s_rows.add(i as usize);
            flux_set_add_tagged(d, r.tag, r.val);
        }
    }
    d
}

#[no_mangle]
pub unsafe extern "C" fn flux_val_to_float(val: i64) -> f64 {
    if val == 0 {
        return 0.0;
    }
    let last_t = flux_get_last_tag(val);
    if last_t == 3 {
        return f64::from_bits(val as u64);
    }
    if last_t == 2 || last_t == 1 {
        return val as f64;
    }
    let vp = val as usize as *const c_void;
    if !flux_is_collection_ptr(vp, -1) && is_printable_cstr(vp) {
        return parse_c_f64(c_bytes_unchecked(vp as *const c_char));
    }
    let exp = (((val as u64) >> 52) & 0x7FF) as u32;
    if (0x380..=0x47F).contains(&exp) {
        return f64::from_bits(val as u64);
    }
    val as f64
}

#[no_mangle]
pub unsafe extern "C" fn flux_val_to_int(val: i64) -> i64 {
    if val == 0 {
        return 0;
    }
    let last_t = flux_get_last_tag(val);
    if last_t == 2 || last_t == 1 {
        return val;
    }
    if last_t == 3 {
        return f64::from_bits(val as u64) as i64;
    }
    let vp = val as usize as *const c_void;
    if !flux_is_collection_ptr(vp, -1) && is_printable_cstr(vp) {
        return parse_c_i64(c_bytes_unchecked(vp as *const c_char));
    }
    let exp = (((val as u64) >> 52) & 0x7FF) as u32;
    if (0x380..=0x47F).contains(&exp) {
        return f64::from_bits(val as u64) as i64;
    }
    val
}

#[no_mangle]
pub unsafe extern "C" fn flux_val_to_list(val: i64) -> *mut c_void {
    let vp = val as usize as *const c_void;
    if flux_is_collection_ptr(vp, 0) || flux_is_collection_ptr(vp, 1) {
        return val as usize as *mut c_void;
    }
    let lst = flux_list_create(4);
    flux_list_push_tagged(lst, flux_infer_tag(0, val), val);
    lst
}

#[no_mangle]
pub unsafe extern "C" fn flux_val_equals(a: i64, b: i64) -> bool {
    if a == b {
        return true;
    }
    let pa = a as usize as *const c_void;
    let pb = b as usize as *const c_void;
    let ca_list = flux_is_collection_ptr(pa, 0) || flux_is_collection_ptr(pa, 1);
    let cb_list = flux_is_collection_ptr(pb, 0) || flux_is_collection_ptr(pb, 1);
    if ca_list && cb_list {
        let la = pa as *const FluxSimdList;
        let lb = pb as *const FluxSimdList;
        if (*la).len != (*lb).len {
            return false;
        }
        let ra = (*la).data_ptr as usize as *const FluxSimdRow;
        let rb = (*lb).data_ptr as usize as *const FluxSimdRow;
        if ra.is_null() || rb.is_null() {
            return (*la).len == 0;
        }
        for i in 0..(*la).len {
            if !flux_val_equals((*ra.add(i as usize)).val, (*rb.add(i as usize)).val) {
                return false;
            }
        }
        return true;
    }
    let ca_map = flux_is_collection_ptr(pa, 2);
    let cb_map = flux_is_collection_ptr(pb, 2);
    if ca_map && cb_map {
        let sa = flux_map_to_str(a as usize as *mut c_void);
        let sb = flux_map_to_str(b as usize as *mut c_void);
        let eq = !sa.is_null() && !sb.is_null() && strcmp(sa, sb) == 0;
        if !sa.is_null() {
            free(sa as *mut c_void);
        }
        if !sb.is_null() {
            free(sb as *mut c_void);
        }
        return eq;
    }
    if !ca_list && !ca_map && !cb_list && !cb_map && is_printable_cstr(pa) && is_printable_cstr(pb)
    {
        return strcmp(pa as *const c_char, pb as *const c_char) == 0;
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn flux_val_compare(a: i64, b: i64) -> i64 {
    if a == b {
        return 0;
    }
    let pa = a as usize as *const c_void;
    let pb = b as usize as *const c_void;
    let ca_col = flux_is_collection_ptr(pa, -1);
    let cb_col = flux_is_collection_ptr(pb, -1);
    if !ca_col && !cb_col && is_printable_cstr(pa) && is_printable_cstr(pb) {
        let cmp = strcmp(pa as *const c_char, pb as *const c_char);
        return if cmp < 0 {
            -1
        } else if cmp > 0 {
            1
        } else {
            0
        };
    }
    let ea = (((a as u64) >> 52) & 0x7FF) as u32;
    let eb = (((b as u64) >> 52) & 0x7FF) as u32;
    if flux_get_last_tag(a) == 3
        || flux_get_last_tag(b) == 3
        || (0x380..=0x47F).contains(&ea)
        || (0x380..=0x47F).contains(&eb)
    {
        let da = flux_val_to_float(a);
        let db = flux_val_to_float(b);
        return if da < db {
            -1
        } else if da > db {
            1
        } else {
            0
        };
    }
    let ia = flux_val_to_int(a);
    let ib = flux_val_to_int(b);
    if ia < ib {
        -1
    } else if ia > ib {
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_collection_is_empty(col: *mut c_void) -> i64 {
    if col.is_null() || !flux_is_collection_ptr(col as *const c_void, -1) {
        return 1;
    }
    if (*(col as *const FluxSimdList)).len == 0 {
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_collection_contains(col: *mut c_void, val: i64) -> i64 {
    flux_list_contains(col, val)
}

#[no_mangle]
pub unsafe extern "C" fn flux_collection_clear_all(_col: *mut c_void) -> *mut c_void {
    flux_list_create(4)
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_union(lhs: *mut c_void, rhs: *mut c_void) -> *mut c_void {
    let d = flux_list_to_set(lhs);
    if !rhs.is_null() && flux_is_collection_ptr(rhs as *const c_void, -1) {
        let r = rhs as *const FluxSimdList;
        let r_rows = (*r).data_ptr as usize as *const FluxSimdRow;
        if !r_rows.is_null() {
            for i in 0..(*r).len {
                let row = *r_rows.add(i as usize);
                flux_set_add_tagged(d, row.tag, row.val);
            }
        }
    }
    d
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_intersect(lhs: *mut c_void, rhs: *mut c_void) -> *mut c_void {
    let d = flux_set_new(4);
    if !lhs.is_null()
        && flux_is_collection_ptr(lhs as *const c_void, -1)
        && !rhs.is_null()
        && flux_is_collection_ptr(rhs as *const c_void, -1)
    {
        let l = lhs as *const FluxSimdList;
        let l_rows = (*l).data_ptr as usize as *const FluxSimdRow;
        if !l_rows.is_null() {
            for i in 0..(*l).len {
                let row = *l_rows.add(i as usize);
                if flux_list_contains(rhs, row.val) != 0 {
                    flux_set_add_tagged(d, row.tag, row.val);
                }
            }
        }
    }
    d
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_difference(lhs: *mut c_void, rhs: *mut c_void) -> *mut c_void {
    let d = flux_set_new(4);
    if !lhs.is_null() && flux_is_collection_ptr(lhs as *const c_void, -1) {
        let l = lhs as *const FluxSimdList;
        let l_rows = (*l).data_ptr as usize as *const FluxSimdRow;
        if !l_rows.is_null() {
            for i in 0..(*l).len {
                let row = *l_rows.add(i as usize);
                if rhs.is_null() || flux_list_contains(rhs, row.val) == 0 {
                    flux_set_add_tagged(d, row.tag, row.val);
                }
            }
        }
    }
    d
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_symmetric_difference(
    lhs: *mut c_void,
    rhs: *mut c_void,
) -> *mut c_void {
    let d = flux_set_difference(lhs, rhs);
    if !rhs.is_null() && flux_is_collection_ptr(rhs as *const c_void, -1) {
        let r = rhs as *const FluxSimdList;
        let r_rows = (*r).data_ptr as usize as *const FluxSimdRow;
        if !r_rows.is_null() {
            for i in 0..(*r).len {
                let row = *r_rows.add(i as usize);
                if lhs.is_null() || flux_list_contains(lhs, row.val) == 0 {
                    flux_set_add_tagged(d, row.tag, row.val);
                }
            }
        }
    }
    d
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_include(items: *mut c_void, val: i64) -> *mut c_void {
    let d = flux_list_to_set(items);
    flux_set_add_tagged(d, flux_infer_tag(0, val), val);
    d
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_exclude(items: *mut c_void, val: i64) -> *mut c_void {
    let d = flux_set_new(4);
    if !items.is_null() && flux_is_collection_ptr(items as *const c_void, -1) {
        let l = items as *const FluxSimdList;
        let rows = (*l).data_ptr as usize as *const FluxSimdRow;
        if !rows.is_null() {
            for i in 0..(*l).len {
                let row = *rows.add(i as usize);
                if !flux_val_equals(row.val, val) {
                    flux_set_add_tagged(d, row.tag, row.val);
                }
            }
        }
    }
    d
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_is_subset(lhs: *mut c_void, rhs: *mut c_void) -> i64 {
    if lhs.is_null() || !flux_is_collection_ptr(lhs as *const c_void, -1) {
        return 1;
    }
    let l = lhs as *const FluxSimdList;
    if (*l).len == 0 {
        return 1;
    }
    if rhs.is_null() || !flux_is_collection_ptr(rhs as *const c_void, -1) {
        return 0;
    }
    let rows = (*l).data_ptr as usize as *const FluxSimdRow;
    if rows.is_null() {
        return 1;
    }
    for i in 0..(*l).len {
        if flux_list_contains(rhs, (*rows.add(i as usize)).val) == 0 {
            return 0;
        }
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_is_superset(lhs: *mut c_void, rhs: *mut c_void) -> i64 {
    flux_set_is_subset(rhs, lhs)
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_is_disjoint(lhs: *mut c_void, rhs: *mut c_void) -> i64 {
    if lhs.is_null()
        || rhs.is_null()
        || !flux_is_collection_ptr(lhs as *const c_void, -1)
        || !flux_is_collection_ptr(rhs as *const c_void, -1)
    {
        return 1;
    }
    let l = lhs as *const FluxSimdList;
    let rows = (*l).data_ptr as usize as *const FluxSimdRow;
    if rows.is_null() {
        return 1;
    }
    for i in 0..(*l).len {
        if flux_list_contains(rhs, (*rows.add(i as usize)).val) != 0 {
            return 0;
        }
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_float_to_str(d: f64) -> *mut c_char {
    if d == 0.0 {
        return c_malloc_str(if d.is_sign_negative() { "-0.0" } else { "0.0" });
    }
    if d.is_finite() {
        let iv = d as i64;
        if (iv as f64) == d && d > -1e16 && d < 1e16 {
            return c_malloc_str(&format!("{}.0", iv));
        }
        let dbits = d.to_bits();
        let mut chosen = String::new();
        for prec in 15..=17 {
            chosen = format_c_g(d, prec);
            if prec < 17 {
                if let Ok(parsed) = chosen.parse::<f64>() {
                    if parsed.to_bits() == dbits {
                        break;
                    }
                }
            }
        }
        if !chosen.contains('.') && !chosen.contains('e') && !chosen.contains('E') {
            chosen.push_str(".0");
        }
        c_malloc_str(&chosen)
    } else {
        c_malloc_str(&format_c_g(d, 17))
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_float_print(d: f64) {
    let s = flux_float_to_str(d);
    if !s.is_null() {
        let mut out = io::stdout().lock();
        let _ = out.write_all(c_bytes_unchecked(s));
        let _ = out.write_all(b"\n");
        let _ = out.flush();
        free(s as *mut c_void);
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_dataflow_join(
    a1_tag: i64,
    a1_val: i64,
    a2_tag: i64,
    a2_val: i64,
) -> *mut c_void {
    let res = flux_list_create(8);
    if a1_tag == 5 || flux_is_collection_ptr(a1_val as usize as *const c_void, 0) {
        let l1 = a1_val as usize as *const FluxSimdList;
        let rows = (*l1).data_ptr as usize as *const FluxSimdRow;
        if !rows.is_null() {
            for i in 0..(*l1).len {
                let r = *rows.add(i as usize);
                flux_list_push_tagged(res, r.tag, r.val);
            }
        }
    } else if a1_tag != 0 || a1_val != 0 {
        flux_list_push_tagged(res, a1_tag, a1_val);
    }

    if a2_tag == 5 || flux_is_collection_ptr(a2_val as usize as *const c_void, 0) {
        let l2 = a2_val as usize as *const FluxSimdList;
        let rows = (*l2).data_ptr as usize as *const FluxSimdRow;
        if !rows.is_null() {
            for i in 0..(*l2).len {
                let r = *rows.add(i as usize);
                flux_list_push_tagged(res, r.tag, r.val);
            }
        }
    } else if a2_tag != 0 || a2_val != 0 {
        flux_list_push_tagged(res, a2_tag, a2_val);
    }
    res
}

#[no_mangle]
pub unsafe extern "C" fn flux_str_join(list_ptr: *mut c_void, sep: *const c_char) -> *mut c_char {
    if list_ptr.is_null() || !flux_is_collection_ptr(list_ptr as *const c_void, 0) {
        return c_malloc_str("");
    }
    let lst = list_ptr as *const FluxSimdList;
    let n = (*lst).len;
    if n <= 0 || (*lst).data_ptr == 0 {
        return c_malloc_str("");
    }
    let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
    let sep_bytes = if sep.is_null() {
        &[][..]
    } else {
        c_bytes_unchecked(sep)
    };
    let n_usize = n as usize;
    let mut lens = Vec::with_capacity(n_usize);
    let mut total = sep_bytes.len().saturating_mul(n_usize - 1);
    for i in 0..n_usize {
        let s = (*rows.add(i)).val as usize as *const c_char;
        if s.is_null() || (s as usize) < 0x10000 {
            lens.push(0usize);
        } else {
            let sl = strlen(s);
            lens.push(sl);
            total += sl;
        }
    }
    let out = flux_tls_str_alloc(total + 1) as *mut u8;
    if out.is_null() {
        return c_malloc_str("");
    }
    let mut dst = out;
    for i in 0..n_usize {
        if i > 0 && !sep_bytes.is_empty() {
            ptr::copy_nonoverlapping(sep_bytes.as_ptr(), dst, sep_bytes.len());
            dst = dst.add(sep_bytes.len());
        }
        let sl = lens[i];
        if sl > 0 {
            let s = (*rows.add(i)).val as usize as *const u8;
            ptr::copy_nonoverlapping(s, dst, sl);
            dst = dst.add(sl);
        }
    }
    *dst = 0;
    out as *mut c_char
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_to_list(src: *mut c_void) -> *mut c_void {
    let res = flux_list_create(16);
    if src.is_null() || res.is_null() {
        return res;
    }
    if flux_is_collection_ptr(src as *const c_void, 0)
        || flux_is_collection_ptr(src as *const c_void, 1)
    {
        let l = src as *const FluxSimdList;
        let rows = (*l).data_ptr as usize as *const FluxSimdRow;
        if !rows.is_null() {
            for i in 0..(*l).len {
                let r = *rows.add(i as usize);
                flux_list_push_tagged(res, r.tag, r.val);
            }
        }
    }
    res
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_runtime_get_type_name_val(val: i64) -> *const c_char {
    let ltag = flux_get_last_tag(val);
    if val == 0 && ltag == 1 {
        return b"bool\0".as_ptr() as *const c_char;
    }
    match flux_infer_tag(0, val) {
        1 => b"bool\0".as_ptr() as *const c_char,
        3 => b"float64\0".as_ptr() as *const c_char,
        4 => b"string\0".as_ptr() as *const c_char,
        5 => b"list\0".as_ptr() as *const c_char,
        6 => b"map\0".as_ptr() as *const c_char,
        7 => b"set\0".as_ptr() as *const c_char,
        _ => b"int64\0".as_ptr() as *const c_char,
    }
}
