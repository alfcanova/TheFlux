#![allow(clippy::too_many_arguments)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::io::{self, BufRead, Write};
use std::ptr;
use std::time::Instant;

use crate::bytecode::{
    FvmExecResult, FvmModuleV2, FvmOpV2, FvmOutcome, FvmPayload, FvmRange, FvmVal, FvmValTag,
    FVM_REG_NONE,
};
use crate::intrinsics::{fvm_intrinsic_call, fvm_intrinsic_call_by_name};

pub use fluxrt::ffi_alloc::{FluxSimdList, FluxSimdRow};

extern "C" {
    pub fn flux_complex_create(re: f64, im: f64) -> *mut c_void;
    pub fn flux_complex_from_str(s: *const c_char) -> *mut c_void;
    pub fn flux_complex_to_str(c: *mut c_void) -> *mut c_char;
    pub fn flux_complex_add(a: *mut c_void, b: *mut c_void) -> *mut c_void;
    pub fn flux_complex_sub(a: *mut c_void, b: *mut c_void) -> *mut c_void;
    pub fn flux_complex_mul(a: *mut c_void, b: *mut c_void) -> *mut c_void;
    pub fn flux_complex_mul_real(a: *mut c_void, re: f64) -> *mut c_void;
    pub fn flux_complex_real_mul(re: f64, b: *mut c_void) -> *mut c_void;
    pub fn flux_complex_add_real(re: f64, b: *mut c_void) -> *mut c_void;
    pub fn flux_complex_real_add(a: *mut c_void, re: f64) -> *mut c_void;
    pub fn flux_complex_neg(a: *mut c_void) -> *mut c_void;

    pub fn flux_set_last_tag(tag: i64, val: i64);
    pub fn flux_get_last_tag(val: i64) -> i64;
    pub fn flux_infer_tag(tag: i64, val: i64) -> i64;
    pub fn flux_float_to_str(d: f64) -> *mut c_char;
    pub fn flux_cast_special_float(val: f64, type_id: i64) -> f64;

    pub fn flux_str_concat(a: *const c_char, b: *const c_char) -> *mut c_char;
    pub fn flux_str_slice(s: *const c_char, start: i64, end: i64) -> *mut c_char;
    pub fn flux_str_utf8_len(s: *const c_char) -> i64;

    pub fn flux_list_build(count: i64, cap: i64) -> *mut c_void;
    pub fn flux_list_len_fast(list: *mut c_void) -> i64;
    pub fn flux_list_slice(list: *mut c_void, start: i64, end: i64) -> *mut c_void;
    pub fn flux_list_push_tagged(list: *mut c_void, tag: i64, val: i64);
    pub fn flux_list_set_tagged(list: *mut c_void, idx: i64, tag: i64, val: i64);
    pub fn flux_list_extend(dst: *mut c_void, src: *mut c_void) -> *mut c_void;
    pub fn flux_list_to_set(l: *mut c_void) -> *mut c_void;
    pub fn flux_list_to_map(l: *mut c_void) -> *mut c_void;
    pub fn flux_list_to_str(l: *mut c_void) -> *mut c_char;

    pub fn flux_set_to_list(s: *mut c_void) -> *mut c_void;
    pub fn flux_set_add_tagged(set: *mut c_void, tag: i64, val: i64);
    pub fn flux_set_to_str(s: *mut c_void) -> *mut c_char;

    pub fn flux_map_build(cap: i64) -> *mut c_void;
    pub fn flux_map_set(map: *mut c_void, key: *const c_char, tag: i64, val: i64);
    pub fn flux_map_get(map: *mut c_void, key: *const c_char) -> i64;
    pub fn flux_map_contains_key(map: *mut c_void, key: *const c_char) -> bool;
    pub fn flux_map_key_at(map: *mut c_void, idx: i64) -> *const c_char;
    pub fn flux_map_to_str(map: *mut c_void) -> *mut c_char;

    pub fn flux_collection_len(p: *mut c_void) -> i64;
    pub fn flux_std_datetime_normalize(s: *const c_char) -> *mut c_char;
    pub fn flux_std_datetime_to_iso(nanos: i64) -> *mut c_char;

    #[link_name = "strtod"]
    fn libc_strtod(nptr: *const c_char, endptr: *mut *mut c_char) -> f64;
    #[link_name = "strtoll"]
    fn libc_strtoll(nptr: *const c_char, endptr: *mut *mut c_char, base: i32) -> i64;
}

#[allow(dead_code)]
pub struct FvmExecCtx<'a> {
    pub mod_ref: &'a FvmModuleV2,
    pub capture_io: bool,
    pub out_buf: Vec<u8>,
    pub err_buf: Vec<u8>,
    pub stdin_bytes: &'a [u8],
    pub stdin_pos: usize,
    pub argc: i32,
    pub argv: &'a [String],
    pub exit_code: i32,
    pub exited: bool,
}

impl<'a> FvmExecCtx<'a> {
    pub fn print(&mut self, bytes: &[u8], newline: bool) {
        if self.capture_io {
            self.out_buf.extend_from_slice(bytes);
            if newline {
                self.out_buf.push(b'\n');
            }
        } else {
            let mut out = io::stdout().lock();
            let _ = out.write_all(bytes);
            if newline {
                let _ = out.write_all(b"\n");
            }
            let _ = out.flush();
        }
    }

    pub fn print_err(&mut self, bytes: &[u8], newline: bool) {
        if self.capture_io {
            self.err_buf.extend_from_slice(bytes);
            if newline {
                self.err_buf.push(b'\n');
            }
        } else {
            let mut err = io::stderr().lock();
            let _ = err.write_all(bytes);
            if newline {
                let _ = err.write_all(b"\n");
            }
            let _ = err.flush();
        }
    }

    pub fn readline(&mut self) -> String {
        if !self.stdin_bytes.is_empty() || self.stdin_pos > 0 {
            if self.stdin_pos >= self.stdin_bytes.len() {
                return String::new();
            }
            let start = self.stdin_pos;
            let mut p = start;
            while p < self.stdin_bytes.len() && self.stdin_bytes[p] != b'\n' {
                p += 1;
            }
            let mut end = p;
            if end > start && self.stdin_bytes[end - 1] == b'\r' {
                end -= 1;
            }
            self.stdin_pos = if p < self.stdin_bytes.len() { p + 1 } else { p };
            return String::from_utf8_lossy(&self.stdin_bytes[start..end]).into_owned();
        }
        let mut line = String::new();
        let stdin = io::stdin();
        let mut lock = stdin.lock();
        if lock.read_line(&mut line).unwrap_or(0) == 0 {
            return String::new();
        }
        while line.ends_with('\n') || line.ends_with('\r') {
            line.pop();
        }
        line
    }
}

#[inline(always)]
pub fn fvm_val_unwrap(v: FvmVal) -> FvmVal {
    if v.tag == FvmValTag::Outcome && !v.ptr_raw().is_null() {
        unsafe { (*(v.ptr_raw() as *const FvmOutcome)).val }
    } else {
        v
    }
}

fn make_outcome(inner: FvmVal, is_fail: u8, msg: &str) -> FvmVal {
    unsafe {
        let o = fluxrt::ffi_alloc::malloc(std::mem::size_of::<FvmOutcome>()) as *mut FvmOutcome;
        if o.is_null() {
            return inner;
        }
        let cs = CString::new(msg).unwrap_or_else(|_| CString::new("ok").unwrap());
        let bytes = cs.as_bytes_with_nul();
        let mptr = fluxrt::ffi_alloc::malloc(bytes.len()) as *mut u8;
        if !mptr.is_null() {
            ptr::copy_nonoverlapping(bytes.as_ptr(), mptr, bytes.len());
        }
        (*o).val = fvm_val_unwrap(inner);
        (*o).is_fail = is_fail;
        (*o).msg = mptr as *mut c_char;
        FvmVal::from_ptr(FvmValTag::Outcome, o as *mut c_void)
    }
}

#[inline]
pub fn fvm_val_to_i64(v: FvmVal) -> i64 {
    let v = fvm_val_unwrap(v);
    match v.tag {
        FvmValTag::Int | FvmValTag::Bool => v.i64_raw(),
        FvmValTag::Float => v.f64_raw() as i64,
        FvmValTag::String => {
            let p = v.ptr_raw() as *const c_char;
            if p.is_null() {
                0
            } else {
                unsafe { libc_strtoll(p, ptr::null_mut(), 10) }
            }
        }
        FvmValTag::Nil => 0,
        _ => v.ptr_raw() as usize as i64,
    }
}

