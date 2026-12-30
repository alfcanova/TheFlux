//! Fast Hash-Indexed Map conforming to Flux SIMD layout (`flux_map_*`, `flux_hashmap_*`, `flux_list_to_map`, 14 ABI symbols).

use crate::collections::list::{
    flux_float_to_str, flux_infer_tag, flux_is_collection_ptr, flux_is_cstr_ptr, flux_list_create,
    flux_list_push_tagged, flux_list_to_str, flux_set_last_tag, flux_set_to_str, flux_val_to_float,
    flux_val_to_str, FLUX_MAP_OBJ_MAGIC, FLUX_MAX_COLLECTION_CAP,
};
use crate::core::panic::panic_str;
use crate::ffi_alloc::{
    c_bytes_unchecked, c_malloc_bytes, c_malloc_str, c_strdup_ptr, calloc, free, malloc, realloc,
    strcmp, FluxSimdList, FluxSimdRow,
};
use crate::mem::arena::{flux_tls_obj_alloc, flux_tls_str_dup};
use crate::mem::probe::flux_is_readable_ptr;
use crate::strings::flux_str_hash;
use std::ffi::{c_char, c_void};
use std::io::{self, Write};
use std::ptr;

const FLUX_MAP_HASH_THRESHOLD: i64 = 8;

#[repr(C)]
#[derive(Copy, Clone)]
struct FluxMapEntry {
    key_ptr: i64,
    tag: i64,
    val: i64,
}

#[repr(C)]
struct FluxMapHashIndex {
    slots: *mut i64, // 0 = empty, >0 = entry_index + 1
    entry_hashes: *mut u32,
    bucket_cap: u32, // always power of 2
    entry_cap: u32,
}

#[repr(C)]
struct FluxMapObj {
    hdr: FluxSimdList,
    magic: u64,
    hash_idx: *mut FluxMapHashIndex,
}

#[inline]
unsafe fn as_map_obj(map: *mut FluxSimdList) -> *mut FluxMapObj {
    if map.is_null() || (*map).kind != 2 {
        return ptr::null_mut();
    }
    let obj = map as *mut FluxMapObj;
    if (*obj).magic == FLUX_MAP_OBJ_MAGIC {
        obj
    } else {
        ptr::null_mut()
    }
}

#[inline]
unsafe fn validate_map_obj(p: *const c_void) -> *mut FluxMapObj {
    if p.is_null() || ((p as usize) & 7) != 0 {
        return ptr::null_mut();
    }
    if !flux_is_readable_ptr(
        p,
        std::mem::size_of::<FluxSimdList>() + std::mem::size_of::<u64>(),
    ) {
        return ptr::null_mut();
    }
    let l = p as *const FluxSimdList;
    if (*l).kind != 2
        || (*l).len < 0
        || (*l).len > FLUX_MAX_COLLECTION_CAP
        || (*l).cap < (*l).len
        || (*l).cap > FLUX_MAX_COLLECTION_CAP
    {
        return ptr::null_mut();
    }
    let mut magic: u64 = 0;
    ptr::copy_nonoverlapping(
        (p as *const u8).add(std::mem::size_of::<FluxSimdList>()),
        &mut magic as *mut u64 as *mut u8,
        std::mem::size_of::<u64>(),
    );
    if magic == FLUX_MAP_OBJ_MAGIC {
        p as *mut FluxMapObj
    } else {
        ptr::null_mut()
    }
}

