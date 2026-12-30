//! Extended Low-Level Runtime ABI: Unmanaged Pointers, Hardware Atomics,
//! Per-Thread TLS, CPU Intrinsics & Real Dynamic FFI Dispatch (`flux_low_*`).

use crate::collections::list::{flux_collection_len, flux_list_get_val};
use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, calloc, free, malloc, realloc};
use crate::low::remove_mem_block_if_tracked;
use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CString};
use std::ptr;
use std::sync::atomic::{fence, AtomicI32, AtomicI64, Ordering as AtomicOrdering};
use std::sync::{Mutex, OnceLock};

struct AlignedAlloc {
    layout: Layout,
}

unsafe impl Send for AlignedAlloc {}

struct ExtState {
    aligned: HashMap<usize, AlignedAlloc>,
    dylib_cache: HashMap<String, usize>,
    last_error: String,
}

unsafe impl Send for ExtState {}

static EXT_STATE: OnceLock<Mutex<ExtState>> = OnceLock::new();

fn lock_ext() -> std::sync::MutexGuard<'static, ExtState> {
    let m = EXT_STATE.get_or_init(|| {
        Mutex::new(ExtState {
            aligned: HashMap::new(),
            dylib_cache: HashMap::new(),
            last_error: String::new(),
        })
    });
    match m.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    }
}