#[inline]
pub fn fvm_val_to_f64(v: FvmVal) -> f64 {
    let v = fvm_val_unwrap(v);
    match v.tag {
        FvmValTag::Float => v.f64_raw(),
        FvmValTag::Int | FvmValTag::Bool => v.i64_raw() as f64,
        FvmValTag::String => {
            let p = v.ptr_raw() as *const c_char;
            if p.is_null() {
                0.0
            } else {
                unsafe { libc_strtod(p, ptr::null_mut()) }
            }
        }
        _ => 0.0,
    }
}

#[inline]
pub fn fvm_val_to_bool(v: FvmVal) -> bool {
    if v.tag == FvmValTag::Outcome && !v.ptr_raw().is_null() {
        let inner = unsafe { (*(v.ptr_raw() as *const FvmOutcome)).val };
        return fvm_val_to_bool(inner);
    }
    match v.tag {
        FvmValTag::Bool | FvmValTag::Int => v.i64_raw() != 0,
        FvmValTag::Float => v.f64_raw() != 0.0,
        FvmValTag::String => {
            let p = v.ptr_raw() as *const c_char;
            if p.is_null() {
                false
            } else {
                let s = unsafe { CStr::from_ptr(p).to_bytes() };
                !s.is_empty() && s != b"false"
            }
        }
        FvmValTag::Nil => false,
        _ => !v.ptr_raw().is_null(),
    }
}

#[inline]
pub fn fvm_val_to_ptr(v: FvmVal) -> *mut c_void {
    let v = fvm_val_unwrap(v);
    match v.tag {
        FvmValTag::String
        | FvmValTag::List
        | FvmValTag::Map
        | FvmValTag::Set
        | FvmValTag::Struct
        | FvmValTag::Complex
        | FvmValTag::Range => v.ptr_raw(),
        FvmValTag::Int | FvmValTag::Bool => v.i64_raw() as usize as *mut c_void,
        FvmValTag::Float => v.f64_raw().to_bits() as usize as *mut c_void,
        _ => ptr::null_mut(),
    }
}

pub fn fvm_val_to_rt_raw(v: FvmVal) -> (i64, i64) {
    let v = fvm_val_unwrap(v);
    match v.tag {
        FvmValTag::Nil => (0, 0),
        FvmValTag::Bool => (1, if v.i64_raw() != 0 { 1 } else { 0 }),
        FvmValTag::Int => (2, v.i64_raw()),
        FvmValTag::Float => (3, v.f64_raw().to_bits() as i64),
        FvmValTag::String => {
            let p = v.ptr_raw();
            let raw = if p.is_null() {
                c"".as_ptr() as usize as i64
            } else {
                p as usize as i64
            };
            (4, raw)
        }
        FvmValTag::List => (5, v.ptr_raw() as usize as i64),
        FvmValTag::Map | FvmValTag::Struct => (6, v.ptr_raw() as usize as i64),
        FvmValTag::Set => (7, v.ptr_raw() as usize as i64),
        FvmValTag::Complex => {
            let cs = unsafe { flux_complex_to_str(v.ptr_raw()) };
            let raw = if cs.is_null() {
                c"0 + 0i".as_ptr() as usize as i64
            } else {
                cs as usize as i64
            };
            (4, raw)
        }
        _ => (0, v.ptr_raw() as usize as i64),
    }
}

pub fn fvm_val_from_rt_raw(mut tag: i64, raw: i64) -> FvmVal {
    if tag == 0 && raw != 0 {
        tag = unsafe { flux_infer_tag(0, raw) };
    }
    match tag {
        0 => {
            if raw == 0 {
                FvmVal::nil()
            } else {
                FvmVal::from_int(raw)
            }
        }
        1 => FvmVal::from_bool(raw != 0),
        2 => FvmVal::from_int(raw),
        3 => FvmVal::from_float(f64::from_bits(raw as u64)),
        4 => {
            let s = raw as usize as *mut c_char;
            if s.is_null() {
                FvmVal::from_str_dup("")
            } else {
                let len = unsafe { CStr::from_ptr(s).to_bytes().len() } as u32;
                FvmVal {
                    tag: FvmValTag::String,
                    flags: 0,
                    aux: 0,
                    extra: len,
                    payload: FvmPayload {
                        ptr_val: s as *mut c_void,
                    },
                }
            }
        }
        5 => FvmVal::from_ptr(FvmValTag::List, raw as usize as *mut c_void),
        6 => {
            let p = raw as usize as *mut c_void;
            let is_struct = !p.is_null() && unsafe { flux_map_contains_key(p, c"_struct_name".as_ptr()) };
            FvmVal::from_ptr(
                if is_struct {
                    FvmValTag::Struct
                } else {
                    FvmValTag::Map
                },
                p,
            )
        }
        7 => FvmVal::from_ptr(FvmValTag::Set, raw as usize as *mut c_void),
        _ => FvmVal::from_int(raw),
    }
}

