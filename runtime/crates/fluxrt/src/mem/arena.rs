//! Linear Arena Allocator & Immortal TLS String/Object Arenas (`flux_arena_*`, `flux_tls_*`, 9 ABI symbols).

use crate::core::panic::panic_str;
use crate::ffi_alloc::{free, malloc, strlen};
use crate::mem::probe::flux_register_immortal_region;
use std::cell::Cell;
use std::ffi::{c_char, c_void};
use std::ptr;

const DEFAULT_CHUNK_SIZE: usize = 64 * 1024;
const MAX_GROW_CHUNK: usize = 16 * 1024 * 1024;

#[repr(C)]
pub struct FluxArenaChunk {
    pub capacity: usize,
    pub used: usize,
    pub next: *mut FluxArenaChunk,
    // Flexible byte payload begins immediately at `chunk.add(1) as *mut u8`.
}

#[inline]
unsafe fn chunk_data(chunk: *mut FluxArenaChunk) -> *mut u8 {
    chunk.add(1) as *mut u8
}

#[repr(C)]
pub struct FluxArena {
    pub head: *mut FluxArenaChunk,
    pub current: *mut FluxArenaChunk,
    pub chunk_size: usize,
    pub total_allocated: usize,
}

#[no_mangle]
pub unsafe extern "C" fn flux_arena_create(mut default_chunk_size: usize) -> *mut FluxArena {
    if default_chunk_size == 0 {
        default_chunk_size = DEFAULT_CHUNK_SIZE;
    }
    let arena = malloc(std::mem::size_of::<FluxArena>()) as *mut FluxArena;
    if arena.is_null() {
        return ptr::null_mut();
    }
    let alloc_sz = match std::mem::size_of::<FluxArenaChunk>().checked_add(default_chunk_size) {
        Some(v) => v,
        None => {
            free(arena as *mut c_void);
            return ptr::null_mut();
        }
    };
    let chunk = malloc(alloc_sz) as *mut FluxArenaChunk;
    if chunk.is_null() {
        free(arena as *mut c_void);
        return ptr::null_mut();
    }
    (*chunk).capacity = default_chunk_size;
    (*chunk).used = 0;
    (*chunk).next = ptr::null_mut();

    (*arena).head = chunk;
    (*arena).current = chunk;
    (*arena).chunk_size = default_chunk_size;
    (*arena).total_allocated = default_chunk_size;
    arena
}

