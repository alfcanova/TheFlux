//! Real Low-Level Memory, Buffer, Endianness & OS Dynamic Library ABI (`flux_low_*`, 22 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, calloc, free, realloc};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::ffi::{c_char, c_void};
use std::ptr;
use std::sync::{Mutex, OnceLock};

struct MemBlock {
    ptr: *mut u8,
    cap: usize,
}

struct BufBlock {
    data: *mut u8,
    len: usize,
    cap: usize,
}

struct LowRegistry {
    mem_blocks: HashMap<usize, MemBlock>,
    buf_blocks: HashMap<usize, Box<BufBlock>>,
    live_dylibs: HashMap<usize, usize>,
    last_dylib_err: String,
}

// Raw pointers stored inside LowRegistry are strictly synchronized under its Mutex
// and point exclusively to heap memory owned by `low.rs` (`calloc`/`realloc`/`free`)
// or OS module handles managed by LoadLibrary/dlopen.
unsafe impl Send for LowRegistry {}

impl LowRegistry {
    fn new() -> Self {
        Self {
            mem_blocks: HashMap::new(),
            buf_blocks: HashMap::new(),
            live_dylibs: HashMap::new(),
            last_dylib_err: String::new(),
        }
    }
}

static LOW_REG: OnceLock<Mutex<LowRegistry>> = OnceLock::new();

fn reg() -> &'static Mutex<LowRegistry> {
    LOW_REG.get_or_init(|| Mutex::new(LowRegistry::new()))
}

fn lock_reg() -> std::sync::MutexGuard<'static, LowRegistry> {
    match reg().lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    }
}

unsafe fn read_le_int(base: *const u8, off: usize, width: usize) -> i64 {
    let p = base.add(off);
    match width {
        1 => *p as i64,
        2 => u16::from_le_bytes([*p, *p.add(1)]) as i64,
        4 => u32::from_le_bytes([*p, *p.add(1), *p.add(2), *p.add(3)]) as i64,
        8 => i64::from_le_bytes([
            *p,
            *p.add(1),
            *p.add(2),
            *p.add(3),
            *p.add(4),
            *p.add(5),
            *p.add(6),
            *p.add(7),
        ]),
        _ => 0,
    }
}

unsafe fn write_le_int(base: *mut u8, off: usize, width: usize, value: i64) {
    let p = base.add(off);
    match width {
        1 => {
            *p = (value & 0xFF) as u8;
        }
        2 => {
            let b = (value as u16).to_le_bytes();
            ptr::copy_nonoverlapping(b.as_ptr(), p, 2);
        }
        4 => {
            let b = (value as u32).to_le_bytes();
            ptr::copy_nonoverlapping(b.as_ptr(), p, 4);
        }
        8 => {
            let b = value.to_le_bytes();
            ptr::copy_nonoverlapping(b.as_ptr(), p, 8);
        }
        _ => {}
    }
}

fn valid_width(width: i64) -> Option<usize> {
    match width {
        1 | 2 | 4 | 8 => Some(width as usize),
        _ => None,
    }
}

fn push_hex_upper(out: &mut String, byte: u8) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    out.push(HEX[(byte >> 4) as usize] as char);
    out.push(HEX[(byte & 0x0F) as usize] as char);
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