pub fn fvm_val_format_string(v: FvmVal) -> String {
    let v = fvm_val_unwrap(v);
    match v.tag {
        FvmValTag::Nil => "None".to_string(),
        FvmValTag::Bool => {
            if v.i64_raw() != 0 {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        FvmValTag::Int => v.i64_raw().to_string(),
        FvmValTag::Float => unsafe {
            let s = flux_float_to_str(v.f64_raw());
            if s.is_null() {
                "0.0".to_string()
            } else {
                CStr::from_ptr(s).to_string_lossy().into_owned()
            }
        },
        FvmValTag::String => {
            let p = v.ptr_raw() as *const c_char;
            if p.is_null() {
                String::new()
            } else {
                unsafe { CStr::from_ptr(p).to_string_lossy().into_owned() }
            }
        }
        FvmValTag::List => {
            if v.ptr_raw().is_null() {
                "[]".to_string()
            } else {
                let s = unsafe { flux_list_to_str(v.ptr_raw()) };
                if s.is_null() {
                    "[]".to_string()
                } else {
                    unsafe { CStr::from_ptr(s).to_string_lossy().into_owned() }
                }
            }
        }
        FvmValTag::Set => {
            if v.ptr_raw().is_null() {
                "{}".to_string()
            } else {
                let s = unsafe { flux_set_to_str(v.ptr_raw()) };
                if s.is_null() {
                    "{}".to_string()
                } else {
                    unsafe { CStr::from_ptr(s).to_string_lossy().into_owned() }
                }
            }
        }
        FvmValTag::Map | FvmValTag::Struct => {
            if v.ptr_raw().is_null() {
                "{}".to_string()
            } else {
                let s = unsafe { flux_map_to_str(v.ptr_raw()) };
                if s.is_null() {
                    "{}".to_string()
                } else {
                    unsafe { CStr::from_ptr(s).to_string_lossy().into_owned() }
                }
            }
        }
        FvmValTag::Complex => {
            if v.ptr_raw().is_null() {
                "0 + 0i".to_string()
            } else {
                let s = unsafe { flux_complex_to_str(v.ptr_raw()) };
                if s.is_null() {
                    "0 + 0i".to_string()
                } else {
                    unsafe { CStr::from_ptr(s).to_string_lossy().into_owned() }
                }
            }
        }
        FvmValTag::Range => {
            if v.ptr_raw().is_null() {
                "0..0".to_string()
            } else {
                let rg = unsafe { &*(v.ptr_raw() as *const FvmRange) };
                format!("{}..{}", rg.start, rg.end)
            }
        }
        FvmValTag::Outcome => String::new(),
    }
}

pub fn fvm_val_format_cstr(v: FvmVal) -> CString {
    let s = fvm_val_format_string(v);
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

fn fvm_vals_equal(a: FvmVal, b: FvmVal) -> bool {
    let a = fvm_val_unwrap(a);
    let b = fvm_val_unwrap(b);
    match (a.tag, b.tag) {
        (FvmValTag::Int, FvmValTag::Int) => a.i64_raw() == b.i64_raw(),
        (FvmValTag::Float, FvmValTag::Float) => a.f64_raw() == b.f64_raw(),
        (FvmValTag::Int, FvmValTag::Float) => (a.i64_raw() as f64) == b.f64_raw(),
        (FvmValTag::Float, FvmValTag::Int) => a.f64_raw() == (b.i64_raw() as f64),
        (FvmValTag::Bool, FvmValTag::Bool) => (a.i64_raw() != 0) == (b.i64_raw() != 0),
        (FvmValTag::String, FvmValTag::String) => {
            let sa = if a.ptr_raw().is_null() {
                b""
            } else {
                unsafe { CStr::from_ptr(a.ptr_raw() as *const c_char).to_bytes() }
            };
            let sb = if b.ptr_raw().is_null() {
                b""
            } else {
                unsafe { CStr::from_ptr(b.ptr_raw() as *const c_char).to_bytes() }
            };
            sa == sb
        }
        (FvmValTag::Nil, FvmValTag::Nil) => true,
        (FvmValTag::Complex, FvmValTag::Complex) if !a.ptr_raw().is_null() && !b.ptr_raw().is_null() => {
            #[repr(C)]
            struct ComplexRepr {
                re: f64,
                im: f64,
            }
            unsafe {
                let ca = &*(a.ptr_raw() as *const ComplexRepr);
                let cb = &*(b.ptr_raw() as *const ComplexRepr);
                ca.re == cb.re && ca.im == cb.im
            }
        }
        _ => fvm_val_format_string(a) == fvm_val_format_string(b),
    }
}

fn fvm_vals_cmp(a: FvmVal, b: FvmVal) -> i32 {
    let a = fvm_val_unwrap(a);
    let b = fvm_val_unwrap(b);
    if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
        return a.i64_raw().cmp(&b.i64_raw()) as i32;
    }
    if a.tag == FvmValTag::Float || b.tag == FvmValTag::Float {
        let da = fvm_val_to_f64(a);
        let db = fvm_val_to_f64(b);
        return if da < db {
            -1
        } else if da > db {
            1
        } else {
            0
        };
    }
    if a.tag == FvmValTag::String && b.tag == FvmValTag::String {
        let sa = if a.ptr_raw().is_null() {
            b""
        } else {
            unsafe { CStr::from_ptr(a.ptr_raw() as *const c_char).to_bytes() }
        };
        let sb = if b.ptr_raw().is_null() {
            b""
        } else {
            unsafe { CStr::from_ptr(b.ptr_raw() as *const c_char).to_bytes() }
        };
        return sa.cmp(sb) as i32;
    }
    fvm_val_to_i64(a).cmp(&fvm_val_to_i64(b)) as i32
}

#[cold]
fn fvm_add_slow(a: FvmVal, b: FvmVal) -> FvmVal {
    let a = fvm_val_unwrap(a);
    let b = fvm_val_unwrap(b);
    if a.tag == FvmValTag::String || b.tag == FvmValTag::String {
        let sa = fvm_val_format_cstr(a);
        let sb = fvm_val_format_cstr(b);
        let cat = unsafe { flux_str_concat(sa.as_ptr(), sb.as_ptr()) };
        return FvmVal::from_cstr_owned(cat);
    }
    if a.tag == FvmValTag::Complex || b.tag == FvmValTag::Complex {
        let r = unsafe {
            if a.tag == FvmValTag::Complex && b.tag == FvmValTag::Complex {
                flux_complex_add(a.ptr_raw(), b.ptr_raw())
            } else if a.tag == FvmValTag::Complex {
                flux_complex_real_add(a.ptr_raw(), fvm_val_to_f64(b))
            } else {
                flux_complex_add_real(fvm_val_to_f64(a), b.ptr_raw())
            }
        };
        return FvmVal::from_ptr(FvmValTag::Complex, r);
    }
    if a.tag == FvmValTag::Float || b.tag == FvmValTag::Float {
        return FvmVal::from_float(fvm_val_to_f64(a) + fvm_val_to_f64(b));
    }
    if a.tag == FvmValTag::List && b.tag == FvmValTag::List {
        unsafe {
            let nl = flux_list_build(0, 0);
            if !a.ptr_raw().is_null() {
                flux_list_extend(nl, a.ptr_raw());
            }
            if !b.ptr_raw().is_null() {
                flux_list_extend(nl, b.ptr_raw());
            }
            return FvmVal::from_ptr(FvmValTag::List, nl);
        }
    }
    FvmVal::from_int(fvm_val_to_i64(a).wrapping_add(fvm_val_to_i64(b)))
}

#[cold]
fn fvm_sub_slow(a: FvmVal, b: FvmVal) -> FvmVal {
    let a = fvm_val_unwrap(a);
    let b = fvm_val_unwrap(b);
    if a.tag == FvmValTag::Complex || b.tag == FvmValTag::Complex {
        unsafe {
            let ca = if a.tag == FvmValTag::Complex {
                a.ptr_raw()
            } else {
                flux_complex_create(fvm_val_to_f64(a), 0.0)
            };
            let cb = if b.tag == FvmValTag::Complex {
                b.ptr_raw()
            } else {
                flux_complex_create(fvm_val_to_f64(b), 0.0)
            };
            return FvmVal::from_ptr(FvmValTag::Complex, flux_complex_sub(ca, cb));
        }
    }
    if a.tag == FvmValTag::Float || b.tag == FvmValTag::Float {
        return FvmVal::from_float(fvm_val_to_f64(a) - fvm_val_to_f64(b));
    }
    FvmVal::from_int(fvm_val_to_i64(a).wrapping_sub(fvm_val_to_i64(b)))
}

#[cold]
fn fvm_mul_slow(a: FvmVal, b: FvmVal) -> FvmVal {
    let a = fvm_val_unwrap(a);
    let b = fvm_val_unwrap(b);
    if a.tag == FvmValTag::Complex || b.tag == FvmValTag::Complex {
        let r = unsafe {
            if a.tag == FvmValTag::Complex && b.tag == FvmValTag::Complex {
                flux_complex_mul(a.ptr_raw(), b.ptr_raw())
            } else if a.tag == FvmValTag::Complex {
                flux_complex_mul_real(a.ptr_raw(), fvm_val_to_f64(b))
            } else {
                flux_complex_real_mul(fvm_val_to_f64(a), b.ptr_raw())
            }
        };
        return FvmVal::from_ptr(FvmValTag::Complex, r);
    }
    if a.tag == FvmValTag::Float || b.tag == FvmValTag::Float {
        return FvmVal::from_float(fvm_val_to_f64(a) * fvm_val_to_f64(b));
    }
    FvmVal::from_int(fvm_val_to_i64(a).wrapping_mul(fvm_val_to_i64(b)))
}

pub fn fvm_make_set() -> *mut c_void {
    unsafe {
        let p = flux_list_build(0, 0);
        if !p.is_null() {
            (*(p as *mut FluxSimdList)).kind = 1;
        }
        p
    }
}

fn fvm_do_in(item: FvmVal, coll: FvmVal) -> FvmVal {
    let item = fvm_val_unwrap(item);
    let coll = fvm_val_unwrap(coll);
    if coll.tag == FvmValTag::Range && !coll.ptr_raw().is_null() {
        return FvmVal::from_bool(false);
    }
    if coll.tag == FvmValTag::String {
        let hay = if coll.ptr_raw().is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(coll.ptr_raw() as *const c_char).to_string_lossy().into_owned() }
        };
        let ndl = fvm_val_format_string(item);
        return FvmVal::from_bool(hay.contains(&ndl));
    }
    if (coll.tag == FvmValTag::Map || coll.tag == FvmValTag::Struct) && !coll.ptr_raw().is_null() {
        let ks = fvm_val_format_cstr(item);
        return FvmVal::from_bool(unsafe { flux_map_contains_key(coll.ptr_raw(), ks.as_ptr()) });
    }
    if (coll.tag == FvmValTag::List || coll.tag == FvmValTag::Set) && !coll.ptr_raw().is_null() {
        unsafe {
            let l = &*(coll.ptr_raw() as *const FluxSimdList);
            let rows = l.data_ptr as usize as *const FluxSimdRow;
            if !rows.is_null() {
                for i in 0..l.len {
                    let row = &*rows.offset(i as isize);
                    let el = fvm_val_from_rt_raw(row.tag, row.val);
                    if fvm_vals_equal(item, el) {
                        return FvmVal::from_bool(true);
                    }
                }
            }
        }
        return FvmVal::from_bool(false);
    }
    FvmVal::from_bool(false)
}

fn fvm_do_get_slice(obj: FvmVal, s_val: FvmVal, e_val: FvmVal) -> FvmVal {
    let obj = fvm_val_unwrap(obj);
    let start = if s_val.tag == FvmValTag::Nil {
        1
    } else {
        fvm_val_to_i64(s_val)
    };
    if obj.tag == FvmValTag::String {
        let s = if obj.ptr_raw().is_null() {
            c"".as_ptr()
        } else {
            obj.ptr_raw() as *const c_char
        };
        let slen = unsafe { flux_str_utf8_len(s) };
        let mut end = if e_val.tag == FvmValTag::Nil {
            slen
        } else {
            fvm_val_to_i64(e_val)
        };
        if end > slen {
            end = slen;
        }
        if start < 1 || end < start || start > slen {
            return FvmVal::from_str_dup("");
        }
        let sub = unsafe { flux_str_slice(s, start, end) };
        return FvmVal::from_cstr_owned(sub);
    }
    if obj.tag == FvmValTag::List || obj.tag == FvmValTag::Set {
        if obj.ptr_raw().is_null() {
            return FvmVal::from_ptr(FvmValTag::List, unsafe { flux_list_build(0, 0) });
        }
        let olen = unsafe { flux_list_len_fast(obj.ptr_raw()) };
        let end = if e_val.tag == FvmValTag::Nil {
            olen
        } else {
            fvm_val_to_i64(e_val)
        };
        let sub = unsafe { flux_list_slice(obj.ptr_raw(), start, end) };
        let p = if sub.is_null() {
            unsafe { flux_list_build(0, 0) }
        } else {
            sub
        };
        return FvmVal::from_ptr(FvmValTag::List, p);
    }
    FvmVal::nil()
}