unsafe fn map_index_rehash(obj: *mut FluxMapObj, new_bucket_cap: u32) -> bool {
    if obj.is_null() {
        return false;
    }
    let new_ecap = if (*obj).hdr.cap > 16 {
        (*obj).hdr.cap as u32
    } else {
        16u32
    };
    let mut idx = (*obj).hash_idx;
    if idx.is_null() {
        idx = calloc(1, std::mem::size_of::<FluxMapHashIndex>()) as *mut FluxMapHashIndex;
        if idx.is_null() {
            return false;
        }
        (*idx).entry_cap = new_ecap;
        (*idx).entry_hashes = malloc((new_ecap as usize) * std::mem::size_of::<u32>()) as *mut u32;
        if (*idx).entry_hashes.is_null() {
            free(idx as *mut c_void);
            return false;
        }
        let entries = (*obj).hdr.data_ptr as usize as *const FluxMapEntry;
        for i in 0..(*obj).hdr.len {
            let k = if !entries.is_null() {
                (*entries.add(i as usize)).key_ptr as usize as *const c_char
            } else {
                ptr::null()
            };
            *(*idx).entry_hashes.add(i as usize) = flux_str_hash(k);
        }
        (*obj).hash_idx = idx;
    } else if new_ecap > (*idx).entry_cap {
        let nh = realloc(
            (*idx).entry_hashes as *mut c_void,
            (new_ecap as usize) * std::mem::size_of::<u32>(),
        ) as *mut u32;
        if nh.is_null() {
            return false;
        }
        (*idx).entry_hashes = nh;
        (*idx).entry_cap = new_ecap;
    }

    let new_slots = calloc(new_bucket_cap as usize, std::mem::size_of::<i64>()) as *mut i64;
    if new_slots.is_null() {
        return false;
    }
    let mask = new_bucket_cap - 1;
    for i in 0..(*obj).hdr.len {
        let mut pos = (*(*idx).entry_hashes.add(i as usize)) & mask;
        while *new_slots.add(pos as usize) != 0 {
            pos = (pos + 1) & mask;
        }
        *new_slots.add(pos as usize) = i + 1;
    }
    free((*idx).slots as *mut c_void);
    (*idx).slots = new_slots;
    (*idx).bucket_cap = new_bucket_cap;
    true
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_build(cap: i64) -> *mut c_void {
    let init_cap = if cap > 0 { cap } else { 8 };
    if init_cap > FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_map_build: capacity exceeded (requested={}, max={})",
            init_cap, FLUX_MAX_COLLECTION_CAP
        ));
    }
    let obj = flux_tls_obj_alloc(std::mem::size_of::<FluxMapObj>()) as *mut FluxMapObj;
    if obj.is_null() {
        panic_str("flux_map_build: failed to allocate FluxMapObj");
    }
    let alloc_bytes = (init_cap as usize) * std::mem::size_of::<FluxMapEntry>();
    let d = malloc(alloc_bytes) as *mut FluxMapEntry;
    if d.is_null() {
        panic_str(&format!(
            "flux_map_build: out of memory allocating {} bytes (cap={})",
            alloc_bytes, init_cap
        ));
    }
    (*obj).hdr = FluxSimdList {
        len: 0,
        cap: init_cap,
        tag: 7,
        data_ptr: d as usize as i64,
        kind: 2,
    };
    (*obj).magic = FLUX_MAP_OBJ_MAGIC;
    (*obj).hash_idx = ptr::null_mut();
    &mut (*obj).hdr as *mut FluxSimdList as *mut c_void
}

unsafe fn map_grow(map: *mut FluxSimdList, min_cap: i64) {
    if map.is_null() || min_cap <= 0 {
        return;
    }
    if min_cap > FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_map: capacity exceeded (requested={}, max={})",
            min_cap, FLUX_MAX_COLLECTION_CAP
        ));
    }
    if (*map).cap >= min_cap {
        return;
    }
    let mut new_cap = (*map).cap.saturating_mul(2);
    if new_cap < min_cap {
        new_cap = min_cap;
    }
    if new_cap > FLUX_MAX_COLLECTION_CAP {
        new_cap = FLUX_MAX_COLLECTION_CAP;
    }
    let alloc_bytes = (new_cap as usize) * std::mem::size_of::<FluxMapEntry>();
    let new_entries =
        realloc((*map).data_ptr as usize as *mut c_void, alloc_bytes) as *mut FluxMapEntry;
    if new_entries.is_null() {
        panic_str(&format!(
            "flux_map: out of memory growing to {} bytes (cap={})",
            alloc_bytes, new_cap
        ));
    }
    (*map).data_ptr = new_entries as usize as i64;
    (*map).cap = new_cap;
}