// =============================================================================
// 1. Managed Real Heap Blocks (`flux_low_mem_*`)
// =============================================================================

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_alloc(size: i64) -> i64 {
    if size < 0 {
        return 0;
    }
    let cap = size as usize;
    let alloc_bytes = cap.max(1);
    let ptr = calloc(1, alloc_bytes) as *mut u8;
    if ptr.is_null() {
        return 0;
    }
    let handle = ptr as usize;
    let mut g = lock_reg();
    g.mem_blocks.insert(handle, MemBlock { ptr, cap });
    handle as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_free(handle: i64) -> i64 {
    if handle <= 0 {
        return 0;
    }
    let key = handle as usize;
    let block = {
        let mut g = lock_reg();
        g.mem_blocks.remove(&key)
    };
    match block {
        Some(b) => {
            free(b.ptr as *mut c_void);
            1
        }
        None => 0,
    }
}

pub(crate) unsafe fn remove_mem_block_if_tracked(addr: usize) -> bool {
    let block = {
        let mut g = lock_reg();
        g.mem_blocks.remove(&addr)
    };
    if let Some(b) = block {
        free(b.ptr as *mut c_void);
        true
    } else {
        false
    }
}

#[no_mangle]
pub extern "C" fn flux_low_mem_ptr(handle: i64) -> i64 {
    if handle <= 0 {
        return 0;
    }
    let key = handle as usize;
    let g = lock_reg();
    if let Some(b) = g.mem_blocks.get(&key) {
        b.ptr as usize as i64
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_peek(handle: i64, offset: i64, width: i64) -> i64 {
    if handle <= 0 || offset < 0 {
        return 0;
    }
    let Some(w) = valid_width(width) else {
        return 0;
    };
    let off = offset as usize;
    let Some(end) = off.checked_add(w) else {
        return 0;
    };
    let g = lock_reg();
    let Some(b) = g.mem_blocks.get(&(handle as usize)) else {
        return 0;
    };
    if end > b.cap {
        return 0;
    }
    read_le_int(b.ptr, off, w)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_poke(
    handle: i64,
    offset: i64,
    width: i64,
    value: i64,
) -> i64 {
    if handle <= 0 {
        return 0;
    }
    let g = lock_reg();
    let Some(b) = g.mem_blocks.get(&(handle as usize)) else {
        return 0;
    };
    if offset >= 0 {
        if let Some(w) = valid_width(width) {
            let off = offset as usize;
            if let Some(end) = off.checked_add(w) {
                if end <= b.cap {
                    write_le_int(b.ptr, off, w, value);
                }
            }
        }
    }
    handle
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_copy(
    src_h: i64,
    src_off: i64,
    dst_h: i64,
    dst_off: i64,
    count: i64,
) -> i64 {
    if dst_h <= 0 {
        return 0;
    }
    let g = lock_reg();
    let Some(dst_b) = g.mem_blocks.get(&(dst_h as usize)) else {
        return 0;
    };
    if count <= 0 || src_h <= 0 || src_off < 0 || dst_off < 0 {
        return dst_h;
    }
    if src_h == dst_h && src_off == dst_off {
        return dst_h;
    }
    let Some(src_b) = g.mem_blocks.get(&(src_h as usize)) else {
        return dst_h;
    };
    let n = count as usize;
    let soff = src_off as usize;
    let doff = dst_off as usize;
    let (Some(send), Some(dend)) = (soff.checked_add(n), doff.checked_add(n)) else {
        return dst_h;
    };
    if send > src_b.cap || dend > dst_b.cap {
        return dst_h;
    }
    ptr::copy(src_b.ptr.add(soff), dst_b.ptr.add(doff), n);
    dst_h
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_set(
    dst_h: i64,
    dst_off: i64,
    byte_val: i64,
    count: i64,
) -> i64 {
    if dst_h <= 0 {
        return 0;
    }
    let g = lock_reg();
    let Some(dst_b) = g.mem_blocks.get(&(dst_h as usize)) else {
        return 0;
    };
    if count <= 0 || dst_off < 0 {
        return dst_h;
    }
    let doff = dst_off as usize;
    let n = count as usize;
    if let Some(end) = doff.checked_add(n) {
        if end <= dst_b.cap {
            ptr::write_bytes(dst_b.ptr.add(doff), (byte_val & 0xFF) as u8, n);
        }
    }
    dst_h
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_cmp(
    a_h: i64,
    a_off: i64,
    b_h: i64,
    b_off: i64,
    count: i64,
) -> i64 {
    if count <= 0 || a_h <= 0 || b_h <= 0 || a_off < 0 || b_off < 0 {
        return 0;
    }
    if a_h == b_h && a_off == b_off {
        return 0;
    }
    let g = lock_reg();
    let (Some(ab), Some(bb)) = (
        g.mem_blocks.get(&(a_h as usize)),
        g.mem_blocks.get(&(b_h as usize)),
    ) else {
        return 0;
    };
    let n = count as usize;
    let aoff = a_off as usize;
    let boff = b_off as usize;
    let (Some(aend), Some(bend)) = (aoff.checked_add(n), boff.checked_add(n)) else {
        return 0;
    };
    if aend > ab.cap || bend > bb.cap {
        return 0;
    }
    let sa = std::slice::from_raw_parts(ab.ptr.add(aoff), n);
    let sb = std::slice::from_raw_parts(bb.ptr.add(boff), n);
    match sa.cmp(sb) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_mem_dump(
    handle: i64,
    offset: i64,
    count: i64,
) -> *mut c_char {
    if handle <= 0 || offset < 0 || count <= 0 {
        return c_malloc_str("");
    }
    let g = lock_reg();
    let Some(b) = g.mem_blocks.get(&(handle as usize)) else {
        return c_malloc_str("");
    };
    let off = offset as usize;
    if off >= b.cap {
        return c_malloc_str("");
    }
    let avail = (b.cap - off).min(count as usize);
    let bytes = std::slice::from_raw_parts(b.ptr.add(off), avail);
    let mut out = String::with_capacity(avail.saturating_mul(3));
    for (idx, &byte) in bytes.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        push_hex_upper(&mut out, byte);
    }
    c_malloc_str(&out)
}

// =============================================================================
// 2. Dynamic Contiguous Heap Buffers (`flux_low_buf_*`)
// =============================================================================

#[no_mangle]
pub unsafe extern "C" fn flux_low_buf_new(capacity: i64) -> i64 {
    let cap = if capacity > 0 { capacity as usize } else { 0 };
    let data = if cap > 0 {
        let p = calloc(1, cap) as *mut u8;
        if p.is_null() {
            return 0;
        }
        p
    } else {
        ptr::null_mut()
    };
    let mut boxed = Box::new(BufBlock { data, len: 0, cap });
    let handle = (&mut *boxed as *mut BufBlock) as usize;
    let mut g = lock_reg();
    g.buf_blocks.insert(handle, boxed);
    handle as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_buf_free(buf: i64) -> i64 {
    if buf <= 0 {
        return 0;
    }
    let boxed = {
        let mut g = lock_reg();
        g.buf_blocks.remove(&(buf as usize))
    };
    match boxed {
        Some(mut b) => {
            if !b.data.is_null() {
                free(b.data as *mut c_void);
                b.data = ptr::null_mut();
            }
            1
        }
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn flux_low_buf_len(buf: i64) -> i64 {
    if buf <= 0 {
        return 0;
    }
    let g = lock_reg();
    g.buf_blocks
        .get(&(buf as usize))
        .map(|b| b.len as i64)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn flux_low_buf_cap(buf: i64) -> i64 {
    if buf <= 0 {
        return 0;
    }
    let g = lock_reg();
    g.buf_blocks
        .get(&(buf as usize))
        .map(|b| b.cap as i64)
        .unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_buf_write(buf: i64, width: i64, value: i64) -> i64 {
    if buf <= 0 {
        return 0;
    }
    let mut g = lock_reg();
    let Some(b) = g.buf_blocks.get_mut(&(buf as usize)) else {
        return 0;
    };
    let Some(w) = valid_width(width) else {
        return buf;
    };
    let Some(needed) = b.len.checked_add(w) else {
        return buf;
    };
    if needed > b.cap {
        let new_cap = b.cap.saturating_mul(2).max(16).max(needed);
        let new_ptr = if b.data.is_null() {
            calloc(1, new_cap) as *mut u8
        } else {
            let p = realloc(b.data as *mut c_void, new_cap) as *mut u8;
            if !p.is_null() && new_cap > b.cap {
                ptr::write_bytes(p.add(b.cap), 0, new_cap - b.cap);
            }
            p
        };
        if new_ptr.is_null() {
            return buf;
        }
        b.data = new_ptr;
        b.cap = new_cap;
    }
    write_le_int(b.data, b.len, w, value);
    b.len = needed;
    buf
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_buf_read(buf: i64, offset: i64, width: i64) -> i64 {
    if buf <= 0 || offset < 0 {
        return 0;
    }
    let Some(w) = valid_width(width) else {
        return 0;
    };
    let off = offset as usize;
    let Some(end) = off.checked_add(w) else {
        return 0;
    };
    let g = lock_reg();
    let Some(b) = g.buf_blocks.get(&(buf as usize)) else {
        return 0;
    };
    if b.data.is_null() || end > b.len {
        return 0;
    }
    read_le_int(b.data, off, w)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_buf_to_hex(buf: i64) -> *mut c_char {
    if buf <= 0 {
        return c_malloc_str("");
    }
    let g = lock_reg();
    let Some(b) = g.buf_blocks.get(&(buf as usize)) else {
        return c_malloc_str("");
    };
    if b.data.is_null() || b.len == 0 {
        return c_malloc_str("");
    }
    let bytes = std::slice::from_raw_parts(b.data, b.len);
    let mut out = String::with_capacity(b.len.saturating_mul(2));
    for &byte in bytes {
        push_hex_upper(&mut out, byte);
    }
    c_malloc_str(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_buf_from_hex(hex: *const c_char) -> i64 {
    if hex.is_null() {
        return flux_low_buf_new(0);
    }
    let raw = c_bytes_unchecked(hex);
    let mut nibbles = Vec::<u8>::with_capacity(raw.len());
    for &b in raw {
        if let Some(n) = hex_nibble(b) {
            nibbles.push(n);
        }
    }
    let n_bytes = nibbles.len() / 2;
    let handle = flux_low_buf_new(n_bytes as i64);
    if handle <= 0 || n_bytes == 0 {
        return handle;
    }
    let mut g = lock_reg();
    if let Some(b) = g.buf_blocks.get_mut(&(handle as usize)) {
        for i in 0..n_bytes {
            let byte = (nibbles[i * 2] << 4) | nibbles[i * 2 + 1];
            *b.data.add(i) = byte;
        }
        b.len = n_bytes;
    }
    handle
}

// =============================================================================
// 3. Hardware Endianness Probe (`flux_low_is_little_endian`)
// =============================================================================

#[no_mangle]
pub extern "C" fn flux_low_is_little_endian() -> i64 {
    let sentinel: u16 = 0x0001;
    let bytes = sentinel.to_ne_bytes();
    if bytes[0] == 1 {
        1
    } else {
        0
    }
}

// =============================================================================
// 4. Native OS Dynamic Library Loader (`flux_low_dylib_*`)
// =============================================================================

#[cfg(windows)]
mod platform_dylib {
    use std::ffi::{c_char, c_void, CStr};

    const FORMAT_MESSAGE_FROM_SYSTEM: u32 = 0x0000_1000;
    const FORMAT_MESSAGE_IGNORE_INSERTS: u32 = 0x0000_0200;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(lp_lib_file_name: *const c_char) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
        fn FreeLibrary(h_lib_module: *mut c_void) -> i32;
        fn GetLastError() -> u32;
        fn FormatMessageA(
            dw_flags: u32,
            lp_source: *const c_void,
            dw_message_id: u32,
            dw_language_id: u32,
            lp_buffer: *mut c_char,
            n_size: u32,
            arguments: *mut c_void,
        ) -> u32;
    }

    pub unsafe fn format_win_err(op: &str) -> String {
        let code = GetLastError();
        let mut buf = [0 as c_char; 512];
        let written = FormatMessageA(
            FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS,
            std::ptr::null(),
            code,
            0,
            buf.as_mut_ptr(),
            buf.len() as u32,
            std::ptr::null_mut(),
        );
        if written > 0 {
            let msg = CStr::from_ptr(buf.as_ptr())
                .to_string_lossy()
                .trim()
                .to_string();
            format!("{} failed (code {}): {}", op, code, msg)
        } else {
            format!("{} failed (code {})", op, code)
        }
    }

    pub unsafe fn open(path: *const c_char) -> Result<*mut c_void, String> {
        let h = LoadLibraryA(path);
        if h.is_null() {
            Err(format_win_err("LoadLibraryA"))
        } else {
            Ok(h)
        }
    }

    pub unsafe fn symbol(handle: *mut c_void, name: *const c_char) -> Result<*mut c_void, String> {
        let sym = GetProcAddress(handle, name);
        if sym.is_null() {
            Err(format_win_err("GetProcAddress"))
        } else {
            Ok(sym)
        }
    }

    pub unsafe fn close(handle: *mut c_void) -> Result<(), String> {
        if FreeLibrary(handle) != 0 {
            Ok(())
        } else {
            Err(format_win_err("FreeLibrary"))
        }
    }
}

#[cfg(not(windows))]
mod platform_dylib {
    use std::ffi::{c_char, c_int, c_void, CStr};

    const RTLD_NOW: c_int = 2;

    extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> c_int;
        fn dlerror() -> *const c_char;
    }

    unsafe fn take_dlerror(fallback: &str) -> String {
        let err = dlerror();
        if err.is_null() {
            fallback.to_string()
        } else {
            CStr::from_ptr(err).to_string_lossy().into_owned()
        }
    }

    pub unsafe fn open(path: *const c_char) -> Result<*mut c_void, String> {
        let _ = dlerror();
        let h = dlopen(path, RTLD_NOW);
        if h.is_null() {
            Err(take_dlerror("dlopen failed"))
        } else {
            Ok(h)
        }
    }

    pub unsafe fn symbol(handle: *mut c_void, name: *const c_char) -> Result<*mut c_void, String> {
        let _ = dlerror();
        let sym = dlsym(handle, name);
        if sym.is_null() {
            let e = dlerror();
            if !e.is_null() {
                return Err(CStr::from_ptr(e).to_string_lossy().into_owned());
            }
            return Err("dlsym returned null".to_string());
        }
        Ok(sym)
    }

    pub unsafe fn close(handle: *mut c_void) -> Result<(), String> {
        let _ = dlerror();
        if dlclose(handle) == 0 {
            Ok(())
        } else {
            Err(take_dlerror("dlclose failed"))
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_dylib_open(path: *const c_char) -> i64 {
    if path.is_null() || *path == 0 {
        lock_reg().last_dylib_err = "empty dynamic library path".to_string();
        return 0;
    }
    match platform_dylib::open(path) {
        Ok(h) => {
            let key = h as usize;
            {
                let mut g = lock_reg();
                *g.live_dylibs.entry(key).or_insert(0) += 1;
                g.last_dylib_err.clear();
            }
            if let Ok(init_sym) = platform_dylib::symbol(h, b"_flux_poly_init\0".as_ptr() as *const c_char) {
                let init_fn: extern "C" fn() = std::mem::transmute(init_sym);
                init_fn();
            }
            key as i64
        }
        Err(e) => {
            lock_reg().last_dylib_err = e;
            0
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_dylib_symbol(handle: i64, name: *const c_char) -> i64 {
    if handle <= 0 {
        lock_reg().last_dylib_err = "invalid dynamic library handle".to_string();
        return 0;
    }
    if name.is_null() || *name == 0 {
        lock_reg().last_dylib_err = "empty symbol name".to_string();
        return 0;
    }
    let key = handle as usize;
    {
        let mut g = lock_reg();
        if !g.live_dylibs.contains_key(&key) {
            g.last_dylib_err = "invalid or closed dynamic library handle".to_string();
            return 0;
        }
    }
    match platform_dylib::symbol(key as *mut c_void, name) {
        Ok(sym) => {
            lock_reg().last_dylib_err.clear();
            sym as usize as i64
        }
        Err(e) => {
            lock_reg().last_dylib_err = e;
            0
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_dylib_close(handle: i64) -> i64 {
    if handle <= 0 {
        lock_reg().last_dylib_err = "invalid dynamic library handle".to_string();
        return 0;
    }
    let key = handle as usize;
    {
        let mut g = lock_reg();
        let Some(cnt) = g.live_dylibs.get_mut(&key) else {
            g.last_dylib_err = "invalid or already closed dynamic library handle".to_string();
            return 0;
        };
        if *cnt > 1 {
            *cnt -= 1;
            g.last_dylib_err.clear();
            return 1;
        }
        g.live_dylibs.remove(&key);
    }
    match platform_dylib::close(key as *mut c_void) {
        Ok(()) => {
            lock_reg().last_dylib_err.clear();
            1
        }
        Err(e) => {
            lock_reg().last_dylib_err = e;
            0
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_dylib_last_error() -> *mut c_char {
    let msg = {
        let g = lock_reg();
        g.last_dylib_err.clone()
    };
    c_malloc_str(&msg)
}
