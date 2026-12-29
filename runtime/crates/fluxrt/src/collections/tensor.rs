//! Multi-dimensional Tensor primitives (`FluxTensor`, 4 ABI symbols).

use crate::ffi_alloc::{calloc, free, malloc};
use std::ffi::c_void;
use std::ptr;

#[repr(C)]
pub struct FluxTensor {
    pub shape: *mut i64,
    pub strides: *mut i64,
    pub ndim: i64,
    pub total_elements: i64,
    pub data: *mut f64,
}

#[no_mangle]
pub unsafe extern "C" fn flux_tensor_create(shape: *const i64, ndim: i64) -> *mut FluxTensor {
    if shape.is_null() || ndim <= 0 {
        return ptr::null_mut();
    }
    let t = malloc(std::mem::size_of::<FluxTensor>()) as *mut FluxTensor;
    if t.is_null() {
        return ptr::null_mut();
    }
    let n = ndim as usize;
    (*t).ndim = ndim;
    (*t).shape = malloc(std::mem::size_of::<i64>() * n) as *mut i64;
    (*t).strides = malloc(std::mem::size_of::<i64>() * n) as *mut i64;
    if (*t).shape.is_null() || (*t).strides.is_null() {
        free((*t).shape as *mut c_void);
        free((*t).strides as *mut c_void);
        free(t as *mut c_void);
        return ptr::null_mut();
    }
    let mut total: i64 = 1;
    for i in (0..n).rev() {
        let dim = *shape.add(i);
        *(*t).shape.add(i) = dim;
        *(*t).strides.add(i) = total;
        total = total.saturating_mul(dim);
    }
    (*t).total_elements = total;
    (*t).data = calloc(total.max(0) as usize, std::mem::size_of::<f64>()) as *mut f64;
    t
}

#[no_mangle]
pub unsafe extern "C" fn flux_tensor_get(tensor: *mut FluxTensor, indices: *const i64) -> f64 {
    if tensor.is_null() || indices.is_null() || (*tensor).data.is_null() {
        return 0.0;
    }
    let mut offset: i64 = 0;
    for i in 0..((*tensor).ndim as usize) {
        offset += (*indices.add(i)) * (*(*tensor).strides.add(i));
    }
    if offset < 0 || offset >= (*tensor).total_elements {
        return 0.0;
    }
    *(*tensor).data.add(offset as usize)
}

#[no_mangle]
pub unsafe extern "C" fn flux_tensor_set(
    tensor: *mut FluxTensor,
    indices: *const i64,
    value: f64,
) {
    if tensor.is_null() || indices.is_null() || (*tensor).data.is_null() {
        return;
    }
    let mut offset: i64 = 0;
    for i in 0..((*tensor).ndim as usize) {
        offset += (*indices.add(i)) * (*(*tensor).strides.add(i));
    }
    if offset >= 0 && offset < (*tensor).total_elements {
        *(*tensor).data.add(offset as usize) = value;
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_tensor_free(tensor: *mut FluxTensor) {
    if tensor.is_null() {
        return;
    }
    if !(*tensor).shape.is_null() {
        free((*tensor).shape as *mut c_void);
    }
    if !(*tensor).strides.is_null() {
        free((*tensor).strides as *mut c_void);
    }
    if !(*tensor).data.is_null() {
        free((*tensor).data as *mut c_void);
    }
    free(tensor as *mut c_void);
}