unsafe fn map_find_entry_hash_checked(
    map: *mut FluxSimdList,
    mut key: *const c_char,
    out_hash: Option<&mut u32>,
    key_checked: bool,
) -> i64 {
    if map.is_null() || key.is_null() || (*map).len <= 0 || (*map).data_ptr == 0 {
        if let Some(oh) = out_hash {
            if !key.is_null() && (key_checked || flux_is_readable_ptr(key as *const c_void, 1)) {
                *oh = flux_str_hash(key);
            } else {
                *oh = 0;
            }
        }
        return -1;
    }
    let _key_buf;
    if !key_checked && !flux_is_readable_ptr(key as *const c_void, 1) {
        _key_buf = format!("{}\0", key as isize);
        key = _key_buf.as_ptr() as *const c_char;
    }
    let entries = (*map).data_ptr as usize as *const FluxMapEntry;
    let obj = as_map_obj(map);
    if !obj.is_null()
        && !(*obj).hash_idx.is_null()
        && !(*(*obj).hash_idx).slots.is_null()
        && (*(*obj).hash_idx).bucket_cap > 0
    {
        let h = flux_str_hash(key);
        if let Some(oh) = out_hash {
            *oh = h;
        }
        let idx = (*obj).hash_idx;
        let mask = (*idx).bucket_cap - 1;
        let mut pos = h & mask;
        let k0 = *(key as *const u8);
        loop {
            let sv = *(*idx).slots.add(pos as usize);
            if sv == 0 {
                return -1;
            }
            let eidx = (sv - 1) as usize;
            if *(*idx).entry_hashes.add(eidx) == h {
                let k = (*entries.add(eidx)).key_ptr as usize as *const c_char;
                if !k.is_null() && *(k as *const u8) == k0 && strcmp(k, key) == 0 {
                    return eidx as i64;
                }
            }
            pos = (pos + 1) & mask;
        }
    }
    let k0 = *(key as *const u8);
    for i in 0..(*map).len {
        let k = (*entries.add(i as usize)).key_ptr as usize as *const c_char;
        if !k.is_null()
            && (!obj.is_null() || flux_is_readable_ptr(k as *const c_void, 1))
            && *(k as *const u8) == k0
            && strcmp(k, key) == 0
        {
            return i;
        }
    }
    -1
}

