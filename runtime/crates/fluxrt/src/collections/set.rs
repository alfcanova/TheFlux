//! Heap-allocated String Set (`FluxSet`, 5 ABI symbols).

use crate::ffi_alloc::{c_strdup_ptr, calloc, free, malloc, realloc, strcmp};
use crate::mem::probe::flux_is_readable_ptr;
use crate::strings::flux_str_hash;
use std::ffi::{c_char, c_void};
use std::ptr;

const INITIAL_SET_CAP: usize = 16;
const FLUX_SET_MAGIC: u64 = 0x4653_4554_4944_5831;
const FLUX_SET_HASH_THRESHOLD: usize = 8;

#[repr(C)]
pub struct FluxSet {
    pub items: *mut *mut c_char,
    pub count: usize,
    pub capacity: usize,
}

#[repr(C)]
struct FluxSetHashIndex {
    slots: *mut usize, // 0 = empty, >0 = item_idx + 1
    item_hashes: *mut u32,
    bucket_cap: usize,
    hash_cap: usize,
}

#[repr(C)]
struct FluxSetObj {
    base: FluxSet,
    magic: u64,
    hash_idx: *mut FluxSetHashIndex,
}

#[inline]
unsafe fn as_set_obj(set: *mut FluxSet) -> *mut FluxSetObj {
    if set.is_null() {
        return ptr::null_mut();
    }
    let obj = set as *mut FluxSetObj;
    if (*obj).magic == FLUX_SET_MAGIC {
        obj
    } else {
        ptr::null_mut()
    }
}

