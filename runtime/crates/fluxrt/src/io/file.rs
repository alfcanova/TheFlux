//! Universal File operations (text, binary, hex, base64, lines — 19 ABI symbols).

use crate::collections::list::{flux_list_build, flux_list_push};
use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_bytes, c_malloc_str, FluxSimdList, FluxSimdRow};
use crate::mem::arena::tls_str_from_bytes;
use std::ffi::{c_char, c_int, c_void};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};

unsafe fn path_str(p: *const c_char) -> Option<String> {
    if p.is_null() || *p == 0 {
        return None;
    }
    Some(String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned())
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_read_file(path: *const c_char) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return tls_str_from_bytes(b"");
    };
    match fs::read(&p) {
        Ok(bytes) => tls_str_from_bytes(&bytes),
        Err(_) => tls_str_from_bytes(b""),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_write_file(
    path: *const c_char,
    content: *const c_char,
) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let bytes = if content.is_null() {
        &[][..]
    } else {
        c_bytes_unchecked(content)
    };
    let _ = fs::write(&p, bytes);
    c_malloc_bytes(bytes)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_append_file(
    path: *const c_char,
    content: *const c_char,
) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let bytes = if content.is_null() {
        &[][..]
    } else {
        c_bytes_unchecked(content)
    };
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&p) {
        let _ = f.write_all(bytes);
    }
    c_malloc_bytes(bytes)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_delete_file(path: *const c_char) -> i64 {
    match path_str(path) {
        Some(p) => if fs::remove_file(&p).is_ok() { 1 } else { 0 },
        None => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_copy_file(src: *const c_char, dst: *const c_char) -> i64 {
    let (Some(s), Some(d)) = (path_str(src), path_str(dst)) else {
        return 0;
    };
    if fs::copy(&s, &d).is_ok() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_move_file(src: *const c_char, dst: *const c_char) -> i64 {
    let (Some(s), Some(d)) = (path_str(src), path_str(dst)) else {
        return 0;
    };
    if fs::rename(&s, &d).is_ok() {
        return 1;
    }
    if fs::copy(&s, &d).is_ok() {
        let _ = fs::remove_file(&s);
        return 1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_file_exists(path: *const c_char) -> i64 {
    let Some(p) = path_str(path) else {
        return 0;
    };
    if fs::File::open(&p).is_ok() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_file_size(path: *const c_char) -> i64 {
    let Some(p) = path_str(path) else {
        return 0;
    };
    match fs::metadata(&p) {
        Ok(m) => m.len() as i64,
        Err(_) => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_read_lines(
    path: *const c_char,
    build: unsafe extern "C" fn(i64, i64) -> *mut c_void,
    push: unsafe extern "C" fn(*mut c_void, i64, i64, *const c_char) -> *mut c_void,
) -> *mut c_void {
    let mut list = build(0, 4);
    let Some(p) = path_str(path) else {
        return list;
    };
    let Ok(f) = fs::File::open(&p) else {
        return list;
    };
    let mut reader = BufReader::new(f);
    let mut buf = Vec::<u8>::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                while matches!(buf.last(), Some(b'\r' | b'\n')) {
                    buf.pop();
                }
                let copy = c_malloc_bytes(&buf);
                list = push(list, 4, 0, copy);
            }
        }
    }
    list
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_read_lines_simple(path: *const c_char) -> *mut c_void {
    flux_std_io_read_lines(path, flux_list_build, flux_list_push)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_write_lines_helper(
    path: *const c_char,
    list: *mut c_void,
    get_len: Option<unsafe extern "C" fn(*mut c_void) -> i64>,
    get_data: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    get_sval: Option<unsafe extern "C" fn(*mut c_void, i64) -> *const c_char>,
    append: c_int,
) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let mut opts = OpenOptions::new();
    opts.create(true).write(true);
    if append != 0 {
        opts.append(true);
    } else {
        opts.truncate(true);
    }
    let Ok(mut f) = opts.open(&p) else {
        return c_malloc_str("");
    };
    let n = match get_len {
        Some(gl) => gl(list),
        None => 0,
    };
    let ldata = match get_data {
        Some(gd) => gd(list),
        None => list,
    };
    let mut out = Vec::<u8>::new();
    for i in 1..=n {
        if let Some(gs) = get_sval {
            let s = gs(ldata, i);
            if !s.is_null() {
                let b = c_bytes_unchecked(s);
                let _ = f.write_all(b);
                out.extend_from_slice(b);
            }
        }
        let _ = f.write_all(b"\n");
        out.push(b'\n');
    }
    c_malloc_bytes(&out)
}

unsafe fn write_or_append_lines(
    path: *const c_char,
    list: *mut c_void,
    append: bool,
) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let mut opts = OpenOptions::new();
    opts.create(true).write(true);
    if append {
        opts.append(true);
    } else {
        opts.truncate(true);
    }
    let Ok(mut f) = opts.open(&p) else {
        return c_malloc_str("");
    };
    let mut out = Vec::<u8>::new();
    if !list.is_null() {
        let lst = list as *const FluxSimdList;
        let n = if (*lst).len > 0 && (*lst).data_ptr != 0 {
            (*lst).len
        } else {
            0
        };
        let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
        for i in 0..n {
            let r = *rows.add(i as usize);
            let ptr_val = if r.sval != 0 { r.sval } else { r.val } as usize;
            if ptr_val >= 0x10000 {
                let b = c_bytes_unchecked(ptr_val as *const c_char);
                let _ = f.write_all(b);
                out.extend_from_slice(b);
            }
            let _ = f.write_all(b"\n");
            out.push(b'\n');
        }
    }
    c_malloc_bytes(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_write_lines(
    path: *const c_char,
    list: *mut c_void,
) -> *mut c_char {
    write_or_append_lines(path, list, false)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_append_lines(
    path: *const c_char,
    list: *mut c_void,
) -> *mut c_char {
    write_or_append_lines(path, list, true)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_read_binary_file(path: *const c_char) -> *mut c_char {
    flux_std_io_read_file(path)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_write_binary_file(
    path: *const c_char,
    content: *const c_char,
) -> *mut c_char {
    flux_std_io_write_file(path, content)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_read_hex_file(path: *const c_char) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let Ok(raw) = fs::read(&p) else {
        return c_malloc_str("");
    };
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = Vec::with_capacity(raw.len() * 2);
    for &b in &raw {
        out.push(HEX[(b >> 4) as usize]);
        out.push(HEX[(b & 0x0F) as usize]);
    }
    c_malloc_bytes(&out)
}

fn hex_nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_write_hex_file(
    path: *const c_char,
    hex_content: *const c_char,
) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let hb = if hex_content.is_null() {
        &[][..]
    } else {
        c_bytes_unchecked(hex_content)
    };
    let out_len = hb.len() / 2;
    let mut raw = Vec::with_capacity(out_len);
    for i in 0..out_len {
        raw.push((hex_nibble(hb[i * 2]) << 4) | hex_nibble(hb[i * 2 + 1]));
    }
    let _ = fs::write(&p, &raw);
    c_malloc_bytes(hb)
}

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_read_base64_file(path: *const c_char) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let Ok(raw) = fs::read(&p) else {
        return c_malloc_str("");
    };
    let mut out = Vec::with_capacity(4 * ((raw.len() + 2) / 3));
    let mut i = 0;
    while i < raw.len() {
        let rem = raw.len() - i;
        let a = raw[i] as u32;
        let b = if rem > 1 { raw[i + 1] as u32 } else { 0 };
        let c = if rem > 2 { raw[i + 2] as u32 } else { 0 };
        let triple = (a << 16) | (b << 8) | c;
        out.push(B64_TABLE[((triple >> 18) & 0x3F) as usize]);
        out.push(B64_TABLE[((triple >> 12) & 0x3F) as usize]);
        out.push(if rem < 2 {
            b'='
        } else {
            B64_TABLE[((triple >> 6) & 0x3F) as usize]
        });
        out.push(if rem < 3 {
            b'='
        } else {
            B64_TABLE[(triple & 0x3F) as usize]
        });
        i += 3;
    }
    c_malloc_bytes(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_io_write_base64_file(
    path: *const c_char,
    b64_content: *const c_char,
) -> *mut c_char {
    let Some(p) = path_str(path) else {
        return c_malloc_str("");
    };
    let inp = if b64_content.is_null() {
        &[][..]
    } else {
        c_bytes_unchecked(b64_content)
    };
    if inp.len() % 4 != 0 {
        return c_malloc_str("");
    }
    let mut out_len = (inp.len() / 4) * 3;
    if inp.ends_with(b"=") {
        out_len = out_len.saturating_sub(1);
    }
    if inp.len() >= 2 && inp[inp.len() - 2] == b'=' {
        out_len = out_len.saturating_sub(1);
    }
    let mut d_table = [-1i32; 256];
    for (idx, &ch) in B64_TABLE.iter().enumerate() {
        d_table[ch as usize] = idx as i32;
    }
    let mut raw = Vec::with_capacity(out_len);
    let mut i = 0;
    while i < inp.len() {
        let a = if inp[i] == b'=' { 0 } else { d_table[inp[i] as usize].max(0) as u32 };
        let b = if inp[i + 1] == b'=' { 0 } else { d_table[inp[i + 1] as usize].max(0) as u32 };
        let c = if inp[i + 2] == b'=' { 0 } else { d_table[inp[i + 2] as usize].max(0) as u32 };
        let d = if inp[i + 3] == b'=' { 0 } else { d_table[inp[i + 3] as usize].max(0) as u32 };
        let triple = (a << 18) | (b << 12) | (c << 6) | d;
        if raw.len() < out_len {
            raw.push(((triple >> 16) & 0xFF) as u8);
        }
        if raw.len() < out_len {
            raw.push(((triple >> 8) & 0xFF) as u8);
        }
        if raw.len() < out_len {
            raw.push((triple & 0xFF) as u8);
        }
        i += 4;
    }
    let _ = fs::write(&p, &raw);
    c_malloc_bytes(inp)
}