fn fvm_do_get_index(obj: FvmVal, idx: FvmVal, is_coll_get: bool) -> FvmVal {
    let obj = fvm_val_unwrap(obj);
    let idx = fvm_val_unwrap(idx);
    if idx.tag == FvmValTag::Range && !idx.ptr_raw().is_null() {
        let rg = unsafe { &*(idx.ptr_raw() as *const FvmRange) };
        let sv = if rg.has_start != 0 {
            FvmVal::from_int(rg.start)
        } else {
            FvmVal::nil()
        };
        let ev = if rg.has_end != 0 {
            FvmVal::from_int(rg.end)
        } else {
            FvmVal::nil()
        };
        return fvm_do_get_slice(obj, sv, ev);
    }
    if obj.tag == FvmValTag::String {
        let s = if obj.ptr_raw().is_null() {
            c"".as_ptr()
        } else {
            obj.ptr_raw() as *const c_char
        };
        let i = fvm_val_to_i64(idx);
        let ch = unsafe { flux_str_slice(s, i, i) };
        return FvmVal::from_cstr_owned(ch);
    }
    if obj.tag == FvmValTag::List || obj.tag == FvmValTag::Set {
        if obj.ptr_raw().is_null() {
            return FvmVal::nil();
        }
        let i = fvm_val_to_i64(idx);
        unsafe {
            let l = &*(obj.ptr_raw() as *const FluxSimdList);
            let rows = l.data_ptr as usize as *const FluxSimdRow;
            if !rows.is_null() && i >= 1 && i <= l.len {
                let row = &*rows.offset((i - 1) as isize);
                return fvm_val_from_rt_raw(row.tag, row.val);
            }
        }
        return FvmVal::nil();
    }
    if obj.tag == FvmValTag::Map || obj.tag == FvmValTag::Struct {
        if obj.ptr_raw().is_null() {
            return FvmVal::nil();
        }
        if is_coll_get && idx.tag == FvmValTag::Int {
            let k = unsafe { flux_map_key_at(obj.ptr_raw(), idx.i64_raw()) };
            if k.is_null() {
                return FvmVal::from_str_dup("");
            }
            let ks = unsafe { CStr::from_ptr(k).to_string_lossy() };
            return FvmVal::from_str_dup(&ks);
        }
        let ks = fvm_val_format_cstr(idx);
        let raw = unsafe { flux_map_get(obj.ptr_raw(), ks.as_ptr()) };
        let lt = unsafe { flux_get_last_tag(raw) };
        return fvm_val_from_rt_raw(lt, raw);
    }
    if obj.tag == FvmValTag::Range && !obj.ptr_raw().is_null() {
        let rg = unsafe { &*(obj.ptr_raw() as *const FvmRange) };
        let i = fvm_val_to_i64(idx);
        let step = if rg.start <= rg.end { 1 } else { -1 };
        return FvmVal::from_int(rg.start + (i - 1) * step);
    }
    FvmVal::nil()
}

fn fvm_do_get_field(mut obj: FvmVal, fname: &str) -> FvmVal {
    if fname.is_empty() {
        return FvmVal::nil();
    }
    if obj.tag == FvmValTag::Outcome && !obj.ptr_raw().is_null() {
        let o = unsafe { &*(obj.ptr_raw() as *const FvmOutcome) };
        if fname == "sta" {
            return FvmVal::from_str_dup(if o.is_fail != 0 { "fail" } else { "nice" });
        }
        if fname == "msg" {
            let m = if o.msg.is_null() {
                "ok".to_string()
            } else {
                unsafe { CStr::from_ptr(o.msg).to_string_lossy().into_owned() }
            };
            return FvmVal::from_str_dup(&m);
        }
        if fname == "val" {
            return o.val;
        }
        obj = o.val;
    } else if obj.tag != FvmValTag::Map && obj.tag != FvmValTag::Struct {
        if fname == "sta" {
            return FvmVal::from_str_dup("nice");
        }
        if fname == "msg" {
            return FvmVal::from_str_dup("ok");
        }
        if fname == "val" {
            return obj;
        }
    }

    if (obj.tag == FvmValTag::Struct || obj.tag == FvmValTag::Map) && !obj.ptr_raw().is_null() {
        if let Ok(cf) = CString::new(fname) {
            if unsafe { flux_map_contains_key(obj.ptr_raw(), cf.as_ptr()) } {
                let raw = unsafe { flux_map_get(obj.ptr_raw(), cf.as_ptr()) };
                let lt = unsafe { flux_get_last_tag(raw) };
                return fvm_val_from_rt_raw(lt, raw);
            }
        }
        if fname == "sta" {
            return FvmVal::from_str_dup("nice");
        }
        if fname == "msg" {
            return FvmVal::from_str_dup("ok");
        }
        if fname == "val" {
            return obj;
        }
        return FvmVal::nil();
    }

    if fname == "_struct_name" && obj.tag == FvmValTag::String {
        return obj;
    }
    if obj.tag == FvmValTag::Complex && !obj.ptr_raw().is_null() {
        #[repr(C)]
        struct ComplexRepr {
            re: f64,
            im: f64,
        }
        let c = unsafe { &*(obj.ptr_raw() as *const ComplexRepr) };
        if fname == "re" || fname == "real" {
            return FvmVal::from_float(c.re);
        }
        if fname == "im" || fname == "imag" {
            return FvmVal::from_float(c.im);
        }
    }
    FvmVal::nil()
}

fn fvm_round_f16(d: f64) -> f64 {
    let f = d as f32;
    let bits = f.to_bits();
    let sign = (bits >> 16) & 0x8000;
    let mut exp = ((bits >> 23) & 0xFF) as i32 - 127 + 15;
    let mant = bits & 0x007F_FFFF;
    let h: u16;
    if ((bits >> 23) & 0xFF) == 0xFF {
        h = (sign | 0x7C00 | if mant != 0 { 0x0200 } else { 0 }) as u16;
    } else if exp <= 0 {
        if exp < -10 {
            h = sign as u16;
        } else {
            let mant_n = mant | 0x0080_0000;
            let shift = 14 - exp;
            let half = 1u32 << (shift - 1);
            let round_bit = mant_n & ((1u32 << shift) - 1);
            let mut hmant = mant_n >> shift;
            if round_bit > half || (round_bit == half && (hmant & 1) != 0) {
                hmant += 1;
            }
            h = (sign | hmant) as u16;
        }
    } else if exp >= 31 {
        h = (sign | 0x7C00) as u16;
    } else {
        let rem = mant & 0x1FFF;
        let mut hmant = mant >> 13;
        if rem > 0x1000 || (rem == 0x1000 && (hmant & 1) != 0) {
            hmant += 1;
            if hmant == 0x0400 {
                hmant = 0;
                exp += 1;
            }
        }
        h = if exp >= 31 {
            (sign | 0x7C00) as u16
        } else {
            (sign | ((exp as u32) << 10) | hmant) as u16
        };
    }

    let hs = ((h & 0x8000) as u32) << 16;
    let he = ((h >> 10) & 0x1F) as u32;
    let mut hm = (h & 0x03FF) as u32;
    let out_bits = if he == 0 {
        if hm == 0 {
            hs
        } else {
            let mut e = -14i32;
            while (hm & 0x0400) == 0 {
                hm <<= 1;
                e -= 1;
            }
            hm &= 0x03FF;
            hs | (((e + 127) as u32) << 23) | (hm << 13)
        }
    } else if he == 31 {
        hs | 0x7F80_0000 | (hm << 13)
    } else {
        hs | ((he - 15 + 127) << 23) | (hm << 13)
    };
    f32::from_bits(out_bits) as f64
}