unsafe fn alloc_new_chunk(
    arena: *mut FluxArena,
    cur: *mut FluxArenaChunk,
    size: usize,
) -> *mut c_void {
    let mut next_cap = (*arena).chunk_size;
    if next_cap < MAX_GROW_CHUNK {
        if let Some(doubled) = next_cap.checked_mul(2) {
            next_cap = doubled.min(MAX_GROW_CHUNK);
            (*arena).chunk_size = next_cap;
        }
    }
    if size > next_cap {
        next_cap = size;
    }
    let alloc_sz = match std::mem::size_of::<FluxArenaChunk>().checked_add(next_cap) {
        Some(v) => v,
        None => panic_str(&format!(
            "Arena chunk size overflow (requested={} bytes)",
            size
        )),
    };
    let new_chunk = malloc(alloc_sz) as *mut FluxArenaChunk;
    if new_chunk.is_null() {
        panic_str(&format!(
            "Out of memory in flux_arena_alloc_new_chunk (requested={} bytes, total={} bytes)",
            alloc_sz,
            (*arena).total_allocated
        ));
    }
    (*new_chunk).capacity = next_cap;
    (*new_chunk).used = size;
    (*new_chunk).next = ptr::null_mut();

    (*cur).next = new_chunk;
    (*arena).current = new_chunk;
    (*arena).total_allocated = (*arena).total_allocated.wrapping_add(next_cap);

    chunk_data(new_chunk) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_arena_alloc(arena: *mut FluxArena, size: usize) -> *mut c_void {
    if arena.is_null() || size == 0 {
        return ptr::null_mut();
    }
    let aligned = match size.checked_add(7) {
        Some(v) => v & !7usize,
        None => panic_str(&format!(
            "Arena allocation alignment overflow (requested={} bytes)",
            size
        )),
    };
    let cur = (*arena).current;
    if aligned <= (*cur).capacity - (*cur).used {
        let p = chunk_data(cur).add((*cur).used) as *mut c_void;
        (*cur).used += aligned;
        return p;
    }
    alloc_new_chunk(arena, cur, aligned)
}

#[no_mangle]
pub unsafe extern "C" fn flux_arena_alloc_raw(arena: *mut FluxArena, size: usize) -> *mut c_void {
    if arena.is_null() || size == 0 {
        return ptr::null_mut();
    }
    let cur = (*arena).current;
    if size <= (*cur).capacity - (*cur).used {
        let p = chunk_data(cur).add((*cur).used) as *mut c_void;
        (*cur).used += size;
        return p;
    }
    alloc_new_chunk(arena, cur, size)
}

#[no_mangle]
pub unsafe extern "C" fn flux_arena_alloc_zeroed(arena: *mut FluxArena, size: usize) -> *mut c_void {
    let p = flux_arena_alloc(arena, size);
    if !p.is_null() {
        ptr::write_bytes(p as *mut u8, 0, size);
    }
    p
}

#[no_mangle]
pub unsafe extern "C" fn flux_arena_reset(arena: *mut FluxArena) {
    if arena.is_null() {
        return;
    }
    let mut cur = (*arena).head;
    while !cur.is_null() {
        (*cur).used = 0;
        cur = (*cur).next;
    }
    (*arena).current = (*arena).head;
}

#[no_mangle]
pub unsafe extern "C" fn flux_arena_destroy(arena: *mut FluxArena) {
    if arena.is_null() {
        return;
    }
    let mut cur = (*arena).head;
    while !cur.is_null() {
        let next = (*cur).next;
        free(cur as *mut c_void);
        cur = next;
    }
    free(arena as *mut c_void);
}

thread_local! {
    static TLS_STR_ARENA: Cell<*mut FluxArena> = const { Cell::new(ptr::null_mut()) };
    static TLS_OBJ_ARENA: Cell<*mut FluxArena> = const { Cell::new(ptr::null_mut()) };
}

#[no_mangle]
pub unsafe extern "C" fn flux_tls_str_alloc(mut size: usize) -> *mut c_void {
    if size == 0 {
        size = 1;
    }
    let arena = TLS_STR_ARENA.with(|cell| {
        let mut a = cell.get();
        if a.is_null() {
            a = flux_arena_create(512 * 1024);
            if a.is_null() {
                panic_str("Out of memory creating TLS string arena (524288 bytes)");
            }
            let cur = (*a).current;
            flux_register_immortal_region(chunk_data(cur) as *const c_void, (*cur).capacity);
            cell.set(a);
        }
        a
    });
    let prev = (*arena).current;
    let p = flux_arena_alloc_raw(arena, size);
    if p.is_null() {
        panic_str(&format!(
            "Out of memory in flux_tls_str_alloc (requested={} bytes)",
            size
        ));
    }
    if (*arena).current != prev {
        let cur = (*arena).current;
        flux_register_immortal_region(chunk_data(cur) as *const c_void, (*cur).capacity);
    }
    p
}

#[no_mangle]
pub unsafe extern "C" fn flux_tls_str_dup(s: *const c_char) -> *mut c_char {
    if s.is_null() {
        let out = flux_tls_str_alloc(1) as *mut u8;
        *out = 0;
        return out as *mut c_char;
    }
    let len = strlen(s);
    let out = flux_tls_str_alloc(len + 1) as *mut u8;
    ptr::copy_nonoverlapping(s as *const u8, out, len + 1);
    out as *mut c_char
}

pub unsafe fn tls_str_from_bytes(bytes: &[u8]) -> *mut c_char {
    let n = bytes.len();
    let out = flux_tls_str_alloc(n + 1) as *mut u8;
    if n > 0 {
        ptr::copy_nonoverlapping(bytes.as_ptr(), out, n);
    }
    *out.add(n) = 0;
    out as *mut c_char
}

#[no_mangle]
pub unsafe extern "C" fn flux_tls_obj_alloc(mut size: usize) -> *mut c_void {
    if size == 0 {
        size = 8;
    }
    let arena = TLS_OBJ_ARENA.with(|cell| {
        let mut a = cell.get();
        if a.is_null() {
            a = flux_arena_create(256 * 1024);
            if a.is_null() {
                panic_str("Out of memory creating TLS object arena (262144 bytes)");
            }
            let cur = (*a).current;
            flux_register_immortal_region(chunk_data(cur) as *const c_void, (*cur).capacity);
            cell.set(a);
        }
        a
    });
    let prev = (*arena).current;
    let p = flux_arena_alloc(arena, size);
    if p.is_null() {
        panic_str(&format!(
            "Out of memory in flux_tls_obj_alloc (requested={} bytes)",
            size
        ));
    }
    if (*arena).current != prev {
        let cur = (*arena).current;
        flux_register_immortal_region(chunk_data(cur) as *const c_void, (*cur).capacity);
    }
    p
}
