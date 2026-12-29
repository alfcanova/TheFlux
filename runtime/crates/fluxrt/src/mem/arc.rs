//! Atomic Reference Counting allocator (`flux_arc_*`, 3 ABI symbols).

use crate::ffi_alloc::{free, malloc, FluxTypeTag};
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicI32, Ordering};

#[repr(C)]
pub struct FluxArcHeader {
    pub ref_count: AtomicI32,
    pub tag: FluxTypeTag,
    pub destructor: Option<unsafe extern "C" fn(*mut c_void)>,
}

#[no_mangle]
pub unsafe extern "C" fn flux_arc_alloc(
    size: usize,
    tag: FluxTypeTag,
    destructor: Option<unsafe extern "C" fn(*mut c_void)>,
) -> *mut c_void {
    let total = match std::mem::size_of::<FluxArcHeader>().checked_add(size) {
        Some(t) => t,
        None => return ptr::null_mut(),
    };
    let header = malloc(total) as *mut FluxArcHeader;
    if header.is_null() {
        return ptr::null_mut();
    }
    ptr::write(
        header,
        FluxArcHeader {
            ref_count: AtomicI32::new(1),
            tag,
            destructor,
        },
    );
    header.add(1) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_arc_retain(ptr_in: *mut c_void) -> *mut c_void {
    if ptr_in.is_null() {
        return ptr::null_mut();
    }
    let header = (ptr_in as *mut FluxArcHeader).sub(1);
    (*header).ref_count.fetch_add(1, Ordering::Relaxed);
    ptr_in
}

#[no_mangle]
pub unsafe extern "C" fn flux_arc_release(ptr_in: *mut c_void) {
    if ptr_in.is_null() {
        return;
    }
    let header = (ptr_in as *mut FluxArcHeader).sub(1);
    if (*header).ref_count.fetch_sub(1, Ordering::AcqRel) <= 1 {
        if let Some(dtor) = (*header).destructor {
            dtor(ptr_in);
        }
        free(header as *mut c_void);
    }
}