#[inline]
unsafe fn map_find_entry(map: *mut FluxSimdList, key: *const c_char) -> i64 {
    map_find_entry_hash_checked(map, key, None, false)
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_set(
    p: *mut c_void,
    mut key: *const c_char,
    mut vtag: i64,
    vval: i64,
) -> *mut c_void {
    if p.is_null() || key.is_null() {
        return p;
    }
    let _key_buf;
    if !flux_is_readable_ptr(key as *const c_void, 1) {
        _key_buf = format!("{}\0", key as isize);
        key = _key_buf.as_ptr() as *const c_char;
    }
    if vtag == 0 {
        vtag = flux_infer_tag(0, vval);
    }
    let map = p as *mut FluxSimdList;
    let mut khash: u32 = 0;
    let obj = as_map_obj(map);
    let has_hash = !obj.is_null()
        && !(*obj).hash_idx.is_null()
        && !(*(*obj).hash_idx).slots.is_null();
    let idx = if has_hash {
        map_find_entry_hash_checked(map, key, Some(&mut khash), true)
    } else {
        map_find_entry_hash_checked(map, key, None, true)
    };
    let mut entries = (*map).data_ptr as usize as *mut FluxMapEntry;
    if idx >= 0 {
        if !entries.is_null() {
            let e = entries.add(idx as usize);
            (*e).tag = vtag;
            (*e).val = vval;
        }
        return p;
    }
    if (*map).len >= FLUX_MAX_COLLECTION_CAP {
        panic_str(&format!(
            "flux_map_set: capacity exceeded (requested={}, max={})",
            (*map).len + 1,
            FLUX_MAX_COLLECTION_CAP
        ));
    }
    map_grow(map, (*map).len + 1);
    if (*map).cap < (*map).len + 1 {
        return p;
    }
    entries = (*map).data_ptr as usize as *mut FluxMapEntry;
    if entries.is_null() {
        return p;
    }
    let n = (*map).len;
    let e = entries.add(n as usize);
    (*e).key_ptr = flux_tls_str_dup(key) as usize as i64;
    (*e).tag = vtag;
    (*e).val = vval;
    (*map).len = n + 1;

    if !obj.is_null() {
        if (*obj).hash_idx.is_null() {
            if (*map).len > FLUX_MAP_HASH_THRESHOLD {
                let mut bcap: u32 = 32;
                while (bcap as i64) * 7 < (*map).len * 10 {
                    bcap *= 2;
                }
                map_index_rehash(obj, bcap);
            }
        } else {
            let hidx = (*obj).hash_idx;
            if !has_hash {
                khash = flux_str_hash(key);
            }
            if (n as u32) >= (*hidx).entry_cap {
                let ne = if (*map).cap > 16 {
                    (*map).cap as u32
                } else {
                    16u32
                };
                let nh = realloc(
                    (*hidx).entry_hashes as *mut c_void,
                    (ne as usize) * std::mem::size_of::<u32>(),
                ) as *mut u32;
                if nh.is_null() {
                    return p;
                }
                (*hidx).entry_hashes = nh;
                (*hidx).entry_cap = ne;
            }
            *(*hidx).entry_hashes.add(n as usize) = khash;
            if (*map).len * 10 >= ((*hidx).bucket_cap as i64) * 7 {
                map_index_rehash(obj, (*hidx).bucket_cap * 2);
            } else {
                let mask = (*hidx).bucket_cap - 1;
                let mut pos = khash & mask;
                while *(*hidx).slots.add(pos as usize) != 0 {
                    pos = (pos + 1) & mask;
                }
                *(*hidx).slots.add(pos as usize) = n + 1;
            }
        }
    }
    p
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_get(p: *mut c_void, key: *const c_char) -> i64 {
    let mobj = validate_map_obj(p as *const c_void);
    if key.is_null() || (mobj.is_null() && !flux_is_collection_ptr(p as *const c_void, 2)) {
        flux_set_last_tag(0, 0);
        return 0;
    }
    let map = p as *mut FluxSimdList;
    let idx = map_find_entry(map, key);
    if idx >= 0 {
        let entries = (*map).data_ptr as usize as *const FluxMapEntry;
        let e = *entries.add(idx as usize);
        flux_set_last_tag(e.tag, e.val);
        return e.val;
    }
    flux_set_last_tag(0, 0);
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_get_float(p: *mut c_void, key: *const c_char) -> f64 {
    let mobj = validate_map_obj(p as *const c_void);
    if key.is_null() || (mobj.is_null() && !flux_is_collection_ptr(p as *const c_void, 2)) {
        return 0.0;
    }
    let map = p as *mut FluxSimdList;
    let idx = map_find_entry(map, key);
    if idx >= 0 {
        let entries = (*map).data_ptr as usize as *const FluxMapEntry;
        let e = *entries.add(idx as usize);
        flux_set_last_tag(e.tag, e.val);
        if e.tag == 3 {
            return f64::from_bits(e.val as u64);
        }
        if e.tag == 2 || e.tag == 1 {
            return e.val as f64;
        }
        return flux_val_to_float(e.val);
    }
    0.0
}

#[no_mangle]
pub unsafe extern "C" fn flux_list_to_map(list: *mut c_void) -> *mut c_void {
    let m = flux_map_build(8);
    if list.is_null() || m.is_null() {
        return m;
    }
    if flux_is_collection_ptr(list as *const c_void, 2) {
        let src = list as *const FluxSimdList;
        let entries = (*src).data_ptr as usize as *const FluxMapEntry;
        for i in 0..(*src).len {
            let e = *entries.add(i as usize);
            let k = e.key_ptr as usize as *const c_char;
            if !k.is_null() {
                flux_map_set(m, k, e.tag, e.val);
            }
        }
        return m;
    }
    if flux_is_collection_ptr(list as *const c_void, 0)
        || flux_is_collection_ptr(list as *const c_void, 1)
    {
        let lst = list as *const FluxSimdList;
        let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
        if rows.is_null() {
            return m;
        }
        for i in 0..(*lst).len {
            let r = *rows.add(i as usize);
            let ep = r.val as usize as *const c_void;
            if flux_is_collection_ptr(ep, 0) {
                let pl = ep as *const FluxSimdList;
                let pr = (*pl).data_ptr as usize as *const FluxSimdRow;
                if !pr.is_null() && (*pl).len >= 2 {
                    let kr = *pr;
                    let vr = *pr.add(1);
                    if kr.tag == 4 && kr.val != 0 {
                        flux_map_set(m, kr.val as usize as *const c_char, vr.tag, vr.val);
                    } else {
                        let kstr = flux_val_to_str(kr.val);
                        if !kstr.is_null() {
                            flux_map_set(m, kstr, vr.tag, vr.val);
                            free(kstr as *mut c_void);
                        }
                    }
                    continue;
                }
            }
            let kbuf = format!("{}\0", i + 1);
            flux_map_set(m, kbuf.as_ptr() as *const c_char, r.tag, r.val);
        }
    }
    m
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_get_tag(p: *mut c_void, key: *const c_char) -> i64 {
    let mobj = validate_map_obj(p as *const c_void);
    if key.is_null() || (mobj.is_null() && !flux_is_collection_ptr(p as *const c_void, 2)) {
        return 0;
    }
    let map = p as *mut FluxSimdList;
    let idx = map_find_entry(map, key);
    if idx >= 0 {
        let entries = (*map).data_ptr as usize as *const FluxMapEntry;
        return (*entries.add(idx as usize)).tag;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_contains_key(p: *mut c_void, key: *const c_char) -> bool {
    let mobj = validate_map_obj(p as *const c_void);
    if key.is_null() || (mobj.is_null() && !flux_is_collection_ptr(p as *const c_void, 2)) {
        return false;
    }
    let map = p as *mut FluxSimdList;
    map_find_entry(map, key) >= 0
}

pub(crate) unsafe fn map_iter_kv(p: *const c_void) -> Vec<(String, i64, i64)> {
    let mut out = Vec::new();
    let mobj = validate_map_obj(p);
    if mobj.is_null() && !flux_is_collection_ptr(p, 2) {
        return out;
    }
    let map = p as *const FluxSimdList;
    if (*map).data_ptr == 0 || (*map).len <= 0 {
        return out;
    }
    let entries = (*map).data_ptr as usize as *const FluxMapEntry;
    for i in 0..(*map).len {
        let e = *entries.add(i as usize);
        if e.key_ptr != 0 {
            let k = String::from_utf8_lossy(c_bytes_unchecked(e.key_ptr as usize as *const c_char)).into_owned();
            out.push((k, e.tag, e.val));
        }
    }
    out
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_len(p: *mut c_void) -> usize {
    let mobj = validate_map_obj(p as *const c_void);
    if mobj.is_null() && !flux_is_collection_ptr(p as *const c_void, 2) {
        return 0;
    }
    (*(p as *const FluxSimdList)).len as usize
}

#[no_mangle]
pub unsafe extern "C" fn flux_hashmap_set_val(map: *mut c_void, key: *const c_char, val: i64) {
    let _ = flux_map_set(map, key, 2, val);
}

#[no_mangle]
pub unsafe extern "C" fn flux_hashmap_get_val(map: *mut c_void, key: *const c_char) -> i64 {
    flux_map_get(map, key)
}

unsafe fn append_map_val(out: &mut Vec<u8>, tag: i64, val: i64) {
    if tag == 4 {
        if (val as usize) < 0x10000 {
            out.extend_from_slice(format!("{}", val).as_bytes());
        } else {
            out.extend_from_slice(c_bytes_unchecked(val as usize as *const c_char));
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
    } else if flux_is_collection_ptr(val as usize as *const c_void, 2) {
        let s = flux_map_to_str(val as usize as *mut c_void);
        if !s.is_null() {
            out.extend_from_slice(c_bytes_unchecked(s));
            free(s as *mut c_void);
        } else {
            out.extend_from_slice(b"{}");
        }
    } else if flux_is_collection_ptr(val as usize as *const c_void, 0) {
        let s = flux_list_to_str(val as usize as *mut c_void);
        if !s.is_null() {
            out.extend_from_slice(c_bytes_unchecked(s));
            free(s as *mut c_void);
        } else {
            out.extend_from_slice(b"[]");
        }
    } else if flux_is_collection_ptr(val as usize as *const c_void, 1) {
        let s = flux_set_to_str(val as usize as *mut c_void);
        if !s.is_null() {
            out.extend_from_slice(c_bytes_unchecked(s));
            free(s as *mut c_void);
        } else {
            out.extend_from_slice(b"[]");
        }
    } else if flux_is_cstr_ptr(val as usize as *const c_void) {
        out.extend_from_slice(c_bytes_unchecked(val as usize as *const c_char));
    } else if tag == 2 {
        out.extend_from_slice(format!("{}", val).as_bytes());
    } else {
        let exp = ((val as u64) >> 52) & 0x7FF;
        if (0x380..=0x47F).contains(&exp) {
            let s = flux_float_to_str(f64::from_bits(val as u64));
            if !s.is_null() {
                out.extend_from_slice(c_bytes_unchecked(s));
                free(s as *mut c_void);
            } else {
                out.extend_from_slice(b"0.0");
            }
        } else {
            out.extend_from_slice(format!("{}", val).as_bytes());
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_to_str(p: *mut c_void) -> *mut c_char {
    if p.is_null() {
        return c_malloc_str("None");
    }
    if !flux_is_collection_ptr(p as *const c_void, 2) {
        if flux_is_collection_ptr(p as *const c_void, 0) {
            return flux_list_to_str(p);
        }
        if flux_is_collection_ptr(p as *const c_void, 1) {
            return flux_set_to_str(p);
        }
        if flux_is_readable_ptr(p as *const c_void, 1) {
            return c_strdup_ptr(p as *const c_char);
        }
        return c_malloc_str(&format!("{}", p as usize as i64));
    }
    let map = p as *mut FluxSimdList;
    if (*map).len == 0 {
        return c_malloc_str("{}");
    }
    let sname_idx = map_find_entry(map, b"_struct_name\0".as_ptr() as *const c_char);
    let entries = (*map).data_ptr as usize as *const FluxMapEntry;
    let mut out = Vec::<u8>::with_capacity(256);

    if sname_idx >= 0 {
        let sname = (*entries.add(sname_idx as usize)).val as usize as *const c_char;
        if !sname.is_null() {
            out.extend_from_slice(c_bytes_unchecked(sname));
        }
        out.push(b'(');
        let mut first = true;
        for i in 0..(*map).len {
            let e = *entries.add(i as usize);
            let k = e.key_ptr as usize as *const c_char;
            if k.is_null() {
                continue;
            }
            let kb = c_bytes_unchecked(k);
            if kb == b"_struct_name" || kb == b"_field_order" {
                continue;
            }
            if !first {
                out.extend_from_slice(b", ");
            }
            first = false;
            out.push(b'.');
            out.extend_from_slice(kb);
            out.extend_from_slice(b": ");
            append_map_val(&mut out, e.tag, e.val);
        }
        out.push(b')');
        return c_malloc_bytes(&out);
    }

    out.push(b'{');
    for i in 0..(*map).len {
        if i > 0 {
            out.extend_from_slice(b", ");
        }
        let e = *entries.add(i as usize);
        let k = e.key_ptr as usize as *const c_char;
        if !k.is_null() {
            out.extend_from_slice(c_bytes_unchecked(k));
        }
        out.extend_from_slice(b": ");
        append_map_val(&mut out, e.tag, e.val);
    }
    out.push(b'}');
    c_malloc_bytes(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_print(p: *mut c_void) {
    let s = flux_map_to_str(p);
    let mut out = io::stdout().lock();
    if !s.is_null() {
        let _ = out.write_all(c_bytes_unchecked(s));
        let _ = out.write_all(b"\n");
        let _ = out.flush();
        free(s as *mut c_void);
    } else {
        let _ = out.write_all(b"None\n");
        let _ = out.flush();
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_key_at(p: *mut c_void, idx: i64) -> *const c_char {
    if p.is_null() {
        return b"\0".as_ptr() as *const c_char;
    }
    let h = p as *const FluxSimdList;
    if idx < 1 || idx > (*h).len || (*h).data_ptr == 0 {
        return b"\0".as_ptr() as *const c_char;
    }
    let entries = (*h).data_ptr as usize as *const FluxMapEntry;
    let k = (*entries.add((idx - 1) as usize)).key_ptr as usize as *const c_char;
    if k.is_null() {
        b"\0".as_ptr() as *const c_char
    } else {
        k
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_map_keys(p: *mut c_void) -> *mut c_void {
    let mobj = validate_map_obj(p as *const c_void);
    if mobj.is_null() && !flux_is_collection_ptr(p as *const c_void, 2) {
        return flux_list_create(0);
    }
    let h = p as *const FluxSimdList;
    let cap = if (*h).len > 0 { (*h).len as usize } else { 4 };
    let res = flux_list_create(cap);
    if res.is_null() || (*h).data_ptr == 0 {
        return res;
    }
    let entries = (*h).data_ptr as usize as *const FluxMapEntry;
    for i in 0..(*h).len {
        let k = (*entries.add(i as usize)).key_ptr as usize as *const c_char;
        let kptr = if k.is_null() {
            b"\0".as_ptr() as usize as i64
        } else {
            k as usize as i64
        };
        flux_list_push_tagged(res, 4, kptr);
    }
    res
}