// =============================================================================
// 1. Unmanaged Raw Memory & Typed Pointer Load/Store (`flux_low_raw_*`)
// =============================================================================

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_alloc(size: i64) -> i64 {
    if size < 0 {
        return 0;
    }
    let bytes = (size as usize).max(1);
    let p = malloc(bytes);
    if p.is_null() { 0 } else { p as usize as i64 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_alloc_zeroed(size: i64) -> i64 {
    if size < 0 {
        return 0;
    }
    let bytes = (size as usize).max(1);
    let p = calloc(1, bytes);
    if p.is_null() { 0 } else { p as usize as i64 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_alloc_aligned(size: i64, align: i64) -> i64 {
    if size < 0 || align <= 0 {
        return 0;
    }
    let a = align as usize;
    if !a.is_power_of_two() {
        return 0;
    }
    let bytes = (size as usize).max(1);
    let Ok(layout) = Layout::from_size_align(bytes, a) else {
        return 0;
    };
    let p = alloc_zeroed(layout);
    if p.is_null() {
        return 0;
    }
    let addr = p as usize;
    lock_ext().aligned.insert(addr, AlignedAlloc { layout });
    addr as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_realloc(ptr: i64, new_size: i64) -> i64 {
    if ptr == 0 {
        return flux_low_raw_alloc(new_size);
    }
    if new_size <= 0 {
        let _ = flux_low_raw_free(ptr);
        return 0;
    }
    let addr = ptr as usize;
    let aligned_old = lock_ext().aligned.remove(&addr);
    if let Some(old) = aligned_old {
        let new_bytes = (new_size as usize).max(1);
        let Ok(new_layout) = Layout::from_size_align(new_bytes, old.layout.align()) else {
            dealloc(addr as *mut u8, old.layout);
            return 0;
        };
        let np = alloc_zeroed(new_layout);
        if !np.is_null() {
            ptr::copy_nonoverlapping(addr as *const u8, np, old.layout.size().min(new_bytes));
            dealloc(addr as *mut u8, old.layout);
            let naddr = np as usize;
            lock_ext()
                .aligned
                .insert(naddr, AlignedAlloc { layout: new_layout });
            return naddr as i64;
        }
        dealloc(addr as *mut u8, old.layout);
        return 0;
    }
    let np = realloc(addr as *mut c_void, new_size as usize);
    if np.is_null() { 0 } else { np as usize as i64 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_free(ptr: i64) -> i64 {
    if ptr == 0 {
        return 0;
    }
    let addr = ptr as usize;
    if let Some(info) = lock_ext().aligned.remove(&addr) {
        dealloc(addr as *mut u8, info.layout);
        return 1;
    }
    if remove_mem_block_if_tracked(addr) {
        return 1;
    }
    free(addr as *mut c_void);
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_u8(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { *(ptr as usize as *const u8) as i64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_i8(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { *(ptr as usize as *const i8) as i64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_u16(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { ptr::read_unaligned(ptr as usize as *const u16) as i64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_i16(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { ptr::read_unaligned(ptr as usize as *const i16) as i64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_u32(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { ptr::read_unaligned(ptr as usize as *const u32) as i64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_i32(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { ptr::read_unaligned(ptr as usize as *const i32) as i64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_u64(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { ptr::read_unaligned(ptr as usize as *const u64) as i64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_i64(ptr: i64) -> i64 {
    if ptr == 0 { 0 } else { ptr::read_unaligned(ptr as usize as *const i64) }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_f32(ptr: i64) -> f64 {
    if ptr == 0 { 0.0 } else { ptr::read_unaligned(ptr as usize as *const f32) as f64 }
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_load_f64(ptr: i64) -> f64 {
    if ptr == 0 { 0.0 } else { ptr::read_unaligned(ptr as usize as *const f64) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_u8(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    *(ptr as usize as *mut u8) = val as u8;
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_i8(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    *(ptr as usize as *mut i8) = val as i8;
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_u16(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut u16, val as u16);
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_i16(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut i16, val as i16);
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_u32(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut u32, val as u32);
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_i32(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut i32, val as i32);
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_u64(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut u64, val as u64);
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_i64(ptr: i64, val: i64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut i64, val);
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_f32(ptr: i64, val: f64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut f32, val as f32);
    1
}
#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_store_f64(ptr: i64, val: f64) -> i64 {
    if ptr == 0 { return 0; }
    ptr::write_unaligned(ptr as usize as *mut f64, val);
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_memcpy(dst: i64, src: i64, count: i64) -> i64 {
    if dst == 0 || src == 0 || count <= 0 {
        return dst;
    }
    ptr::copy(src as usize as *const u8, dst as usize as *mut u8, count as usize);
    dst
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_memmove(dst: i64, src: i64, count: i64) -> i64 {
    if dst == 0 || src == 0 || count <= 0 {
        return dst;
    }
    ptr::copy(src as usize as *const u8, dst as usize as *mut u8, count as usize);
    dst
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_memset(dst: i64, byte_val: i64, count: i64) -> i64 {
    if dst == 0 || count <= 0 {
        return dst;
    }
    ptr::write_bytes(dst as usize as *mut u8, (byte_val & 0xFF) as u8, count as usize);
    dst
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_memcmp(a: i64, b: i64, count: i64) -> i64 {
    if a == 0 || b == 0 || count <= 0 || a == b {
        return 0;
    }
    let sa = std::slice::from_raw_parts(a as usize as *const u8, count as usize);
    let sb = std::slice::from_raw_parts(b as usize as *const u8, count as usize);
    match sa.cmp(sb) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_read_cstr(ptr: i64) -> *mut c_char {
    if ptr == 0 {
        return c_malloc_str("");
    }
    let bytes = c_bytes_unchecked(ptr as usize as *const c_char);
    let s = String::from_utf8_lossy(bytes);
    c_malloc_str(&s)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_alloc_cstr(s: *const c_char) -> i64 {
    if s.is_null() {
        let p = calloc(1, 1);
        return if p.is_null() { 0 } else { p as usize as i64 };
    }
    let bytes = c_bytes_unchecked(s);
    let p = malloc(bytes.len() + 1) as *mut u8;
    if p.is_null() {
        return 0;
    }
    ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
    *p.add(bytes.len()) = 0;
    p as usize as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_str_ptr(s: *const c_char) -> i64 {
    if s.is_null() { 0 } else { s as usize as i64 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_call0(fn_ptr: i64) -> i64 {
    if fn_ptr == 0 { return 0; }
    let f: unsafe extern "C" fn() -> i64 = std::mem::transmute(fn_ptr as usize);
    f()
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_call1(fn_ptr: i64, a0: i64) -> i64 {
    if fn_ptr == 0 { return 0; }
    let f: unsafe extern "C" fn(i64) -> i64 = std::mem::transmute(fn_ptr as usize);
    f(a0)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_call2(fn_ptr: i64, a0: i64, a1: i64) -> i64 {
    if fn_ptr == 0 { return 0; }
    let f: unsafe extern "C" fn(i64, i64) -> i64 = std::mem::transmute(fn_ptr as usize);
    f(a0, a1)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_call3(fn_ptr: i64, a0: i64, a1: i64, a2: i64) -> i64 {
    if fn_ptr == 0 { return 0; }
    let f: unsafe extern "C" fn(i64, i64, i64) -> i64 = std::mem::transmute(fn_ptr as usize);
    f(a0, a1, a2)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_call4(
    fn_ptr: i64,
    a0: i64,
    a1: i64,
    a2: i64,
    a3: i64,
) -> i64 {
    if fn_ptr == 0 { return 0; }
    let f: unsafe extern "C" fn(i64, i64, i64, i64) -> i64 = std::mem::transmute(fn_ptr as usize);
    f(a0, a1, a2, a3)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_call5(
    fn_ptr: i64,
    a0: i64,
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
) -> i64 {
    if fn_ptr == 0 { return 0; }
    let f: unsafe extern "C" fn(i64, i64, i64, i64, i64) -> i64 =
        std::mem::transmute(fn_ptr as usize);
    f(a0, a1, a2, a3, a4)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_raw_call6(
    fn_ptr: i64,
    a0: i64,
    a1: i64,
    a2: i64,
    a3: i64,
    a4: i64,
    a5: i64,
) -> i64 {
    if fn_ptr == 0 { return 0; }
    let f: unsafe extern "C" fn(i64, i64, i64, i64, i64, i64) -> i64 =
        std::mem::transmute(fn_ptr as usize);
    f(a0, a1, a2, a3, a4, a5)
}

// =============================================================================
// 2. Real Hardware Atomics (`flux_low_atomic_*`)
// =============================================================================

#[inline(always)]
fn aligned_i32_ptr(ptr: i64) -> Option<*const AtomicI32> {
    let addr = ptr as usize;
    if addr == 0 || (addr & 3) != 0 {
        None
    } else {
        Some(addr as *const AtomicI32)
    }
}

#[inline(always)]
fn aligned_i64_ptr(ptr: i64) -> Option<*const AtomicI64> {
    let addr = ptr as usize;
    if addr == 0 || (addr & 7) != 0 {
        None
    } else {
        Some(addr as *const AtomicI64)
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_load_i32(ptr: i64) -> i64 {
    let Some(a) = aligned_i32_ptr(ptr) else { return 0; };
    (*a).load(AtomicOrdering::SeqCst) as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_load_i64(ptr: i64) -> i64 {
    let Some(a) = aligned_i64_ptr(ptr) else { return 0; };
    (*a).load(AtomicOrdering::SeqCst)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_store_i32(ptr: i64, val: i64) -> i64 {
    let Some(a) = aligned_i32_ptr(ptr) else { return 0; };
    (*a).store(val as i32, AtomicOrdering::SeqCst);
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_store_i64(ptr: i64, val: i64) -> i64 {
    let Some(a) = aligned_i64_ptr(ptr) else { return 0; };
    (*a).store(val, AtomicOrdering::SeqCst);
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_fetch_add_i32(ptr: i64, delta: i64) -> i64 {
    let Some(a) = aligned_i32_ptr(ptr) else { return 0; };
    (*a).fetch_add(delta as i32, AtomicOrdering::SeqCst) as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_fetch_add_i64(ptr: i64, delta: i64) -> i64 {
    let Some(a) = aligned_i64_ptr(ptr) else { return 0; };
    (*a).fetch_add(delta, AtomicOrdering::SeqCst)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_fetch_sub_i32(ptr: i64, delta: i64) -> i64 {
    let Some(a) = aligned_i32_ptr(ptr) else { return 0; };
    (*a).fetch_sub(delta as i32, AtomicOrdering::SeqCst) as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_fetch_sub_i64(ptr: i64, delta: i64) -> i64 {
    let Some(a) = aligned_i64_ptr(ptr) else { return 0; };
    (*a).fetch_sub(delta, AtomicOrdering::SeqCst)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_cas_i32(ptr: i64, expected: i64, desired: i64) -> i64 {
    let Some(a) = aligned_i32_ptr(ptr) else { return 0; };
    match (*a).compare_exchange(
        expected as i32,
        desired as i32,
        AtomicOrdering::SeqCst,
        AtomicOrdering::SeqCst,
    ) {
        Ok(_) => 1,
        Err(_) => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_cas_i64(ptr: i64, expected: i64, desired: i64) -> i64 {
    let Some(a) = aligned_i64_ptr(ptr) else { return 0; };
    match (*a).compare_exchange(expected, desired, AtomicOrdering::SeqCst, AtomicOrdering::SeqCst) {
        Ok(_) => 1,
        Err(_) => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_xchg_i32(ptr: i64, val: i64) -> i64 {
    let Some(a) = aligned_i32_ptr(ptr) else { return 0; };
    (*a).swap(val as i32, AtomicOrdering::SeqCst) as i64
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_atomic_xchg_i64(ptr: i64, val: i64) -> i64 {
    let Some(a) = aligned_i64_ptr(ptr) else { return 0; };
    (*a).swap(val, AtomicOrdering::SeqCst)
}

#[no_mangle]
pub extern "C" fn flux_low_atomic_fence_seq_cst() -> i64 {
    fence(AtomicOrdering::SeqCst);
    1
}

#[no_mangle]
pub extern "C" fn flux_low_atomic_fence_acq_rel() -> i64 {
    fence(AtomicOrdering::AcqRel);
    1
}

// =============================================================================
// 3. Per-Thread Local Storage (`flux_low_tls_*`)
// =============================================================================

struct TlsSlots(HashMap<i64, (*mut u8, usize)>);

impl Drop for TlsSlots {
    fn drop(&mut self) {
        for (_, &(p, _)) in &self.0 {
            if !p.is_null() {
                unsafe { free(p as *mut c_void) };
            }
        }
    }
}

thread_local! {
    static TLS_SLOTS: RefCell<TlsSlots> = RefCell::new(TlsSlots(HashMap::new()));
    static TLS_SCALARS: RefCell<HashMap<i64, i64>> = RefCell::new(HashMap::new());
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_tls_buffer_ptr(slot_id: i64, size_bytes: i64) -> i64 {
    let req = (size_bytes.max(8)) as usize;
    TLS_SLOTS.with(|cell| {
        let mut map = cell.borrow_mut();
        if let Some((ptr, cap)) = map.0.get_mut(&slot_id) {
            if req <= *cap && !ptr.is_null() {
                return (*ptr) as usize as i64;
            }
            let np = realloc(*ptr as *mut c_void, req) as *mut u8;
            if np.is_null() {
                return 0;
            }
            if req > *cap {
                ptr::write_bytes(np.add(*cap), 0, req - *cap);
            }
            *ptr = np;
            *cap = req;
            return np as usize as i64;
        }
        let p = calloc(1, req) as *mut u8;
        if p.is_null() {
            return 0;
        }
        map.0.insert(slot_id, (p, req));
        p as usize as i64
    })
}

#[no_mangle]
pub extern "C" fn flux_low_tls_get_i64(slot_id: i64) -> i64 {
    TLS_SCALARS.with(|cell| *cell.borrow().get(&slot_id).unwrap_or(&0))
}

#[no_mangle]
pub extern "C" fn flux_low_tls_set_i64(slot_id: i64, val: i64) -> i64 {
    TLS_SCALARS.with(|cell| {
        cell.borrow_mut().insert(slot_id, val);
    });
    val
}

// =============================================================================
// 4. Real Hardware CPU Intrinsics (`flux_low_cpu_*`)
// =============================================================================

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_cpuid(leaf: i64, subleaf: i64, out_ptr: i64) -> i64 {
    #[cfg(target_arch = "x86_64")]
    {
        let r = std::arch::x86_64::__cpuid_count(leaf as u32, subleaf as u32);
        if out_ptr != 0 {
            let p = out_ptr as usize as *mut u32;
            ptr::write_unaligned(p, r.eax);
            ptr::write_unaligned(p.add(1), r.ebx);
            ptr::write_unaligned(p.add(2), r.ecx);
            ptr::write_unaligned(p.add(3), r.edx);
        }
        1
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (leaf, subleaf, out_ptr);
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_cpuid_reg(leaf: i64, subleaf: i64, reg_idx: i64) -> i64 {
    #[cfg(target_arch = "x86_64")]
    {
        let r = std::arch::x86_64::__cpuid_count(leaf as u32, subleaf as u32);
        match reg_idx {
            0 => r.eax as i64,
            1 => r.ebx as i64,
            2 => r.ecx as i64,
            3 => r.edx as i64,
            _ => 0,
        }
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (leaf, subleaf, reg_idx);
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_xgetbv(xcr: i64) -> i64 {
    #[cfg(target_arch = "x86_64")]
    {
        let c1 = std::arch::x86_64::__cpuid_count(1, 0);
        let has_osxsave = (c1.ecx & (1 << 27)) != 0;
        if !has_osxsave {
            return 0;
        }
        std::arch::x86_64::_xgetbv(xcr as u32) as i64
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = xcr;
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_rdtsc() -> i64 {
    #[cfg(target_arch = "x86_64")]
    {
        std::arch::x86_64::_rdtsc() as i64
    }
    #[cfg(target_arch = "aarch64")]
    {
        let v: u64;
        std::arch::asm!("mrs {}, cntvct_el0", out(reg) v, options(nomem, nostack, preserves_flags));
        v as i64
    }
    #[cfg(target_arch = "riscv64")]
    {
        let v: u64;
        std::arch::asm!("rdtime {}", out(reg) v, options(nomem, nostack, preserves_flags));
        v as i64
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")))]
    {
        0
    }
}

#[no_mangle]
pub extern "C" fn flux_low_cpu_pause() -> i64 {
    std::hint::spin_loop();
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_arm64_midr() -> i64 {
    #[cfg(target_arch = "aarch64")]
    {
        let v: u64;
        std::arch::asm!("mrs {}, midr_el1", out(reg) v, options(nomem, nostack, preserves_flags));
        v as i64
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_arm64_cntfrq() -> i64 {
    #[cfg(target_arch = "aarch64")]
    {
        let v: u64;
        std::arch::asm!("mrs {}, cntfrq_el0", out(reg) v, options(nomem, nostack, preserves_flags));
        v as i64
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_riscv_rdtime() -> i64 {
    #[cfg(target_arch = "riscv64")]
    {
        let v: u64;
        std::arch::asm!("rdtime {}", out(reg) v, options(nomem, nostack, preserves_flags));
        v as i64
    }
    #[cfg(not(target_arch = "riscv64"))]
    {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_auxval(kind: i64) -> i64 {
    #[cfg(target_os = "linux")]
    {
        extern "C" {
            fn getauxval(t: usize) -> usize;
        }
        getauxval(kind as usize) as i64
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = kind;
        0
    }
}

#[no_mangle]
pub extern "C" fn flux_low_cpu_fma_f64(a: f64, b: f64, c: f64) -> f64 {
    a.mul_add(b, c)
}

#[no_mangle]
pub extern "C" fn flux_low_cpu_sqrt_f64(x: f64) -> f64 {
    x.sqrt()
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_target_os() -> *mut c_char {
    c_malloc_str(std::env::consts::OS)
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_cpu_target_arch() -> *mut c_char {
    c_malloc_str(std::env::consts::ARCH)
}

// =============================================================================
// 5. Real Dynamic External Library Resolution & FFI Dispatch (`flux_low_extern_*`)
// =============================================================================

#[cfg(windows)]
mod os_ffi {
    use std::ffi::{c_char, c_void};

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleA(lp_module_name: *const c_char) -> *mut c_void;
        fn LoadLibraryA(lp_lib_file_name: *const c_char) -> *mut c_void;
        fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
        fn GetLastError() -> u32;
    }

    pub unsafe fn current_process_handle() -> usize {
        GetModuleHandleA(std::ptr::null()) as usize
    }

    pub unsafe fn open_lib(name: &str) -> Result<usize, String> {
        let candidates: Vec<String> = if name.is_empty() {
            Vec::new()
        } else if name.eq_ignore_ascii_case("libc") || name.eq_ignore_ascii_case("c") {
            vec!["ucrtbase.dll".to_string(), "msvcrt.dll".to_string()]
        } else if name.eq_ignore_ascii_case("m") || name.eq_ignore_ascii_case("libm") {
            vec!["ucrtbase.dll".to_string(), "msvcrt.dll".to_string()]
        } else if !name.contains('.') && !name.contains('\\') && !name.contains('/') {
            vec![format!("{}.dll", name), name.to_string()]
        } else {
            vec![name.to_string()]
        };
        for cand in candidates {
            if let Ok(cs) = std::ffi::CString::new(cand.as_str()) {
                let h = LoadLibraryA(cs.as_ptr());
                if !h.is_null() {
                    return Ok(h as usize);
                }
            }
        }
        Err(format!("LoadLibraryA('{}') failed (GetLastError={})", name, GetLastError()))
    }

    pub unsafe fn resolve_sym(handle: usize, sym: &str) -> Option<usize> {
        let Ok(cs) = std::ffi::CString::new(sym) else {
            return None;
        };
        let p = GetProcAddress(handle as *mut c_void, cs.as_ptr());
        if p.is_null() { None } else { Some(p as usize) }
    }

    pub unsafe fn default_libs() -> Vec<&'static str> {
        vec!["ucrtbase.dll", "msvcrt.dll", "kernel32.dll"]
    }
}

#[cfg(not(windows))]
mod os_ffi {
    use std::ffi::{c_char, c_int, c_void, CStr};

    const RTLD_NOW: c_int = 2;

    extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlerror() -> *const c_char;
    }

    pub unsafe fn current_process_handle() -> usize {
        0 // RTLD_DEFAULT on Linux/glibc is NULL
    }

    pub unsafe fn open_lib(name: &str) -> Result<usize, String> {
        let mut cands: Vec<String> = Vec::new();
        match name {
            "c" | "libc" => {
                cands.push("libc.so.6".to_string());
                cands.push("libc.dylib".to_string());
            }
            "m" | "libm" => {
                cands.push("libm.so.6".to_string());
                cands.push("libSystem.B.dylib".to_string());
            }
            "pthread" => {
                cands.push("libpthread.so.0".to_string());
                cands.push("libc.so.6".to_string());
            }
            "dl" | "libdl" => {
                cands.push("libdl.so.2".to_string());
                cands.push("libc.so.6".to_string());
            }
            _ => {
                cands.push(name.to_string());
                if !name.contains('.') && !name.contains('/') {
                    cands.push(format!("lib{}.so", name));
                    cands.push(format!("lib{}.dylib", name));
                }
            }
        }
        for cand in cands {
            if let Ok(cs) = std::ffi::CString::new(cand.as_str()) {
                let h = dlopen(cs.as_ptr(), RTLD_NOW);
                if !h.is_null() {
                    return Ok(h as usize);
                }
            }
        }
        let err = dlerror();
        let msg = if err.is_null() {
            "dlopen failed".to_string()
        } else {
            CStr::from_ptr(err).to_string_lossy().into_owned()
        };
        Err(msg)
    }

    pub unsafe fn resolve_sym(handle: usize, sym: &str) -> Option<usize> {
        let Ok(cs) = std::ffi::CString::new(sym) else {
            return None;
        };
        let p = dlsym(handle as *mut c_void, cs.as_ptr());
        if p.is_null() { None } else { Some(p as usize) }
    }

    pub unsafe fn default_libs() -> Vec<&'static str> {
        vec!["libc.so.6", "libm.so.6"]
    }
}

pub unsafe fn resolve_extern_symbol(lib: &str, sym: &str) -> Result<usize, String> {
    if sym.is_empty() {
        return Err("empty symbol name".to_string());
    }
    if !lib.is_empty() {
        let cached = lock_ext().dylib_cache.get(lib).copied();
        let handle = if let Some(h) = cached {
            h
        } else {
            let h = os_ffi::open_lib(lib)?;
            lock_ext().dylib_cache.insert(lib.to_string(), h);
            if let Some(init_addr) = os_ffi::resolve_sym(h, "_flux_poly_init") {
                let init_fn: extern "C" fn() = std::mem::transmute(init_addr);
                init_fn();
            }
            h
        };
        return os_ffi::resolve_sym(handle, sym)
            .ok_or_else(|| format!("symbol '{}' not found in '{}'", sym, lib));
    }

    let self_h = os_ffi::current_process_handle();
    if let Some(addr) = os_ffi::resolve_sym(self_h, sym) {
        return Ok(addr);
    }
    for dlib in os_ffi::default_libs() {
        let cached = lock_ext().dylib_cache.get(dlib).copied();
        let h = if let Some(h) = cached {
            Some(h)
        } else if let Ok(h) = os_ffi::open_lib(dlib) {
            lock_ext().dylib_cache.insert(dlib.to_string(), h);
            Some(h)
        } else {
            None
        };
        if let Some(handle) = h {
            if let Some(addr) = os_ffi::resolve_sym(handle, sym) {
                return Ok(addr);
            }
        }
    }
    Err(format!("symbol '{}' not found in default runtime libraries", sym))
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_extern_resolve(
    lib_name: *const c_char,
    sym_name: *const c_char,
) -> i64 {
    let lib = if lib_name.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(lib_name)).into_owned()
    };
    let sym = if sym_name.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(sym_name)).into_owned()
    };
    match resolve_extern_symbol(&lib, &sym) {
        Ok(addr) => addr as i64,
        Err(e) => {
            lock_ext().last_error = e;
            0
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RetKind {
    Void = 0,
    I64 = 1,
    I32 = 2,
    U32 = 3,
    I16 = 4,
    U16 = 5,
    I8 = 6,
    U8 = 7,
    F64 = 8,
    F32 = 9,
}

impl RetKind {
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "void" | "nil" => Self::Void,
            "int32" | "i32" => Self::I32,
            "uint32" | "u32" => Self::U32,
            "int16" | "i16" => Self::I16,
            "uint16" | "u16" => Self::U16,
            "int8" | "i8" => Self::I8,
            "uint8" | "u8" => Self::U8,
            "float64" | "f64" | "double" | "float" => Self::F64,
            "float32" | "f32" => Self::F32,
            _ => Self::I64,
        }
    }

    pub fn from_code(c: i64) -> Self {
        match c {
            0 => Self::Void,
            2 => Self::I32,
            3 => Self::U32,
            4 => Self::I16,
            5 => Self::U16,
            6 => Self::I8,
            7 => Self::U8,
            8 => Self::F64,
            9 => Self::F32,
            _ => Self::I64,
        }
    }
}

unsafe fn normalize_gp_ret(raw: u64, rk: RetKind) -> i64 {
    match rk {
        RetKind::Void => 0,
        RetKind::I32 => (raw as i32) as i64,
        RetKind::U32 => (raw as u32) as i64,
        RetKind::I16 => (raw as i16) as i64,
        RetKind::U16 => (raw as u16) as i64,
        RetKind::I8 => (raw as i8) as i64,
        RetKind::U8 => (raw as u8) as i64,
        _ => raw as i64,
    }
}

pub unsafe fn dispatch_extern_call(
    sym_ptr: usize,
    rk: RetKind,
    arg_kinds: &[u8],
    args: &[u64],
) -> Result<i64, String> {
    if sym_ptr == 0 {
        return Err("null symbol pointer".to_string());
    }
    let has_fp = arg_kinds.iter().any(|&b| b == b'd' || b == b'f');
    if !has_fp {
        if rk == RetKind::F64 {
            let v: f64 = match args.len() {
                0 => (std::mem::transmute::<usize, unsafe extern "C" fn() -> f64>(sym_ptr))(),
                1 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64) -> f64>(sym_ptr))(args[0]),
                2 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64) -> f64>(sym_ptr))(args[0], args[1]),
                3 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64) -> f64>(sym_ptr))(args[0], args[1], args[2]),
                4 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64) -> f64>(sym_ptr))(args[0], args[1], args[2], args[3]),
                _ => return Err("unsupported f64-ret integer arity > 4".to_string()),
            };
            return Ok(v.to_bits() as i64);
        }
        if rk == RetKind::F32 {
            let v: f32 = match args.len() {
                0 => (std::mem::transmute::<usize, unsafe extern "C" fn() -> f32>(sym_ptr))(),
                1 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64) -> f32>(sym_ptr))(args[0]),
                2 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64) -> f32>(sym_ptr))(args[0], args[1]),
                _ => return Err("unsupported f32-ret integer arity > 2".to_string()),
            };
            return Ok((v as f64).to_bits() as i64);
        }
        let raw: u64 = match args.len() {
            0 => (std::mem::transmute::<usize, unsafe extern "C" fn() -> u64>(sym_ptr))(),
            1 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64) -> u64>(sym_ptr))(args[0]),
            2 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64) -> u64>(sym_ptr))(args[0], args[1]),
            3 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2]),
            4 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3]),
            5 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4]),
            6 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4], args[5]),
            7 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4], args[5], args[6]),
            8 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7]),
            9 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8]),
            10 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9]),
            11 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9], args[10]),
            12 => (std::mem::transmute::<usize, unsafe extern "C" fn(u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64, u64) -> u64>(sym_ptr))(args[0], args[1], args[2], args[3], args[4], args[5], args[6], args[7], args[8], args[9], args[10], args[11]),
            _ => return Err("unsupported integer/pointer arity > 12".to_string()),
        };
        return Ok(normalize_gp_ret(raw, rk));
    }

    // Floating-point and mixed-register signatures
    let f = |idx: usize| -> f64 { f64::from_bits(args[idx]) };
    let f32v = |idx: usize| -> f32 { f64::from_bits(args[idx]) as f32 };
    match (rk, arg_kinds) {
        (RetKind::F64, b"d") => {
            let fn_p: unsafe extern "C" fn(f64) -> f64 = std::mem::transmute(sym_ptr);
            Ok(fn_p(f(0)).to_bits() as i64)
        }
        (RetKind::F64, b"dd") => {
            let fn_p: unsafe extern "C" fn(f64, f64) -> f64 = std::mem::transmute(sym_ptr);
            Ok(fn_p(f(0), f(1)).to_bits() as i64)
        }
        (RetKind::F64, b"ddd") => {
            let fn_p: unsafe extern "C" fn(f64, f64, f64) -> f64 = std::mem::transmute(sym_ptr);
            Ok(fn_p(f(0), f(1), f(2)).to_bits() as i64)
        }
        (RetKind::F64, b"dddd") => {
            let fn_p: unsafe extern "C" fn(f64, f64, f64, f64) -> f64 = std::mem::transmute(sym_ptr);
            Ok(fn_p(f(0), f(1), f(2), f(3)).to_bits() as i64)
        }
        (RetKind::F64, b"id") | (RetKind::F64, b"pd") => {
            let fn_p: unsafe extern "C" fn(u64, f64) -> f64 = std::mem::transmute(sym_ptr);
            Ok(fn_p(args[0], f(1)).to_bits() as i64)
        }
        (RetKind::F64, b"di") | (RetKind::F64, b"dp") => {
            let fn_p: unsafe extern "C" fn(f64, u64) -> f64 = std::mem::transmute(sym_ptr);
            Ok(fn_p(f(0), args[1]).to_bits() as i64)
        }
        (RetKind::F32, b"f") => {
            let fn_p: unsafe extern "C" fn(f32) -> f32 = std::mem::transmute(sym_ptr);
            Ok((fn_p(f32v(0)) as f64).to_bits() as i64)
        }
        (RetKind::F32, b"ff") => {
            let fn_p: unsafe extern "C" fn(f32, f32) -> f32 = std::mem::transmute(sym_ptr);
            Ok((fn_p(f32v(0), f32v(1)) as f64).to_bits() as i64)
        }
        (_, b"d") => {
            let fn_p: unsafe extern "C" fn(f64) -> u64 = std::mem::transmute(sym_ptr);
            Ok(normalize_gp_ret(fn_p(f(0)), rk))
        }
        (_, b"dd") => {
            let fn_p: unsafe extern "C" fn(f64, f64) -> u64 = std::mem::transmute(sym_ptr);
            Ok(normalize_gp_ret(fn_p(f(0), f(1)), rk))
        }
        (_, b"pd") | (_, b"id") => {
            let fn_p: unsafe extern "C" fn(u64, f64) -> u64 = std::mem::transmute(sym_ptr);
            Ok(normalize_gp_ret(fn_p(args[0], f(1)), rk))
        }
        _ => Err(format!(
            "unsupported mixed float FFI signature '{}'",
            String::from_utf8_lossy(arg_kinds)
        )),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_extern_call(
    sym_ptr: i64,
    ret_kind: i64,
    arg_kinds: *const c_char,
    args: *const i64,
    argc: i64,
    out_ret: *mut i64,
) -> i64 {
    if sym_ptr == 0 || argc < 0 {
        return 0;
    }
    let n = argc as usize;
    let slice_u64: &[u64] = if n == 0 || args.is_null() {
        &[]
    } else {
        std::slice::from_raw_parts(args as *const u64, n)
    };
    let kinds: Vec<u8> = if arg_kinds.is_null() {
        vec![b'i'; n]
    } else {
        c_bytes_unchecked(arg_kinds).to_vec()
    };
    match dispatch_extern_call(sym_ptr as usize, RetKind::from_code(ret_kind), &kinds, slice_u64) {
        Ok(v) => {
            if !out_ret.is_null() {
                *out_ret = v;
            }
            1
        }
        Err(e) => {
            lock_ext().last_error = e;
            0
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_low_extern_invoke_tagged(
    lib_name: *const c_char,
    sym_name: *const c_char,
    ret_kind: *const c_char,
    tagged_args: *mut c_void,
) -> *mut c_char {
    let lib = if lib_name.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(lib_name)).into_owned()
    };
    let sym = if sym_name.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(sym_name)).into_owned()
    };
    let rk_str = if ret_kind.is_null() {
        "int64".to_string()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(ret_kind)).into_owned()
    };
    let rk_lower = rk_str.trim().to_ascii_lowercase();
    let rk = RetKind::from_name(&rk_lower);

    let sym_addr = match resolve_extern_symbol(&lib, &sym) {
        Ok(a) => a,
        Err(e) => return c_malloc_str(&format!("err:{}", e)),
    };

    let n = if tagged_args.is_null() {
        0
    } else {
        flux_collection_len(tagged_args).max(0) as usize
    };
    let mut kinds: Vec<u8> = Vec::with_capacity(n);
    let mut raw_args: Vec<u64> = Vec::with_capacity(n);
    let mut pinned_cstrs: Vec<CString> = Vec::new();

    for i in 1..=n {
        let p = flux_list_get_val(tagged_args, i as i64) as usize as *const c_char;
        let item = if p.is_null() {
            String::new()
        } else {
            String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned()
        };
        if let Some(rest) = item.strip_prefix("s:") {
            let cs = CString::new(rest).unwrap_or_else(|_| CString::new("").unwrap());
            let addr = cs.as_ptr() as usize as u64;
            pinned_cstrs.push(cs);
            kinds.push(b'p');
            raw_args.push(addr);
        } else if let Some(rest) = item.strip_prefix("d:") {
            let v: f64 = rest.trim().parse().unwrap_or(0.0);
            kinds.push(b'd');
            raw_args.push(v.to_bits());
        } else if let Some(rest) = item.strip_prefix("f:") {
            let v: f64 = rest.trim().parse().unwrap_or(0.0);
            kinds.push(b'f');
            raw_args.push(v.to_bits());
        } else if let Some(rest) = item.strip_prefix("p:") {
            let v: u64 = rest.trim().parse::<i64>().unwrap_or(0) as u64;
            kinds.push(b'p');
            raw_args.push(v);
        } else if let Some(rest) = item.strip_prefix("b:") {
            let v: u64 = if rest.trim() == "1" || rest.trim().eq_ignore_ascii_case("true") {
                1
            } else {
                0
            };
            kinds.push(b'i');
            raw_args.push(v);
        } else {
            let payload = item.strip_prefix("i:").unwrap_or(item.as_str());
            let v: u64 = payload.trim().parse::<i64>().unwrap_or(0) as u64;
            kinds.push(b'i');
            raw_args.push(v);
        }
    }

    let res = dispatch_extern_call(sym_addr, rk, &kinds, &raw_args);
    drop(pinned_cstrs);

    match res {
        Ok(raw) => match rk_lower.as_str() {
            "void" | "nil" => c_malloc_str("ok:v:0"),
            "bool" => c_malloc_str(if raw != 0 { "ok:b:1" } else { "ok:b:0" }),
            "float64" | "f64" | "double" | "float" | "float32" | "f32" => {
                c_malloc_str(&format!("ok:f:{:?}", f64::from_bits(raw as u64)))
            }
            "string" => {
                if raw == 0 {
                    c_malloc_str("ok:s:")
                } else {
                    let s = String::from_utf8_lossy(c_bytes_unchecked(raw as usize as *const c_char));
                    c_malloc_str(&format!("ok:s:{}", s))
                }
            }
            _ => c_malloc_str(&format!("ok:i:{}", raw)),
        },
        Err(e) => c_malloc_str(&format!("err:{}", e)),
    }
}