fn fvm_do_cast(src: FvmVal, ty: &str) -> FvmVal {
    let src = fvm_val_unwrap(src);
    if ty.is_empty() {
        return src;
    }
    match ty {
        "int" | "int64" | "uint64" | "nat" | "rawptr" | "int128" | "uint128" => {
            FvmVal::from_int(fvm_val_to_i64(src))
        }
        "int32" => FvmVal::from_int(fvm_val_to_i64(src) as i32 as i64),
        "int16" => FvmVal::from_int(fvm_val_to_i64(src) as i16 as i64),
        "int8" => FvmVal::from_int(fvm_val_to_i64(src) as i8 as i64),
        "uint32" => FvmVal::from_int(fvm_val_to_i64(src) as u32 as i64),
        "uint16" => FvmVal::from_int(fvm_val_to_i64(src) as u16 as i64),
        "uint8" | "byte" => FvmVal::from_int(fvm_val_to_i64(src) as u8 as i64),
        "float" | "float64" => FvmVal::from_float(fvm_val_to_f64(src)),
        "float32" => FvmVal::from_float((fvm_val_to_f64(src) as f32) as f64),
        "float16" => FvmVal::from_float(fvm_round_f16(fvm_val_to_f64(src))),
        "fp8_e4m3" => FvmVal::from_float(unsafe { flux_cast_special_float(fvm_val_to_f64(src), 1) }),
        "fp8_e5m2" => FvmVal::from_float(unsafe { flux_cast_special_float(fvm_val_to_f64(src), 2) }),
        "bf16_e8m7" => FvmVal::from_float(unsafe { flux_cast_special_float(fvm_val_to_f64(src), 3) }),
        "tf32_e8m10" => FvmVal::from_float(unsafe { flux_cast_special_float(fvm_val_to_f64(src), 4) }),
        "bool" => FvmVal::from_bool(fvm_val_to_bool(src)),
        "string" | "char" => FvmVal::from_str_dup(&fvm_val_format_string(src)),
        t if t == "set" || t.starts_with("set of") => {
            if src.tag == FvmValTag::Set {
                return src;
            }
            if src.tag == FvmValTag::List && !src.ptr_raw().is_null() {
                return FvmVal::from_ptr(FvmValTag::Set, unsafe { flux_list_to_set(src.ptr_raw()) });
            }
            let s = fvm_make_set();
            let (tag, raw) = fvm_val_to_rt_raw(src);
            unsafe { flux_set_add_tagged(s, tag, raw) };
            FvmVal::from_ptr(FvmValTag::Set, s)
        }
        t if t == "list" || t.starts_with("list of") => {
            if src.tag == FvmValTag::List {
                return src;
            }
            if src.tag == FvmValTag::Set && !src.ptr_raw().is_null() {
                return FvmVal::from_ptr(FvmValTag::List, unsafe { flux_set_to_list(src.ptr_raw()) });
            }
            let l = unsafe { flux_list_build(0, 0) };
            let (tag, raw) = fvm_val_to_rt_raw(src);
            unsafe { flux_list_push_tagged(l, tag, raw) };
            FvmVal::from_ptr(FvmValTag::List, l)
        }
        t if t == "map" || t.starts_with("map of") => {
            if src.tag == FvmValTag::Map || src.tag == FvmValTag::Struct {
                return src;
            }
            if src.tag == FvmValTag::List && !src.ptr_raw().is_null() {
                return FvmVal::from_ptr(FvmValTag::Map, unsafe { flux_list_to_map(src.ptr_raw()) });
            }
            FvmVal::from_ptr(FvmValTag::Map, unsafe { flux_map_build(8) })
        }
        "complex32" => unsafe {
            #[repr(C)]
            struct ComplexRepr {
                re: f64,
                im: f64,
            }
            let c = if src.tag == FvmValTag::Complex && !src.ptr_raw().is_null() {
                let sc = &*(src.ptr_raw() as *const ComplexRepr);
                flux_complex_create(fvm_round_f16(sc.re), fvm_round_f16(sc.im))
            } else if src.tag == FvmValTag::String && !src.ptr_raw().is_null() {
                let sc = flux_complex_from_str(src.ptr_raw() as *const c_char);
                if !sc.is_null() {
                    let sr = &*(sc as *const ComplexRepr);
                    flux_complex_create(fvm_round_f16(sr.re), fvm_round_f16(sr.im))
                } else {
                    flux_complex_create(0.0, 0.0)
                }
            } else {
                flux_complex_create(fvm_round_f16(fvm_val_to_f64(src)), 0.0)
            };
            FvmVal::from_ptr(FvmValTag::Complex, c)
        },
        "complex" | "complex64" | "complex128" => unsafe {
            if src.tag == FvmValTag::Complex {
                return src;
            }
            let c = if src.tag == FvmValTag::String && !src.ptr_raw().is_null() {
                flux_complex_from_str(src.ptr_raw() as *const c_char)
            } else {
                flux_complex_create(fvm_val_to_f64(src), 0.0)
            };
            FvmVal::from_ptr(FvmValTag::Complex, c)
        },
        "datetime" | "DateTime" => unsafe {
            if src.tag == FvmValTag::String && !src.ptr_raw().is_null() {
                let s = src.ptr_raw() as *const c_char;
                let norm = flux_std_datetime_normalize(s);
                if !norm.is_null() && norm as *const c_char != s {
                    return FvmVal::from_cstr_owned(norm);
                }
                return FvmVal::from_str_dup(&CStr::from_ptr(s).to_string_lossy());
            }
            if src.tag == FvmValTag::Int {
                let iso = flux_std_datetime_to_iso(src.i64_raw());
                if iso.is_null() {
                    return FvmVal::from_str_dup("1970-01-01T00:00:00.000000000Z");
                }
                return FvmVal::from_cstr_owned(iso);
            }
            FvmVal::from_str_dup(&fvm_val_format_string(src))
        },
        _ => src,
    }
}

#[derive(Clone, Copy)]
struct FvmFrame {
    func_id: u32,
    return_pc: u32,
    reg_base: u32,
    dst_reg: u16,
    num_regs: u16,
}

const FVM_INIT_REG_STACK: usize = 65536;
const FVM_MAX_FRAMES: usize = 4096;
const FVM_MAX_ARGS: usize = 4096;