unsafe fn set_index_rehash(obj: *mut FluxSetObj, new_bucket_cap: usize) -> bool {
    if obj.is_null() {
        return false;
    }
    let need_ecap = (*obj).base.capacity.max(16);
    let mut idx = (*obj).hash_idx;
    if idx.is_null() {
        idx = calloc(1, std::mem::size_of::<FluxSetHashIndex>()) as *mut FluxSetHashIndex;
        if idx.is_null() {
            return false;
        }
        (*idx).hash_cap = need_ecap;
        (*idx).item_hashes = malloc(std::mem::size_of::<u32>() * need_ecap) as *mut u32;
        if (*idx).item_hashes.is_null() {
            free(idx as *mut c_void);
            return false;
        }
        for i in 0..(*obj).base.count {
            *(*idx).item_hashes.add(i) = flux_str_hash(*(*obj).base.items.add(i));
        }
        (*obj).hash_idx = idx;
    } else if need_ecap > (*idx).hash_cap {
        let nh = realloc(
            (*idx).item_hashes as *mut c_void,
            std::mem::size_of::<u32>() * need_ecap,
        ) as *mut u32;
        if nh.is_null() {
            return false;
        }
        (*idx).item_hashes = nh;
        (*idx).hash_cap = need_ecap;
    }

    let new_slots = calloc(new_bucket_cap, std::mem::size_of::<usize>()) as *mut usize;
    if new_slots.is_null() {
        return false;
    }
    let mask = new_bucket_cap - 1;
    for i in 0..(*obj).base.count {
        let mut pos = (*(*idx).item_hashes.add(i) as usize) & mask;
        while *new_slots.add(pos) != 0 {
            pos = (pos + 1) & mask;
        }
        *new_slots.add(pos) = i + 1;
    }
    free((*idx).slots as *mut c_void);
    (*idx).slots = new_slots;
    (*idx).bucket_cap = new_bucket_cap;
    true
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_create(mut initial_cap: usize) -> *mut FluxSet {
    if initial_cap == 0 {
        initial_cap = INITIAL_SET_CAP;
    }
    let obj = malloc(std::mem::size_of::<FluxSetObj>()) as *mut FluxSetObj;
    if obj.is_null() {
        return ptr::null_mut();
    }
    let items = malloc(std::mem::size_of::<*mut c_char>() * initial_cap) as *mut *mut c_char;
    if items.is_null() {
        free(obj as *mut c_void);
        return ptr::null_mut();
    }
    (*obj).base = FluxSet {
        items,
        count: 0,
        capacity: initial_cap,
    };
    (*obj).magic = FLUX_SET_MAGIC;
    (*obj).hash_idx = ptr::null_mut();
    &mut (*obj).base
}

unsafe fn set_has_with_hash(
    set: *mut FluxSet,
    mut item: *const c_char,
    out_hash: Option<&mut u32>,
) -> bool {
    if set.is_null() || item.is_null() {
        return false;
    }
    let _item_buf;
    if !flux_is_readable_ptr(item as *const c_void, 1) {
        _item_buf = format!("{}\0", item as isize);
        item = _item_buf.as_ptr() as *const c_char;
    }
    let obj = as_set_obj(set);
    if !obj.is_null()
        && !(*obj).hash_idx.is_null()
        && !(*(*obj).hash_idx).slots.is_null()
        && (*(*obj).hash_idx).bucket_cap > 0
    {
        let h = flux_str_hash(item);
        if let Some(oh) = out_hash {
            *oh = h;
        }
        let idx = (*obj).hash_idx;
        let mask = (*idx).bucket_cap - 1;
        let mut pos = (h as usize) & mask;
        loop {
            let sv = *(*idx).slots.add(pos);
            if sv == 0 {
                return false;
            }
            let iidx = sv - 1;
            let s = *(*set).items.add(iidx);
            if *(*idx).item_hashes.add(iidx) == h
                && !s.is_null()
                && flux_is_readable_ptr(s as *const c_void, 1)
                && strcmp(s, item) == 0
            {
                return true;
            }
            pos = (pos + 1) & mask;
        }
    }
    for i in 0..(*set).count {
        let s = *(*set).items.add(i);
        if !s.is_null()
            && flux_is_readable_ptr(s as *const c_void, 1)
            && strcmp(s, item) == 0
        {
            return true;
        }
    }
    false
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_add(set: *mut FluxSet, mut item: *const c_char) {
    if set.is_null() || item.is_null() {
        return;
    }
    let _item_buf;
    if !flux_is_readable_ptr(item as *const c_void, 1) {
        _item_buf = format!("{}\0", item as isize);
        item = _item_buf.as_ptr() as *const c_char;
    }
    let mut khash: u32 = 0;
    let obj = as_set_obj(set);
    let has_idx = !obj.is_null()
        && !(*obj).hash_idx.is_null()
        && !(*(*obj).hash_idx).slots.is_null();
    let exists = if has_idx {
        set_has_with_hash(set, item, Some(&mut khash))
    } else {
        set_has_with_hash(set, item, None)
    };
    if exists {
        return;
    }

    if (*set).count >= (*set).capacity {
        let new_cap = (*set).capacity * 2;
        let new_items = realloc(
            (*set).items as *mut c_void,
            std::mem::size_of::<*mut c_char>() * new_cap,
        ) as *mut *mut c_char;
        if new_items.is_null() {
            return;
        }
        (*set).items = new_items;
        (*set).capacity = new_cap;
    }
    let idx_new = (*set).count;
    *(*set).items.add(idx_new) = c_strdup_ptr(item);
    (*set).count = idx_new + 1;

    if !obj.is_null() {
        if (*obj).hash_idx.is_null() {
            if (*set).count > FLUX_SET_HASH_THRESHOLD {
                let mut bcap: usize = 32;
                while bcap * 7 < (*set).count * 10 {
                    bcap *= 2;
                }
                set_index_rehash(obj, bcap);
            }
        } else {
            let hidx = (*obj).hash_idx;
            if !has_idx {
                khash = flux_str_hash(item);
            }
            if idx_new >= (*hidx).hash_cap {
                let nc = (*set).capacity.max(16);
                let nh = realloc(
                    (*hidx).item_hashes as *mut c_void,
                    std::mem::size_of::<u32>() * nc,
                ) as *mut u32;
                if nh.is_null() {
                    return;
                }
                (*hidx).item_hashes = nh;
                (*hidx).hash_cap = nc;
            }
            *(*hidx).item_hashes.add(idx_new) = khash;
            if (*set).count * 10 >= (*hidx).bucket_cap * 7 {
                set_index_rehash(obj, (*hidx).bucket_cap * 2);
            } else {
                let mask = (*hidx).bucket_cap - 1;
                let mut pos = (khash as usize) & mask;
                while *(*hidx).slots.add(pos) != 0 {
                    pos = (pos + 1) & mask;
                }
                *(*hidx).slots.add(pos) = idx_new + 1;
            }
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_has(set: *mut FluxSet, item: *const c_char) -> bool {
    set_has_with_hash(set, item, None)
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_len(set: *mut FluxSet) -> usize {
    if set.is_null() {
        0
    } else {
        (*set).count
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_set_free(set: *mut FluxSet) {
    if set.is_null() {
        return;
    }
    let obj = as_set_obj(set);
    if obj.is_null() {
        return; // Safety: only free FluxSetObj allocated by flux_set_create
    }
    if !(*obj).hash_idx.is_null() {
        let h = (*obj).hash_idx;
        free((*h).slots as *mut c_void);
        free((*h).item_hashes as *mut c_void);
        free(h as *mut c_void);
        (*obj).hash_idx = ptr::null_mut();
    }
    for i in 0..(*set).count {
        free(*(*set).items.add(i) as *mut c_void);
    }
    free((*set).items as *mut c_void);
    (*obj).magic = 0;
    free(obj as *mut c_void);
}