pub fn execute_module(
    mod_ref: &FvmModuleV2,
    stdin_text: Option<&str>,
    argv: &[String],
    capture_io: bool,
) -> FvmExecResult {
    if mod_ref.funcs.is_empty() || mod_ref.insns.is_empty() {
        return FvmExecResult {
            exit_code: 1,
            instructions: 0,
            elapsed_us: 0,
            stdout_buf: Vec::new(),
            stderr_buf: Vec::new(),
        };
    }

    let t0 = Instant::now();
    let mut ctx = FvmExecCtx {
        mod_ref,
        capture_io,
        out_buf: Vec::new(),
        err_buf: Vec::new(),
        stdin_bytes: stdin_text.map(|s| s.as_bytes()).unwrap_or(&[]),
        stdin_pos: 0,
        argc: argv.len() as i32,
        argv,
        exit_code: 0,
        exited: false,
    };

    let main_regs = mod_ref.funcs[0].num_regs as usize + 16;
    let reg_cap = FVM_INIT_REG_STACK.max(main_regs * 2);
    let mut reg_stack: Vec<FvmVal> = vec![FvmVal::nil(); reg_cap];
    let mut frames: Vec<FvmFrame> = Vec::with_capacity(64);
    let mut arg_buf: Vec<FvmVal> = Vec::with_capacity(64);
    let mut globals: Vec<FvmVal> = vec![FvmVal::nil(); mod_ref.num_globals as usize];

    let consts = &mod_ref.consts;
    let funcs = &mod_ref.funcs;
    let all_code = &mod_ref.insns;
    let string_strs = &mod_ref.string_strs;
    let strings_c = &mod_ref.strings;

    let mut cur_func: u32 = 0;
    let mut reg_base: usize = 0;
    let mut cur_nregs: usize = funcs[0].num_regs as usize;
    let mut code_offset: usize = funcs[0].code_offset as usize;
    let mut code_len: usize = funcs[0].code_len as usize;
    let mut pc: usize = 0;
    let mut insn_cnt: u64 = 0;

    while !ctx.exited && pc < code_len {
        let ins = all_code[code_offset + pc];
        pc += 1;
        insn_cnt += 1;

        let Some(op) = FvmOpV2::from_u8(ins.op) else {
            break;
        };

        let dst = ins.dst as usize;
        let s1 = ins.s1() as usize;
        let s2 = ins.s2() as usize;

        match op {
            FvmOpV2::Nop => {}
            FvmOpV2::Halt => break,
            FvmOpV2::LoadConst => {
                reg_stack[reg_base + dst] = consts[ins.imm32 as usize];
            }
            FvmOpV2::Mov => {
                reg_stack[reg_base + dst] = reg_stack[reg_base + s1];
            }
            FvmOpV2::Alloc => {
                reg_stack[reg_base + dst] = match ins.aux {
                    1 => FvmVal::from_bool(false),
                    2 => FvmVal::from_int(0),
                    3 => FvmVal::from_float(0.0),
                    4 => FvmVal::from_str_dup(""),
                    _ => FvmVal::nil(),
                };
            }
            FvmOpV2::Add => {
                let a = reg_stack[reg_base + s1];
                let b = reg_stack[reg_base + s2];
                reg_stack[reg_base + dst] = if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
                    FvmVal::from_int(a.i64_raw().wrapping_add(b.i64_raw()))
                } else if a.tag == FvmValTag::Float && b.tag == FvmValTag::Float {
                    FvmVal::from_float(a.f64_raw() + b.f64_raw())
                } else {
                    fvm_add_slow(a, b)
                };
            }
            FvmOpV2::Sub => {
                let a = reg_stack[reg_base + s1];
                let b = reg_stack[reg_base + s2];
                reg_stack[reg_base + dst] = if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
                    FvmVal::from_int(a.i64_raw().wrapping_sub(b.i64_raw()))
                } else if a.tag == FvmValTag::Float && b.tag == FvmValTag::Float {
                    FvmVal::from_float(a.f64_raw() - b.f64_raw())
                } else {
                    fvm_sub_slow(a, b)
                };
            }
            FvmOpV2::Mul => {
                let a = reg_stack[reg_base + s1];
                let b = reg_stack[reg_base + s2];
                reg_stack[reg_base + dst] = if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
                    FvmVal::from_int(a.i64_raw().wrapping_mul(b.i64_raw()))
                } else if a.tag == FvmValTag::Float && b.tag == FvmValTag::Float {
                    FvmVal::from_float(a.f64_raw() * b.f64_raw())
                } else {
                    fvm_mul_slow(a, b)
                };
            }
            FvmOpV2::DivF => {
                let a = fvm_val_to_f64(reg_stack[reg_base + s1]);
                let b = fvm_val_to_f64(reg_stack[reg_base + s2]);
                reg_stack[reg_base + dst] = FvmVal::from_float(if b != 0.0 { a / b } else { 0.0 });
            }
            FvmOpV2::DivI => {
                let a = fvm_val_to_i64(reg_stack[reg_base + s1]);
                let b = fvm_val_to_i64(reg_stack[reg_base + s2]);
                reg_stack[reg_base + dst] = if b != 0 {
                    // Euclidean integer division matching LlvmBackend & InterpBackend
                    FvmVal::from_int(a.wrapping_div_euclid(b))
                } else {
                    make_outcome(FvmVal::from_int(0), 1, "divisao por zero")
                };
            }
            FvmOpV2::Rem => {
                let a = fvm_val_unwrap(reg_stack[reg_base + s1]);
                let b = fvm_val_unwrap(reg_stack[reg_base + s2]);
                reg_stack[reg_base + dst] = if a.tag == FvmValTag::Float || b.tag == FvmValTag::Float {
                    let da = fvm_val_to_f64(a);
                    let db = fvm_val_to_f64(b);
                    FvmVal::from_float(if db != 0.0 { da % db } else { 0.0 })
                } else {
                    let ia = fvm_val_to_i64(a);
                    let ib = fvm_val_to_i64(b);
                    FvmVal::from_int(if ib == 0 { 0 } else { ia.wrapping_rem_euclid(ib) })
                };
            }
            FvmOpV2::Pow => {
                let a = fvm_val_unwrap(reg_stack[reg_base + s1]);
                let b = fvm_val_unwrap(reg_stack[reg_base + s2]);
                reg_stack[reg_base + dst] = if a.tag == FvmValTag::Float || b.tag == FvmValTag::Float {
                    FvmVal::from_float(fvm_val_to_f64(a).powf(fvm_val_to_f64(b)))
                } else {
                    let r = (fvm_val_to_i64(a) as f64).powf(fvm_val_to_i64(b) as f64);
                    FvmVal::from_int(r.round() as i64)
                };
            }
            FvmOpV2::Root => {
                let a = fvm_val_to_f64(reg_stack[reg_base + s1]);
                let b = fvm_val_to_f64(reg_stack[reg_base + s2]);
                reg_stack[reg_base + dst] = FvmVal::from_float(if b != 0.0 { a.powf(1.0 / b) } else { 0.0 });
            }
            FvmOpV2::Neg => {
                let a = fvm_val_unwrap(reg_stack[reg_base + s1]);
                reg_stack[reg_base + dst] = match a.tag {
                    FvmValTag::Int => FvmVal::from_int(a.i64_raw().wrapping_neg()),
                    FvmValTag::Float => FvmVal::from_float(-a.f64_raw()),
                    FvmValTag::Complex if !a.ptr_raw().is_null() => {
                        FvmVal::from_ptr(FvmValTag::Complex, unsafe { flux_complex_neg(a.ptr_raw()) })
                    }
                    _ => FvmVal::from_int(fvm_val_to_i64(a).wrapping_neg()),
                };
            }
            FvmOpV2::Band => {
                reg_stack[reg_base + dst] =
                    FvmVal::from_int(fvm_val_to_i64(reg_stack[reg_base + s1]) & fvm_val_to_i64(reg_stack[reg_base + s2]));
            }
            FvmOpV2::Bor => {
                reg_stack[reg_base + dst] =
                    FvmVal::from_int(fvm_val_to_i64(reg_stack[reg_base + s1]) | fvm_val_to_i64(reg_stack[reg_base + s2]));
            }
            FvmOpV2::Bxor => {
                reg_stack[reg_base + dst] =
                    FvmVal::from_int(fvm_val_to_i64(reg_stack[reg_base + s1]) ^ fvm_val_to_i64(reg_stack[reg_base + s2]));
            }
            FvmOpV2::Bshl => {
                let sh = (fvm_val_to_i64(reg_stack[reg_base + s2]) & 63) as u32;
                reg_stack[reg_base + dst] = FvmVal::from_int(fvm_val_to_i64(reg_stack[reg_base + s1]).wrapping_shl(sh));
            }
            FvmOpV2::Bshr => {
                let sh = (fvm_val_to_i64(reg_stack[reg_base + s2]) & 63) as u32;
                reg_stack[reg_base + dst] = FvmVal::from_int(fvm_val_to_i64(reg_stack[reg_base + s1]).wrapping_shr(sh));
            }
            FvmOpV2::Bshru => {
                let sh = (fvm_val_to_i64(reg_stack[reg_base + s2]) & 63) as u32;
                let u = (fvm_val_to_i64(reg_stack[reg_base + s1]) as u64).wrapping_shr(sh);
                reg_stack[reg_base + dst] = FvmVal::from_int(u as i64);
            }
            FvmOpV2::Bnot => {
                reg_stack[reg_base + dst] = FvmVal::from_int(!fvm_val_to_i64(reg_stack[reg_base + s1]));
            }
            FvmOpV2::Eq => {
                reg_stack[reg_base + dst] =
                    FvmVal::from_bool(fvm_vals_equal(reg_stack[reg_base + s1], reg_stack[reg_base + s2]));
            }
            FvmOpV2::Ne => {
                reg_stack[reg_base + dst] =
                    FvmVal::from_bool(!fvm_vals_equal(reg_stack[reg_base + s1], reg_stack[reg_base + s2]));
            }
            FvmOpV2::Lt => {
                let a = reg_stack[reg_base + s1];
                let b = reg_stack[reg_base + s2];
                let r = if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
                    a.i64_raw() < b.i64_raw()
                } else {
                    fvm_vals_cmp(a, b) < 0
                };
                reg_stack[reg_base + dst] = FvmVal::from_bool(r);
            }
            FvmOpV2::Le => {
                let a = reg_stack[reg_base + s1];
                let b = reg_stack[reg_base + s2];
                let r = if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
                    a.i64_raw() <= b.i64_raw()
                } else {
                    fvm_vals_cmp(a, b) <= 0
                };
                reg_stack[reg_base + dst] = FvmVal::from_bool(r);
            }
            FvmOpV2::Gt => {
                let a = reg_stack[reg_base + s1];
                let b = reg_stack[reg_base + s2];
                let r = if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
                    a.i64_raw() > b.i64_raw()
                } else {
                    fvm_vals_cmp(a, b) > 0
                };
                reg_stack[reg_base + dst] = FvmVal::from_bool(r);
            }
            FvmOpV2::Ge => {
                let a = reg_stack[reg_base + s1];
                let b = reg_stack[reg_base + s2];
                let r = if a.tag == FvmValTag::Int && b.tag == FvmValTag::Int {
                    a.i64_raw() >= b.i64_raw()
                } else {
                    fvm_vals_cmp(a, b) >= 0
                };
                reg_stack[reg_base + dst] = FvmVal::from_bool(r);
            }
            FvmOpV2::And => {
                let r = fvm_val_to_bool(reg_stack[reg_base + s1]) && fvm_val_to_bool(reg_stack[reg_base + s2]);
                reg_stack[reg_base + dst] = FvmVal::from_bool(r);
            }
            FvmOpV2::Or => {
                let r = fvm_val_to_bool(reg_stack[reg_base + s1]) || fvm_val_to_bool(reg_stack[reg_base + s2]);
                reg_stack[reg_base + dst] = FvmVal::from_bool(r);
            }
            FvmOpV2::Not => {
                reg_stack[reg_base + dst] = FvmVal::from_bool(!fvm_val_to_bool(reg_stack[reg_base + s1]));
            }
            FvmOpV2::In => {
                reg_stack[reg_base + dst] = fvm_do_in(reg_stack[reg_base + s1], reg_stack[reg_base + s2]);
            }
            FvmOpV2::Range => {
                let ra = fvm_val_unwrap(reg_stack[reg_base + s1]);
                let rb = fvm_val_unwrap(reg_stack[reg_base + s2]);
                let rg = unsafe { fluxrt::ffi_alloc::malloc(std::mem::size_of::<FvmRange>()) as *mut FvmRange };
                if !rg.is_null() {
                    unsafe {
                        (*rg).has_start = if ra.tag != FvmValTag::Nil { 1 } else { 0 };
                        (*rg).has_end = if rb.tag != FvmValTag::Nil { 1 } else { 0 };
                        (*rg).start = if (*rg).has_start != 0 { fvm_val_to_i64(ra) } else { 1 };
                        (*rg).end = if (*rg).has_end != 0 { fvm_val_to_i64(rb) } else { 0 };
                    }
                }
                reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::Range, rg as *mut c_void);
            }
            FvmOpV2::Jmp => {
                pc = ins.imm32 as usize;
            }
            FvmOpV2::Jif => {
                if !fvm_val_to_bool(reg_stack[reg_base + dst]) {
                    pc = ins.imm32 as usize;
                }
            }
            FvmOpV2::Jit => {
                if fvm_val_to_bool(reg_stack[reg_base + dst]) {
                    pc = ins.imm32 as usize;
                }
            }
            FvmOpV2::ShortCircuit => {
                let cv = reg_stack[reg_base + dst];
                let is_fail = if cv.tag == FvmValTag::Outcome && !cv.ptr_raw().is_null() {
                    unsafe { (*(cv.ptr_raw() as *const FvmOutcome)).is_fail != 0 }
                } else if cv.tag == FvmValTag::Bool {
                    cv.i64_raw() == 0
                } else {
                    false
                };
                if is_fail {
                    pc = ins.imm32 as usize;
                }
            }
            FvmOpV2::Arg1 => {
                if arg_buf.len() < FVM_MAX_ARGS {
                    arg_buf.push(reg_stack[reg_base + s1]);
                }
            }
            FvmOpV2::Arg2 => {
                if arg_buf.len() + 1 < FVM_MAX_ARGS {
                    arg_buf.push(reg_stack[reg_base + s1]);
                    arg_buf.push(reg_stack[reg_base + s2]);
                }
            }
            FvmOpV2::CallLocal => {
                let fid = ins.imm32 as usize;
                let argc_call = ins.aux as usize;
                let arg_start = arg_buf.len().saturating_sub(argc_call);
                if fid >= funcs.len() || frames.len() >= FVM_MAX_FRAMES {
                    ctx.print_err(b"[FVM] Call stack overflow or invalid function id", true);
                    ctx.exit_code = 1;
                    ctx.exited = true;
                    break;
                }
                let callee = &funcs[fid];
                let new_base = reg_base + cur_nregs;
                let needed = new_base + callee.num_regs as usize + 8;
                if needed > reg_stack.len() {
                    if needed > (1usize << 24) {
                        ctx.print_err(b"[FVM] Out of register stack memory", true);
                        ctx.exit_code = 1;
                        ctx.exited = true;
                        break;
                    }
                    let mut ncap = reg_stack.len();
                    while ncap < needed {
                        ncap *= 2;
                    }
                    reg_stack.resize(ncap, FvmVal::nil());
                }
                frames.push(FvmFrame {
                    func_id: cur_func,
                    return_pc: pc as u32,
                    reg_base: reg_base as u32,
                    dst_reg: ins.dst,
                    num_regs: cur_nregs as u16,
                });
                reg_base = new_base;
                cur_func = fid as u32;
                cur_nregs = callee.num_regs as usize;
                for r in &mut reg_stack[reg_base..reg_base + cur_nregs] {
                    *r = FvmVal::nil();
                }
                let copy_n = argc_call.min(callee.num_params as usize);
                for k in 0..copy_n {
                    reg_stack[reg_base + k] = fvm_val_unwrap(arg_buf[arg_start + k]);
                }
                arg_buf.truncate(arg_start);
                code_offset = callee.code_offset as usize;
                code_len = callee.code_len as usize;
                pc = 0;
            }
            FvmOpV2::CallIntrinsic => {
                let argc_call = ins.aux as usize;
                let arg_start = arg_buf.len().saturating_sub(argc_call);
                let rv = fvm_intrinsic_call(&mut ctx, ins.imm32, &arg_buf[arg_start..]);
                arg_buf.truncate(arg_start);
                if ins.dst != FVM_REG_NONE {
                    reg_stack[reg_base + dst] = rv;
                }
            }
            FvmOpV2::CallSym => {
                let argc_call = ins.aux as usize;
                let arg_start = arg_buf.len().saturating_sub(argc_call);
                let sym = string_strs
                    .get(ins.imm32 as usize)
                    .map(|s| s.as_str())
                    .unwrap_or("");
                let rv = fvm_intrinsic_call_by_name(&mut ctx, sym, &arg_buf[arg_start..]);
                arg_buf.truncate(arg_start);
                if ins.dst != FVM_REG_NONE {
                    reg_stack[reg_base + dst] = rv;
                }
            }
            FvmOpV2::Emit => {
                let ev = if ins.dst != FVM_REG_NONE {
                    reg_stack[reg_base + dst]
                } else {
                    FvmVal::nil()
                };
                let is_fail = ins.aux;
                let mut need_wrap = is_fail != 0;
                let msg_str = if ins.s1() != FVM_REG_NONE {
                    let ms = fvm_val_format_string(reg_stack[reg_base + s1]);
                    if ms != "ok" {
                        need_wrap = true;
                    }
                    Some(ms)
                } else {
                    None
                };
                let ret_v = if need_wrap {
                    let m = msg_str
                        .as_deref()
                        .unwrap_or(if is_fail != 0 { "fail" } else { "ok" });
                    make_outcome(ev, is_fail, m)
                } else {
                    fvm_val_unwrap(ev)
                };

                let Some(fr) = frames.pop() else {
                    break;
                };
                cur_func = fr.func_id;
                reg_base = fr.reg_base as usize;
                cur_nregs = fr.num_regs as usize;
                code_offset = funcs[cur_func as usize].code_offset as usize;
                code_len = funcs[cur_func as usize].code_len as usize;
                pc = fr.return_pc as usize;
                if fr.dst_reg != FVM_REG_NONE {
                    reg_stack[reg_base + fr.dst_reg as usize] = ret_v;
                }
            }
            FvmOpV2::ConstComplex => {
                let cs = strings_c
                    .get(ins.imm32 as usize)
                    .map(|s| s.as_ptr())
                    .unwrap_or_else(|| c"0i".as_ptr());
                let c = unsafe { flux_complex_from_str(cs) };
                reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::Complex, c);
            }
            FvmOpV2::ListInit => {
                reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::List, unsafe { flux_list_build(0, 0) });
            }
            FvmOpV2::ListPush => {
                if reg_stack[reg_base + dst].ptr_raw().is_null() {
                    reg_stack[reg_base + dst] =
                        FvmVal::from_ptr(FvmValTag::List, unsafe { flux_list_build(0, 0) });
                }
                let (tag, raw) = fvm_val_to_rt_raw(reg_stack[reg_base + s1]);
                unsafe { flux_list_push_tagged(reg_stack[reg_base + dst].ptr_raw(), tag, raw) };
            }
            FvmOpV2::MapInit => {
                reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::Map, unsafe { flux_map_build(8) });
            }
            FvmOpV2::MapSet => {
                if reg_stack[reg_base + dst].ptr_raw().is_null() {
                    reg_stack[reg_base + dst] =
                        FvmVal::from_ptr(FvmValTag::Map, unsafe { flux_map_build(8) });
                }
                let ks = fvm_val_format_cstr(reg_stack[reg_base + s1]);
                let (tag, raw) = fvm_val_to_rt_raw(reg_stack[reg_base + s2]);
                unsafe { flux_map_set(reg_stack[reg_base + dst].ptr_raw(), ks.as_ptr(), tag, raw) };
            }
            FvmOpV2::SetInit => {
                reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::Set, fvm_make_set());
            }
            FvmOpV2::SetAdd => {
                if reg_stack[reg_base + dst].ptr_raw().is_null() {
                    reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::Set, fvm_make_set());
                }
                let (tag, raw) = fvm_val_to_rt_raw(reg_stack[reg_base + s1]);
                unsafe { flux_set_add_tagged(reg_stack[reg_base + dst].ptr_raw(), tag, raw) };
            }
            FvmOpV2::StructInit => {
                let mp = unsafe { flux_map_build(8) };
                let sname = strings_c
                    .get(ins.imm32 as usize)
                    .map(|s| s.as_ptr())
                    .unwrap_or_else(|| c"".as_ptr());
                unsafe { flux_map_set(mp, c"_struct_name".as_ptr(), 4, sname as usize as i64) };
                reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::Struct, mp);
            }
            FvmOpV2::StructSetField => {
                let mp = reg_stack[reg_base + dst].ptr_raw();
                if !mp.is_null() && s1 < strings_c.len() {
                    let (tag, raw) = fvm_val_to_rt_raw(reg_stack[reg_base + s2]);
                    unsafe { flux_map_set(mp, strings_c[s1].as_ptr(), tag, raw) };
                }
            }
            FvmOpV2::GetIndex => {
                reg_stack[reg_base + dst] = fvm_do_get_index(reg_stack[reg_base + s1], reg_stack[reg_base + s2], false);
            }
            FvmOpV2::SetIndex => {
                let obj = fvm_val_unwrap(reg_stack[reg_base + dst]);
                let idx = reg_stack[reg_base + s1];
                let val = reg_stack[reg_base + s2];
                if obj.tag == FvmValTag::List && !obj.ptr_raw().is_null() {
                    let i = fvm_val_to_i64(idx);
                    let (tag, raw) = fvm_val_to_rt_raw(val);
                    unsafe { flux_list_set_tagged(obj.ptr_raw(), i, tag, raw) };
                } else if (obj.tag == FvmValTag::Map || obj.tag == FvmValTag::Struct) && !obj.ptr_raw().is_null() {
                    let ks = fvm_val_format_cstr(idx);
                    let (tag, raw) = fvm_val_to_rt_raw(val);
                    unsafe { flux_map_set(obj.ptr_raw(), ks.as_ptr(), tag, raw) };
                }
            }
            FvmOpV2::GetSlice => {
                let (s_v, e_v) = if arg_buf.len() >= 2 {
                    let e = arg_buf.pop().unwrap();
                    let s = arg_buf.pop().unwrap();
                    (s, e)
                } else {
                    (FvmVal::nil(), FvmVal::nil())
                };
                reg_stack[reg_base + dst] = fvm_do_get_slice(reg_stack[reg_base + s1], s_v, e_v);
            }
            FvmOpV2::GetField => {
                let fn_name = string_strs.get(s2).map(|s| s.as_str()).unwrap_or("");
                reg_stack[reg_base + dst] = fvm_do_get_field(reg_stack[reg_base + s1], fn_name);
            }
            FvmOpV2::SetField => {
                let obj = fvm_val_unwrap(reg_stack[reg_base + dst]);
                if (obj.tag == FvmValTag::Struct || obj.tag == FvmValTag::Map)
                    && !obj.ptr_raw().is_null()
                    && s1 < strings_c.len()
                {
                    let (tag, raw) = fvm_val_to_rt_raw(reg_stack[reg_base + s2]);
                    unsafe { flux_map_set(obj.ptr_raw(), strings_c[s1].as_ptr(), tag, raw) };
                }
            }
            FvmOpV2::CollLen => {
                let a = fvm_val_unwrap(reg_stack[reg_base + s1]);
                let n = match a.tag {
                    FvmValTag::String => {
                        if a.ptr_raw().is_null() {
                            0
                        } else {
                            unsafe { flux_str_utf8_len(a.ptr_raw() as *const c_char) }
                        }
                    }
                    FvmValTag::List | FvmValTag::Map | FvmValTag::Set | FvmValTag::Struct => {
                        if a.ptr_raw().is_null() {
                            0
                        } else {
                            unsafe { flux_collection_len(a.ptr_raw()) }
                        }
                    }
                    FvmValTag::Range if !a.ptr_raw().is_null() => {
                        let rg = unsafe { &*(a.ptr_raw() as *const FvmRange) };
                        (rg.end - rg.start).abs() + 1
                    }
                    _ => 0,
                };
                reg_stack[reg_base + dst] = FvmVal::from_int(n);
            }
            FvmOpV2::CollGet => {
                reg_stack[reg_base + dst] = fvm_do_get_index(reg_stack[reg_base + s1], reg_stack[reg_base + s2], true);
            }
            FvmOpV2::IsList => {
                let a = fvm_val_unwrap(reg_stack[reg_base + s1]);
                reg_stack[reg_base + dst] = FvmVal::from_bool(a.tag == FvmValTag::List);
            }
            FvmOpV2::DataflowJoin => {
                let a = fvm_val_unwrap(reg_stack[reg_base + s1]);
                let b = fvm_val_unwrap(reg_stack[reg_base + s2]);
                let lst = unsafe { flux_list_build(0, 0) };
                if a.tag == FvmValTag::List && !a.ptr_raw().is_null() {
                    unsafe { flux_list_extend(lst, a.ptr_raw()) };
                } else {
                    let (t1, r1) = fvm_val_to_rt_raw(a);
                    unsafe { flux_list_push_tagged(lst, t1, r1) };
                }
                if b.tag == FvmValTag::List && !b.ptr_raw().is_null() {
                    unsafe { flux_list_extend(lst, b.ptr_raw()) };
                } else {
                    let (t2, r2) = fvm_val_to_rt_raw(b);
                    unsafe { flux_list_push_tagged(lst, t2, r2) };
                }
                reg_stack[reg_base + dst] = FvmVal::from_ptr(FvmValTag::List, lst);
            }
            FvmOpV2::Cast => {
                let ty = string_strs.get(s2).map(|s| s.as_str()).unwrap_or("");
                reg_stack[reg_base + dst] = fvm_do_cast(reg_stack[reg_base + s1], ty);
            }
            FvmOpV2::Print => {
                let mut s = fvm_val_format_string(reg_stack[reg_base + s1]);
                if s.len() >= 19 {
                    if let Ok(cs) = CString::new(s.as_str()) {
                        let norm = unsafe { flux_std_datetime_normalize(cs.as_ptr()) };
                        if !norm.is_null() && norm as *const c_char != cs.as_ptr() {
                            s = unsafe { CStr::from_ptr(norm).to_string_lossy().into_owned() };
                        }
                    }
                }
                ctx.print(s.as_bytes(), ins.aux != 0);
            }
            FvmOpV2::LoadGlobal => {
                let gi = ins.imm32 as usize;
                reg_stack[reg_base + dst] = globals.get(gi).copied().unwrap_or_else(FvmVal::nil);
            }
            FvmOpV2::StoreGlobal => {
                let gi = ins.imm32 as usize;
                if gi < globals.len() {
                    globals[gi] = reg_stack[reg_base + dst];
                }
            }
            FvmOpV2::AddI64 => {
                reg_stack[reg_base + dst] = FvmVal::from_int(
                    reg_stack[reg_base + s1].i64_raw().wrapping_add(reg_stack[reg_base + s2].i64_raw()),
                );
            }
            FvmOpV2::SubI64 => {
                reg_stack[reg_base + dst] = FvmVal::from_int(
                    reg_stack[reg_base + s1].i64_raw().wrapping_sub(reg_stack[reg_base + s2].i64_raw()),
                );
            }
            FvmOpV2::MulI64 => {
                reg_stack[reg_base + dst] = FvmVal::from_int(
                    reg_stack[reg_base + s1].i64_raw().wrapping_mul(reg_stack[reg_base + s2].i64_raw()),
                );
            }
            FvmOpV2::IncI64 => {
                let cur = reg_stack[reg_base + dst].i64_raw();
                let delta = (ins.s1() as i16) as i64;
                reg_stack[reg_base + dst] = FvmVal::from_int(cur.wrapping_add(delta));
            }
        }
    }

    FvmExecResult {
        exit_code: ctx.exit_code,
        instructions: insn_cnt,
        elapsed_us: t0.elapsed().as_micros() as u64,
        stdout_buf: ctx.out_buf,
        stderr_buf: ctx.err_buf,
    }
}
