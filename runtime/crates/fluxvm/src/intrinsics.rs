#![allow(dead_code)]

use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr;
use std::sync::OnceLock;

use crate::bytecode::{FvmRange, FvmVal, FvmValTag};
use crate::engine::{
    flux_collection_len, flux_get_last_tag, flux_list_build, flux_list_push_tagged,
    flux_list_to_map, flux_list_to_set, flux_map_contains_key, flux_set_last_tag,
    flux_set_to_list, flux_str_utf8_len, fvm_val_format_cstr, fvm_val_format_string,
    fvm_val_from_rt_raw, fvm_val_to_bool, fvm_val_to_f64, fvm_val_to_i64, fvm_val_to_ptr,
    fvm_val_to_rt_raw, fvm_val_unwrap, FvmExecCtx, FluxSimdList, FluxSimdRow,
};

#[derive(Clone, Copy)]
pub enum Shape {
    DD,
    DDdd,
    DI,
    DPi,
    DPpi,
    IVoid,
    II,
    IId,
    IIi,
    IIii,
    IIiii,
    IIiiii,
    IIiiiii,
    IIiiiiii,
    IIiiiiiii,
    IIiipiii,
    IIip,
    IIipp,
    IIp,
    IIpp,
    IP,
    IPi,
    IPii,
    IPip,
    IPp,
    IPpp,
    PVoid,
    PI,
    PIii,
    PIp,
    PIpi,
    PIpp,
    PIppp,
    PP,
    PPddi,
    PPi,
    PPp,
    PPpi,
    PPpii,
    PPpp,
    PPppi,
    PPppp,
}

#[derive(Clone, Copy)]
pub struct TableDesc {
    pub name: &'static str,
    pub ptr: *const c_void,
    pub asig: &'static str,
    pub ret_tag: FvmValTag,
    pub shape: Shape,
}

unsafe impl Send for TableDesc {}
unsafe impl Sync for TableDesc {}

include!("intrinsics_table.rs");

extern "C" {
    fn flux_list_push(list: *mut c_void, tag: i64, ival: i64, sval: *const c_char) -> *mut c_void;
    fn flux_str_join(list: *mut c_void, sep: *const c_char) -> *mut c_char;
    fn flux_std_string_llvm_escape(s: *const c_char) -> *mut c_char;
    fn flux_std_io_read_file(path: *const c_char) -> *mut c_char;
    fn flux_std_io_write_file(path: *const c_char, content: *const c_char) -> *mut c_char;
    fn flux_std_io_read_hex_file(path: *const c_char) -> *mut c_char;
    fn flux_std_io_write_hex_file(path: *const c_char, hex_content: *const c_char) -> *mut c_char;
    fn flux_std_io_file_exists(path: *const c_char) -> i64;
    fn flux_std_io_dir_exists(path: *const c_char) -> i64;
    fn flux_std_io_list_dir(
        path: *const c_char,
        build: unsafe extern "C" fn(i64, i64) -> *mut c_void,
        push: unsafe extern "C" fn(*mut c_void, i64, i64, *const c_char) -> *mut c_void,
    ) -> *mut c_void;
    fn flux_std_io_path_join(dir: *const c_char, file: *const c_char) -> *mut c_char;
    fn flux_std_io_path_base_name(path: *const c_char) -> *mut c_char;
    fn flux_std_io_path_dir_name(path: *const c_char) -> *mut c_char;
    fn flux_std_io_delete_file(path: *const c_char) -> i64;
    fn flux_std_os_exec(cmd: *const c_char) -> i64;
    fn flux_std_os_exec_output(cmd: *const c_char) -> *mut c_char;
    fn flux_std_runtime_compiler_version() -> *mut c_char;
    fn flux_std_runtime_executable_path() -> *mut c_char;
    fn flux_std_runtime_allocated_memory() -> i64;
    fn flux_std_runtime_heap_size() -> i64;
    fn flux_std_runtime_pointer_of(ptr: *mut c_void) -> i64;
    fn flux_std_runtime_stack_trace(
        build: unsafe extern "C" fn(i64, i64) -> *mut c_void,
        push: unsafe extern "C" fn(*mut c_void, i64, i64, *const c_char) -> *mut c_void,
    ) -> *mut c_void;

    fn flux_std_datetime_now() -> i64;
    fn flux_std_datetime_today() -> i64;
    fn flux_std_datetime_time() -> i64;
    fn flux_std_datetime_monotonic_now() -> i64;
    fn flux_std_datetime_monotonic_elapsed(start_ns: i64) -> i64;
    fn flux_std_datetime_create_date(y: i64, m: i64, d: i64) -> i64;
    fn flux_std_datetime_create_time(h: i64, m: i64, s: i64) -> i64;
    fn flux_std_datetime_create_time_full(h: i64, m: i64, s: i64, ms: i64, us: i64, ns: i64) -> i64;
    fn flux_std_datetime_parse_iso(text: *const c_char) -> i64;
    fn flux_std_datetime_to_iso(nanos: i64) -> *mut c_char;
    fn flux_std_datetime_format(nanos: i64, pattern: *const c_char) -> *mut c_char;
    fn flux_std_datetime_year(nanos: i64) -> i64;
    fn flux_std_datetime_month(nanos: i64) -> i64;
    fn flux_std_datetime_day(nanos: i64) -> i64;
    fn flux_std_datetime_hour(nanos: i64) -> i64;
    fn flux_std_datetime_minute(nanos: i64) -> i64;
    fn flux_std_datetime_second(nanos: i64) -> i64;
    fn flux_std_datetime_millisecond(nanos: i64) -> i64;
    fn flux_std_datetime_microsecond(nanos: i64) -> i64;
    fn flux_std_datetime_nanosecond(nanos: i64) -> i64;
    fn flux_std_datetime_weekday(nanos: i64) -> i64;
    fn flux_std_datetime_day_of_year(nanos: i64) -> i64;
    fn flux_std_datetime_days_in_month(nanos: i64) -> i64;
    fn flux_std_datetime_quarter(nanos: i64) -> i64;
    fn flux_std_datetime_is_leap_year(nanos: i64) -> i64;
    fn flux_std_datetime_is_weekend(nanos: i64) -> i64;
    fn flux_std_datetime_add_days(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_hours(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_minutes(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_seconds(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_milliseconds(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_microseconds(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_nanoseconds(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_months(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_add_years(nanos: i64, amount: i64) -> i64;
    fn flux_std_datetime_is_before(left: i64, right: i64) -> i64;
    fn flux_std_datetime_is_after(left: i64, right: i64) -> i64;
    fn flux_std_datetime_compare(left: i64, right: i64) -> i64;
    fn flux_std_datetime_days_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_months_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_years_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_hours_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_minutes_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_seconds_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_milliseconds_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_microseconds_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_nanoseconds_between(left: i64, right: i64) -> i64;
    fn flux_std_datetime_to_timezone(nanos: i64, tz: *const c_char) -> *mut c_char;
    fn flux_std_datetime_to_local(nanos: i64) -> *mut c_char;
    fn flux_std_datetime_to_utc(nanos: i64) -> i64;
    fn flux_std_datetime_utc_offset(nanos: i64, tz: *const c_char) -> f64;
    fn flux_std_datetime_local_timezone() -> *mut c_char;
    fn flux_std_datetime_is_daylight_saving_time(nanos: i64, tz: *const c_char) -> i64;
    fn flux_std_datetime_dst_offset(nanos: i64, tz: *const c_char) -> f64;
}

#[inline(always)]
fn arg_ptr(args: &[FvmVal], idx: usize) -> *mut c_void {
    args.get(idx).map(|&v| fvm_val_to_ptr(v)).unwrap_or(ptr::null_mut())
}

#[inline(always)]
fn arg_cstr_ptr(args: &[FvmVal], idx: usize) -> *const c_char {
    let p = arg_ptr(args, idx) as *const c_char;
    if p.is_null() {
        c"".as_ptr()
    } else {
        p
    }
}

#[inline(always)]
fn arg_i64(args: &[FvmVal], idx: usize) -> i64 {
    args.get(idx).map(|&v| fvm_val_to_i64(v)).unwrap_or(0)
}

#[inline(always)]
fn arg_f64(args: &[FvmVal], idx: usize) -> f64 {
    args.get(idx).map(|&v| fvm_val_to_f64(v)).unwrap_or(0.0)
}

#[inline(always)]
fn arg_raw_v(args: &[FvmVal], idx: usize) -> i64 {
    let Some(&v) = args.get(idx) else {
        return 0;
    };
    let (tag, raw) = fvm_val_to_rt_raw(v);
    unsafe { flux_set_last_tag(tag, raw) };
    raw
}

fn wrap_ptr_ret(p: *mut c_void, ret_tag: FvmValTag) -> FvmVal {
    if ret_tag == FvmValTag::String {
        return FvmVal::from_cstr_owned(p as *mut c_char);
    }
    if matches!(ret_tag, FvmValTag::List | FvmValTag::Map | FvmValTag::Set) {
        return FvmVal::from_ptr(ret_tag, p);
    }
    let raw = p as usize as i64;
    let lt = unsafe { flux_get_last_tag(raw) };
    fvm_val_from_rt_raw(lt, raw)
}

#[inline(always)]
fn wrap_i64_ret(r: i64, ret_tag: FvmValTag) -> FvmVal {
    if ret_tag == FvmValTag::Bool {
        FvmVal::from_bool(r != 0)
    } else {
        FvmVal::from_int(r)
    }
}

fn dispatch_table_intrinsic(d: &TableDesc, args: &[FvmVal]) -> FvmVal {
    let mut pa = [ptr::null_mut::<c_void>(); 8];
    let mut ia = [0i64; 8];
    let mut da = [0.0f64; 8];
    let mut fidx = 0usize;

    for (k, ch) in d.asig.bytes().take(8).enumerate() {
        match ch {
            b'0'..=b'3' => ia[k] = (ch - b'0') as i64,
            b'p' => {
                pa[k] = arg_ptr(args, fidx);
                fidx += 1;
            }
            b'd' => {
                da[k] = arg_f64(args, fidx);
                fidx += 1;
            }
            b'v' => {
                ia[k] = arg_raw_v(args, fidx);
                fidx += 1;
            }
            _ => {
                ia[k] = arg_i64(args, fidx);
                fidx += 1;
            }
        }
    }

    unsafe {
        match d.shape {
            Shape::DD => {
                let f: unsafe extern "C" fn(f64) -> f64 = std::mem::transmute(d.ptr);
                FvmVal::from_float(f(da[0]))
            }
            Shape::DDdd => {
                let f: unsafe extern "C" fn(f64, f64, f64) -> f64 = std::mem::transmute(d.ptr);
                FvmVal::from_float(f(da[0], da[1], da[2]))
            }
            Shape::DI => {
                let f: unsafe extern "C" fn(i64) -> f64 = std::mem::transmute(d.ptr);
                FvmVal::from_float(f(ia[0]))
            }
            Shape::DPi => {
                let f: unsafe extern "C" fn(*mut c_void, i64) -> f64 = std::mem::transmute(d.ptr);
                FvmVal::from_float(f(pa[0], ia[1]))
            }
            Shape::DPpi => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void, i64) -> f64 = std::mem::transmute(d.ptr);
                FvmVal::from_float(f(pa[0], pa[1], ia[2]))
            }
            Shape::IVoid => {
                let f: unsafe extern "C" fn() -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(), d.ret_tag)
            }
            Shape::II => {
                let f: unsafe extern "C" fn(i64) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0]), d.ret_tag)
            }
            Shape::IId => {
                let f: unsafe extern "C" fn(i64, f64) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], da[1]), d.ret_tag)
            }
            Shape::IIi => {
                let f: unsafe extern "C" fn(i64, i64) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1]), d.ret_tag)
            }
            Shape::IIii => {
                let f: unsafe extern "C" fn(i64, i64, i64) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], ia[2]), d.ret_tag)
            }
            Shape::IIiii => {
                let f: unsafe extern "C" fn(i64, i64, i64, i64) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], ia[2], ia[3]), d.ret_tag)
            }
            Shape::IIiiii => {
                let f: unsafe extern "C" fn(i64, i64, i64, i64, i64) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], ia[2], ia[3], ia[4]), d.ret_tag)
            }
            Shape::IIiiiii => {
                let f: unsafe extern "C" fn(i64, i64, i64, i64, i64, i64, i64) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], ia[2], ia[3], ia[4], ia[5], ia[6]), d.ret_tag)
            }
            Shape::IIiiiiii => {
                let f: unsafe extern "C" fn(i64, i64, i64, i64, i64, i64, i64) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], ia[2], ia[3], ia[4], ia[5], ia[6]), d.ret_tag)
            }
            Shape::IIiiiiiii => {
                let f: unsafe extern "C" fn(i64, i64, i64, i64, i64, i64, i64, i64) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], ia[2], ia[3], ia[4], ia[5], ia[6], ia[7]), d.ret_tag)
            }
            Shape::IIiipiii => {
                let f: unsafe extern "C" fn(i64, i64, i64, *mut c_void, i64, i64, i64) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], ia[2], pa[3], ia[4], ia[5], ia[6]), d.ret_tag)
            }
            Shape::IIip => {
                let f: unsafe extern "C" fn(i64, i64, *mut c_void) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], pa[2]), d.ret_tag)
            }
            Shape::IIipp => {
                let f: unsafe extern "C" fn(i64, i64, *mut c_void, *mut c_void) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], ia[1], pa[2], pa[3]), d.ret_tag)
            }
            Shape::IIp => {
                let f: unsafe extern "C" fn(i64, *mut c_void) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], pa[1]), d.ret_tag)
            }
            Shape::IIpp => {
                let f: unsafe extern "C" fn(i64, *mut c_void, *mut c_void) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(ia[0], pa[1], pa[2]), d.ret_tag)
            }
            Shape::IP => {
                let f: unsafe extern "C" fn(*mut c_void) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(pa[0]), d.ret_tag)
            }
            Shape::IPi => {
                let f: unsafe extern "C" fn(*mut c_void, i64) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(pa[0], ia[1]), d.ret_tag)
            }
            Shape::IPii => {
                let f: unsafe extern "C" fn(*mut c_void, i64, i64) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(pa[0], ia[1], ia[2]), d.ret_tag)
            }
            Shape::IPip => {
                let f: unsafe extern "C" fn(*mut c_void, i64, *mut c_void) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(pa[0], ia[1], pa[2]), d.ret_tag)
            }
            Shape::IPp => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i64 = std::mem::transmute(d.ptr);
                wrap_i64_ret(f(pa[0], pa[1]), d.ret_tag)
            }
            Shape::IPpp => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i64 =
                    std::mem::transmute(d.ptr);
                wrap_i64_ret(f(pa[0], pa[1], pa[2]), d.ret_tag)
            }
            Shape::PVoid => {
                let f: unsafe extern "C" fn() -> *mut c_void = std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(), d.ret_tag)
            }
            Shape::PI => {
                let f: unsafe extern "C" fn(i64) -> *mut c_void = std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(ia[0]), d.ret_tag)
            }
            Shape::PIii => {
                let f: unsafe extern "C" fn(i64, i64, i64) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(ia[0], ia[1], ia[2]), d.ret_tag)
            }
            Shape::PIp => {
                let f: unsafe extern "C" fn(i64, *mut c_void) -> *mut c_void = std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(ia[0], pa[1]), d.ret_tag)
            }
            Shape::PIpi => {
                let f: unsafe extern "C" fn(i64, *mut c_void, i64) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(ia[0], pa[1], ia[2]), d.ret_tag)
            }
            Shape::PIpp => {
                let f: unsafe extern "C" fn(i64, *mut c_void, *mut c_void) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(ia[0], pa[1], pa[2]), d.ret_tag)
            }
            Shape::PIppp => {
                let f: unsafe extern "C" fn(i64, *mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(ia[0], pa[1], pa[2], pa[3]), d.ret_tag)
            }
            Shape::PP => {
                let f: unsafe extern "C" fn(*mut c_void) -> *mut c_void = std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0]), d.ret_tag)
            }
            Shape::PPddi => {
                let f: unsafe extern "C" fn(*mut c_void, f64, f64, i64) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], da[1], da[2], ia[3]), d.ret_tag)
            }
            Shape::PPi => {
                let f: unsafe extern "C" fn(*mut c_void, i64) -> *mut c_void = std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], ia[1]), d.ret_tag)
            }
            Shape::PPp => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], pa[1]), d.ret_tag)
            }
            Shape::PPpi => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void, i64) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], pa[1], ia[2]), d.ret_tag)
            }
            Shape::PPpii => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void, i64, i64) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], pa[1], ia[2], ia[3]), d.ret_tag)
            }
            Shape::PPpp => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], pa[1], pa[2]), d.ret_tag)
            }
            Shape::PPppi => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, i64) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], pa[1], pa[2], ia[3]), d.ret_tag)
            }
            Shape::PPppp => {
                let f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                    std::mem::transmute(d.ptr);
                wrap_ptr_ret(f(pa[0], pa[1], pa[2], pa[3]), d.ret_tag)
            }
        }
    }
}

type CustomFn = fn(&mut FvmExecCtx, &[FvmVal]) -> FvmVal;

fn bi_print(ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    for &a in args {
        let s = fvm_val_format_string(a);
        ctx.print(s.as_bytes(), false);
    }
    FvmVal::nil()
}

fn bi_println(ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if args.is_empty() {
        ctx.print(b"", true);
        return FvmVal::nil();
    }
    for (i, &a) in args.iter().enumerate() {
        let s = fvm_val_format_string(a);
        ctx.print(s.as_bytes(), i + 1 == args.len());
    }
    FvmVal::nil()
}

fn bi_print_err(ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let s = args.first().map(|&a| fvm_val_format_string(a)).unwrap_or_default();
    ctx.print_err(s.as_bytes(), true);
    FvmVal::nil()
}

fn bi_input(ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if let Some(&a0) = args.first() {
        let p = fvm_val_format_string(a0);
        if !p.is_empty() {
            ctx.print(p.as_bytes(), false);
        }
    }
    let line = ctx.readline();
    FvmVal::from_str_dup(&line)
}

fn bi_os_exit(ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let code = if args.is_empty() { 0 } else { arg_i64(args, 0) };
    ctx.exit_code = code as i32;
    ctx.exited = true;
    FvmVal::from_int(code)
}

fn bi_runtime_panic(ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let msg = args
        .first()
        .map(|&a| fvm_val_format_string(a))
        .unwrap_or_else(|| "panic".to_string());
    ctx.print_err(b"Runtime Panic: ", false);
    ctx.print_err(msg.as_bytes(), true);
    ctx.exit_code = 1;
    ctx.exited = true;
    FvmVal::from_int(1)
}

fn bi_runtime_trap(ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    ctx.print_err(b"Runtime Trap triggered", true);
    ctx.exit_code = 1;
    ctx.exited = true;
    FvmVal::from_int(1)
}

fn bi_runtime_backend(_ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    FvmVal::from_str_dup("vmr")
}

fn bi_runtime_compiler_version(_ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    let s = unsafe { flux_std_runtime_compiler_version() };
    if s.is_null() {
        FvmVal::from_str_dup("1.2.0")
    } else {
        FvmVal::from_cstr_owned(s)
    }
}

fn bi_runtime_executable_path(_ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    let s = unsafe { flux_std_runtime_executable_path() };
    if s.is_null() {
        FvmVal::from_str_dup("fluxvm")
    } else {
        FvmVal::from_cstr_owned(s)
    }
}

fn bi_runtime_get_args(ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    unsafe {
        let mut lst = flux_list_build(0, 4);
        for a in ctx.argv {
            let cs = CString::new(a.as_str()).unwrap_or_else(|_| CString::new("").unwrap());
            lst = flux_list_push(lst, 4, cs.as_ptr() as usize as i64, cs.as_ptr());
        }
        FvmVal::from_ptr(FvmValTag::List, lst)
    }
}

fn bi_runtime_alloc_mem(_ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    FvmVal::from_int(unsafe { flux_std_runtime_allocated_memory() })
}

fn bi_runtime_heap_size(_ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    FvmVal::from_int(unsafe { flux_std_runtime_heap_size() })
}

fn bi_runtime_pointer_of(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_int(unsafe { flux_std_runtime_pointer_of(arg_ptr(args, 0)) })
}

fn bi_runtime_stack_trace(_ctx: &mut FvmExecCtx, _args: &[FvmVal]) -> FvmVal {
    let lst = unsafe { flux_std_runtime_stack_trace(flux_list_build, flux_list_push) };
    FvmVal::from_ptr(FvmValTag::List, lst)
}

fn bi_runtime_get_type_name(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let Some(&a0) = args.first() else {
        return FvmVal::from_str_dup("nil");
    };
    let name = match fvm_val_unwrap(a0).tag {
        FvmValTag::Bool => "bool",
        FvmValTag::Int => "int64",
        FvmValTag::Float => "float64",
        FvmValTag::String => "string",
        FvmValTag::List => "list",
        FvmValTag::Map => "map",
        FvmValTag::Set => "set",
        FvmValTag::Struct => "struct",
        FvmValTag::Complex => "complex",
        FvmValTag::Range => "range",
        _ => "data",
    };
    FvmVal::from_str_dup(name)
}

fn bi_map_contains_key(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if args.len() < 2 {
        return FvmVal::from_bool(false);
    }
    let m = arg_ptr(args, 0);
    let ks = fvm_val_format_cstr(args[1]);
    FvmVal::from_bool(unsafe { flux_map_contains_key(m, ks.as_ptr()) })
}

fn bi_list_push_back(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if args.len() < 2 {
        return args.first().copied().unwrap_or_else(FvmVal::nil);
    }
    let lv = fvm_val_unwrap(args[0]);
    let mut lp = lv.ptr_raw();
    if lp.is_null() {
        lp = unsafe { flux_list_build(0, 0) };
    }
    let (tag, raw) = fvm_val_to_rt_raw(args[1]);
    unsafe { flux_list_push_tagged(lp, tag, raw) };
    FvmVal::from_ptr(FvmValTag::List, lp)
}

fn bi_coll_len(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let Some(&a0) = args.first() else {
        return FvmVal::from_int(0);
    };
    let v = fvm_val_unwrap(a0);
    let n = match v.tag {
        FvmValTag::String => {
            if v.ptr_raw().is_null() {
                0
            } else {
                unsafe { flux_str_utf8_len(v.ptr_raw() as *const c_char) }
            }
        }
        FvmValTag::List | FvmValTag::Map | FvmValTag::Set | FvmValTag::Struct => {
            if v.ptr_raw().is_null() {
                0
            } else {
                unsafe { flux_collection_len(v.ptr_raw()) }
            }
        }
        FvmValTag::Range if !v.ptr_raw().is_null() => {
            let rg = unsafe { &*(v.ptr_raw() as *const FvmRange) };
            (rg.end - rg.start).abs() + 1
        }
        _ => 0,
    };
    FvmVal::from_int(n)
}

fn bi_str_byte_len(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let p = arg_ptr(args, 0) as *const c_char;
    if p.is_null() {
        FvmVal::from_int(0)
    } else {
        FvmVal::from_int(unsafe { CStr::from_ptr(p).to_bytes().len() as i64 })
    }
}

fn bi_str_join(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if args.len() < 2 {
        return FvmVal::from_str_dup("");
    }
    let s = unsafe { flux_str_join(arg_ptr(args, 0), arg_cstr_ptr(args, 1)) };
    FvmVal::from_cstr_owned(s)
}

fn bi_str_llvm_escape(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let r = unsafe { flux_std_string_llvm_escape(arg_cstr_ptr(args, 0)) };
    FvmVal::from_cstr_owned(r)
}

fn bi_set_to_list(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_ptr(FvmValTag::List, unsafe { flux_set_to_list(arg_ptr(args, 0)) })
}

fn bi_list_to_set(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_ptr(FvmValTag::Set, unsafe { flux_list_to_set(arg_ptr(args, 0)) })
}

fn bi_io_read_file(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_io_read_file(arg_cstr_ptr(args, 0)) })
}
fn bi_io_write_file(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_io_write_file(arg_cstr_ptr(args, 0), arg_cstr_ptr(args, 1)) })
}
fn bi_io_read_hex_file(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_io_read_hex_file(arg_cstr_ptr(args, 0)) })
}
fn bi_io_write_hex_file(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_io_write_hex_file(arg_cstr_ptr(args, 0), arg_cstr_ptr(args, 1)) })
}
fn bi_io_file_exists(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_bool(unsafe { flux_std_io_file_exists(arg_cstr_ptr(args, 0)) != 0 })
}
fn bi_io_dir_exists(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_bool(unsafe { flux_std_io_dir_exists(arg_cstr_ptr(args, 0)) != 0 })
}
fn bi_io_list_dir(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    let p = if args.is_empty() { c".".as_ptr() } else { arg_cstr_ptr(args, 0) };
    let lst = unsafe { flux_std_io_list_dir(p, flux_list_build, flux_list_push) };
    FvmVal::from_ptr(FvmValTag::List, lst)
}
fn bi_io_path_join(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_io_path_join(arg_cstr_ptr(args, 0), arg_cstr_ptr(args, 1)) })
}
fn bi_io_path_base(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_io_path_base_name(arg_cstr_ptr(args, 0)) })
}
fn bi_io_path_dir(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_io_path_dir_name(arg_cstr_ptr(args, 0)) })
}
fn bi_io_delete_file(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_bool(unsafe { flux_std_io_delete_file(arg_cstr_ptr(args, 0)) != 0 })
}
fn bi_os_exec(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_int(unsafe { flux_std_os_exec(arg_cstr_ptr(args, 0)) })
}
fn bi_os_exec_output(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_cstr_owned(unsafe { flux_std_os_exec_output(arg_cstr_ptr(args, 0)) })
}
fn bi_identity(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    args.first().copied().unwrap_or_else(FvmVal::nil)
}

fn spy_row_elem_type(row: &FluxSimdRow) -> &'static str {
    match row.tag {
        1 => "bool",
        2 => "int64",
        3 => "float64",
        4 => "string",
        5 => "list",
        6 => "map",
        7 => "set",
        _ => "int64",
    }
}

fn bi_spy(ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if args.is_empty() {
        return FvmVal::nil();
    }
    let u = fvm_val_unwrap(args[0]);
    let orig = if args.len() >= 2 && args[1].tag == FvmValTag::String && !args[1].ptr_raw().is_null() {
        let s = unsafe { CStr::from_ptr(args[1].ptr_raw() as *const c_char).to_string_lossy() };
        if s.is_empty() { "AST_EXPR".to_string() } else { s.into_owned() }
    } else {
        "AST_EXPR".to_string()
    };
    let liveness = if args.len() >= 3 { arg_i64(args, 2) } else { 0 };
    let flags = if args.len() >= 4 { arg_i64(args, 3) } else { 0 };

    let hdr = format!("[SPY TELEMETRY - Origem: {}]", orig);
    ctx.print(hdr.as_bytes(), true);

    let val_s = fvm_val_format_string(u);
    if (u.tag == FvmValTag::List || u.tag == FvmValTag::Set) && !u.ptr_raw().is_null() {
        unsafe {
            let l1 = &*(u.ptr_raw() as *const FluxSimdList);
            let d1 = l1.len;
            let mut rk = 1i64;
            let mut shp = format!("{}", d1);
            let mut elem_t = "data";
            if d1 > 0 && l1.data_ptr != 0 {
                let r1 = &*(l1.data_ptr as usize as *const FluxSimdRow);
                if r1.tag == 5 && r1.val != 0 {
                    rk = 2;
                    let l2 = &*(r1.val as usize as *const FluxSimdList);
                    let d2 = l2.len;
                    shp = format!("{},{}", d1, d2);
                    if d2 > 0 && l2.data_ptr != 0 {
                        let r2 = &*(l2.data_ptr as usize as *const FluxSimdRow);
                        if r2.tag == 5 && r2.val != 0 {
                            rk = 3;
                            let l3 = &*(r2.val as usize as *const FluxSimdList);
                            let d3 = l3.len;
                            shp = format!("{},{},{}", d1, d2, d3);
                            if d3 > 0 && l3.data_ptr != 0 {
                                let r3 = &*(l3.data_ptr as usize as *const FluxSimdRow);
                                elem_t = spy_row_elem_type(r3);
                            }
                        } else {
                            elem_t = spy_row_elem_type(r2);
                        }
                    }
                } else {
                    elem_t = spy_row_elem_type(r1);
                }
            }
            let l_data = format!("├─ 📦 DADOS: {} | Rank {} (Tensor[{}])", val_s, rk, shp);
            ctx.print(l_data.as_bytes(), true);
            let l_typ = format!("├─ 🧠 TIPAGEM: Tensor[{}] of {}", shp, elem_t);
            ctx.print(l_typ.as_bytes(), true);
        }
    } else {
        let t_lbl = match u.tag {
            FvmValTag::Int => "Int64",
            FvmValTag::Float => "Float64",
            FvmValTag::String => "String",
            FvmValTag::Bool => "Bool",
            FvmValTag::Complex => "Complex",
            FvmValTag::Map | FvmValTag::Struct => "Map",
            _ => "None",
        };
        let l_data = format!("├─ 📦 DADOS: {} | Rank 0 (Escalar)", val_s);
        ctx.print(l_data.as_bytes(), true);
        let l_typ = format!("├─ 🧠 TIPAGEM: {}", t_lbl);
        ctx.print(l_typ.as_bytes(), true);
    }

    if (flags & 2) != 0 {
        ctx.print("│  └─ Aviso de Operação: Promoção Automática (Widening) detetada.".as_bytes(), true);
    }
    if (flags & 1) != 0 {
        ctx.print("├─ ⚡ HARDWARE DISPATCH: CPU (Pipeline de Dataflow)".as_bytes(), true);
    } else {
        ctx.print("├─ ⚡ HARDWARE DISPATCH: CPU (ALU Escalar padrão)".as_bytes(), true);
    }
    let l_mem = format!("└─ 💾 MEMÓRIA: Liveness Out-Degree = {}", liveness);
    ctx.print(l_mem.as_bytes(), true);
    if liveness > 0 {
        ctx.print("   └─ Ação Pendente: Memória será preservada após a leitura (regra de imutabilidade).".as_bytes(), true);
    } else {
        ctx.print("   └─ Ação Pendente: Memória será reciclada após o escopo.".as_bytes(), true);
    }
    args[0]
}

fn bi_cast_str(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if args.is_empty() { FvmVal::from_str_dup("") } else { FvmVal::from_str_dup(&fvm_val_format_string(args[0])) }
}
fn bi_cast_int(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_int(if args.is_empty() { 0 } else { arg_i64(args, 0) })
}
fn bi_cast_float(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_float(if args.is_empty() { 0.0 } else { arg_f64(args, 0) })
}
fn bi_cast_bool(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    FvmVal::from_bool(!args.is_empty() && fvm_val_to_bool(args[0]))
}

// DateTime wrappers
fn bi_dt_now(_c: &mut FvmExecCtx, _a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_now() }) }
fn bi_dt_today(_c: &mut FvmExecCtx, _a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_today() }) }
fn bi_dt_time(_c: &mut FvmExecCtx, _a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_time() }) }
fn bi_dt_mono_now(_c: &mut FvmExecCtx, _a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_monotonic_now() }) }
fn bi_dt_mono_elap(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_monotonic_elapsed(arg_i64(a, 0)) }) }
fn bi_dt_create_date(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_create_date(arg_i64(a,0), arg_i64(a,1), arg_i64(a,2)) }) }
fn bi_dt_create_time(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_create_time(arg_i64(a,0), arg_i64(a,1), arg_i64(a,2)) }) }
fn bi_dt_create_time_full(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_create_time_full(arg_i64(a,0), arg_i64(a,1), arg_i64(a,2), arg_i64(a,3), arg_i64(a,4), arg_i64(a,5)) }) }
fn bi_dt_parse_iso(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_parse_iso(arg_cstr_ptr(a, 0)) }) }
fn bi_dt_to_iso(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_cstr_owned(unsafe { flux_std_datetime_to_iso(arg_i64(a, 0)) }) }
fn bi_dt_format(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_cstr_owned(unsafe { flux_std_datetime_format(arg_i64(a, 0), arg_cstr_ptr(a, 1)) }) }
fn bi_dt_year(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_year(arg_i64(a,0)) }) }
fn bi_dt_month(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_month(arg_i64(a,0)) }) }
fn bi_dt_day(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_day(arg_i64(a,0)) }) }
fn bi_dt_hour(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_hour(arg_i64(a,0)) }) }
fn bi_dt_minute(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_minute(arg_i64(a,0)) }) }
fn bi_dt_second(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_second(arg_i64(a,0)) }) }
fn bi_dt_ms(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_millisecond(arg_i64(a,0)) }) }
fn bi_dt_us(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_microsecond(arg_i64(a,0)) }) }
fn bi_dt_ns(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_nanosecond(arg_i64(a,0)) }) }
fn bi_dt_weekday(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_weekday(arg_i64(a,0)) }) }
fn bi_dt_doy(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_day_of_year(arg_i64(a,0)) }) }
fn bi_dt_dim(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_days_in_month(arg_i64(a,0)) }) }
fn bi_dt_quarter(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_quarter(arg_i64(a,0)) }) }
fn bi_dt_leap(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_bool(unsafe { flux_std_datetime_is_leap_year(arg_i64(a,0)) != 0 }) }
fn bi_dt_weekend(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_bool(unsafe { flux_std_datetime_is_weekend(arg_i64(a,0)) != 0 }) }
fn bi_dt_add_days(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_days(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_hours(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_hours(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_mins(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_minutes(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_secs(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_seconds(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_ms(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_milliseconds(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_us(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_microseconds(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_ns(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_nanoseconds(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_months(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_months(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_add_years(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_add_years(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_is_before(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_bool(unsafe { flux_std_datetime_is_before(arg_i64(a,0), arg_i64(a,1)) != 0 }) }
fn bi_dt_is_after(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_bool(unsafe { flux_std_datetime_is_after(arg_i64(a,0), arg_i64(a,1)) != 0 }) }
fn bi_dt_compare(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_compare(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_days_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_days_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_months_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_months_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_years_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_years_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_hours_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_hours_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_mins_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_minutes_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_secs_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_seconds_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_ms_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_milliseconds_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_us_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_microseconds_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_ns_between(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_nanoseconds_between(arg_i64(a,0), arg_i64(a,1)) }) }
fn bi_dt_to_tz(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal {
    let tz = if args_has_str(a, 1) { arg_cstr_ptr(a, 1) } else { c"UTC".as_ptr() };
    FvmVal::from_cstr_owned(unsafe { flux_std_datetime_to_timezone(arg_i64(a, 0), tz) })
}
fn bi_dt_to_local(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_cstr_owned(unsafe { flux_std_datetime_to_local(arg_i64(a, 0)) }) }
fn bi_dt_to_utc(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal { FvmVal::from_int(unsafe { flux_std_datetime_to_utc(arg_i64(a, 0)) }) }
fn bi_dt_utc_off(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal {
    let tz = if args_has_str(a, 1) { arg_cstr_ptr(a, 1) } else { c"UTC".as_ptr() };
    FvmVal::from_float(unsafe { flux_std_datetime_utc_offset(arg_i64(a, 0), tz) })
}
fn bi_dt_local_tz(_c: &mut FvmExecCtx, _a: &[FvmVal]) -> FvmVal {
    let s = unsafe { flux_std_datetime_local_timezone() };
    if s.is_null() { FvmVal::from_str_dup("UTC") } else { FvmVal::from_cstr_owned(s) }
}
fn bi_dt_is_dst(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal {
    let tz = if args_has_str(a, 1) { arg_cstr_ptr(a, 1) } else { c"UTC".as_ptr() };
    FvmVal::from_bool(unsafe { flux_std_datetime_is_daylight_saving_time(arg_i64(a, 0), tz) != 0 })
}
fn bi_dt_dst_off(_c: &mut FvmExecCtx, a: &[FvmVal]) -> FvmVal {
    let tz = if args_has_str(a, 1) { arg_cstr_ptr(a, 1) } else { c"UTC".as_ptr() };
    FvmVal::from_float(unsafe { flux_std_datetime_dst_offset(arg_i64(a, 0), tz) })
}

fn bi_low_extern_call(_ctx: &mut FvmExecCtx, args: &[FvmVal]) -> FvmVal {
    if args.len() < 4 {
        return FvmVal::nil();
    }
    let lib = fvm_val_format_string(args[0]);
    let sym = fvm_val_format_string(args[1]);
    let ret_name = fvm_val_format_string(args[2]);
    let sig_spec = fvm_val_format_string(args[3]);
    let rk_lower = ret_name.trim().to_ascii_lowercase();
    let rk = fluxrt::low_ext::RetKind::from_name(&rk_lower);

    let mut resolved = if lib.contains('|') {
        let mut found: Option<usize> = None;
        for cand in lib.split('|').filter(|s| !s.is_empty()) {
            if let Ok(a) = unsafe { fluxrt::low_ext::resolve_extern_symbol(cand, &sym) } {
                found = Some(a);
                break;
            }
        }
        found
    } else {
        unsafe { fluxrt::low_ext::resolve_extern_symbol(&lib, &sym) }.ok()
    };
    if resolved.is_none() && lib.contains('|') {
        resolved = unsafe { fluxrt::low_ext::resolve_extern_symbol("", &sym) }.ok();
    }
    let sym_addr = match resolved {
        Some(a) => a,
        None => return FvmVal::nil(),
    };

    let call_args = &args[4..];
    let mut kinds: Vec<u8> = Vec::with_capacity(call_args.len());
    let mut raw_args: Vec<u64> = Vec::with_capacity(call_args.len());
    let mut pinned_cstrs: Vec<CString> = Vec::new();
    let sig_bytes = sig_spec.as_bytes();

    for (idx, &av) in call_args.iter().enumerate() {
        let u = fvm_val_unwrap(av);
        let spec_ch = sig_bytes.get(idx).copied().unwrap_or(0);
        if spec_ch == b's' || (spec_ch == 0 && u.tag == FvmValTag::String) {
            let cs = fvm_val_format_cstr(av);
            let addr = cs.as_ptr() as usize as u64;
            pinned_cstrs.push(cs);
            kinds.push(b'p');
            raw_args.push(addr);
        } else if spec_ch == b'd' || (spec_ch == 0 && u.tag == FvmValTag::Float) {
            kinds.push(b'd');
            raw_args.push(arg_f64(call_args, idx).to_bits());
        } else if spec_ch == b'f' {
            kinds.push(b'f');
            raw_args.push(arg_f64(call_args, idx).to_bits());
        } else {
            let kind = if spec_ch == b'p' { b'p' } else { b'i' };
            kinds.push(kind);
            raw_args.push(arg_i64(call_args, idx) as u64);
        }
    }

    let res = unsafe { fluxrt::low_ext::dispatch_extern_call(sym_addr, rk, &kinds, &raw_args) };
    drop(pinned_cstrs);

    match res {
        Ok(raw) => match rk_lower.as_str() {
            "void" | "nil" => FvmVal::nil(),
            "bool" => FvmVal::from_bool(raw != 0),
            "float64" | "f64" | "double" | "float" | "float32" | "f32" => {
                FvmVal::from_float(f64::from_bits(raw as u64))
            }
            "string" => {
                let p = unsafe { fluxrt::low_ext::flux_low_raw_read_cstr(raw) };
                FvmVal::from_cstr_owned(p)
            }
            _ => FvmVal::from_int(raw),
        },
        Err(_) => FvmVal::nil(),
    }
}

#[inline(always)]
fn args_has_str(a: &[FvmVal], idx: usize) -> bool {
    !arg_ptr(a, idx).is_null()
}

static CUSTOM_INTRINSICS: &[(&str, CustomFn)] = &[
    ("print", bi_print),
    ("println", bi_println),
    ("stdIoPrint", bi_print),
    ("stdIoPrintLn", bi_println),
    ("stdIoPrintErr", bi_print_err),
    ("input", bi_input),
    ("stdIoReadLine", bi_input),
    ("readLine", bi_input),
    ("readLn", bi_input),
    ("len", bi_coll_len),
    ("str", bi_cast_str),
    ("int", bi_cast_int),
    ("float", bi_cast_float),
    ("bool", bi_cast_bool),
    ("borrow", bi_identity),
    ("borrow_mut", bi_identity),
    ("move", bi_identity),
    ("copy", bi_identity),
    ("spy", bi_spy),
    ("stdSpy", bi_spy),
    ("stdMapContainsKey", bi_map_contains_key),
    ("stdListPushBack", bi_list_push_back),
    ("listPushBack", bi_list_push_back),
    ("stdCollectionLength", bi_coll_len),
    ("stdStringByteLength", bi_str_byte_len),
    ("stdStringJoin", bi_str_join),
    ("stdStringLlvmEscape", bi_str_llvm_escape),
    ("stdCollectionToList", bi_set_to_list),
    ("stdListToSet", bi_list_to_set),
    ("stdIoReadFile", bi_io_read_file),
    ("stdIoWriteFile", bi_io_write_file),
    ("stdIoReadHexFile", bi_io_read_hex_file),
    ("stdIoWriteHexFile", bi_io_write_hex_file),
    ("stdIoFileExists", bi_io_file_exists),
    ("stdIoDirExists", bi_io_dir_exists),
    ("stdIoListDir", bi_io_list_dir),
    ("stdIoPathJoin", bi_io_path_join),
    ("stdIoPathBaseName", bi_io_path_base),
    ("stdIoPathDirName", bi_io_path_dir),
    ("stdIoDeleteFile", bi_io_delete_file),
    ("stdOsExec", bi_os_exec),
    ("stdOsExecOutput", bi_os_exec_output),
    ("stdOsExit", bi_os_exit),
    ("stdRuntimeGetArgs", bi_runtime_get_args),
    ("stdRuntimeBackend", bi_runtime_backend),
    ("stdRuntimeCompilerVersion", bi_runtime_compiler_version),
    ("stdRuntimeExecutablePath", bi_runtime_executable_path),
    ("stdRuntimeAllocatedMemory", bi_runtime_alloc_mem),
    ("stdRuntimeHeapSize", bi_runtime_heap_size),
    ("stdRuntimePointerOf", bi_runtime_pointer_of),
    ("stdRuntimeStackTrace", bi_runtime_stack_trace),
    ("stdRuntimePanic", bi_runtime_panic),
    ("stdRuntimeTrap", bi_runtime_trap),
    ("stdRuntimeGetTypeName", bi_runtime_get_type_name),
    ("stdLowExternCall", bi_low_extern_call),
    ("stdDateTimeNow", bi_dt_now),
    ("stdDateTimeToday", bi_dt_today),
    ("stdDateTimeTime", bi_dt_time),
    ("stdDateTimeMonotonicNow", bi_dt_mono_now),
    ("stdDateTimeMonotonicElapsed", bi_dt_mono_elap),
    ("stdDateTimeCreateDate", bi_dt_create_date),
    ("stdDateTimeCreateTime", bi_dt_create_time),
    ("stdDateTimeCreateTimeFull", bi_dt_create_time_full),
    ("stdDateTimeParseIso", bi_dt_parse_iso),
    ("stdDateTimeToIso", bi_dt_to_iso),
    ("stdDateTimeFormat", bi_dt_format),
    ("stdDateTimeYear", bi_dt_year),
    ("stdDateTimeMonth", bi_dt_month),
    ("stdDateTimeDay", bi_dt_day),
    ("stdDateTimeHour", bi_dt_hour),
    ("stdDateTimeMinute", bi_dt_minute),
    ("stdDateTimeSecond", bi_dt_second),
    ("stdDateTimeMillisecond", bi_dt_ms),
    ("stdDateTimeMicrosecond", bi_dt_us),
    ("stdDateTimeNanosecond", bi_dt_ns),
    ("stdDateTimeWeekday", bi_dt_weekday),
    ("stdDateTimeDayOfYear", bi_dt_doy),
    ("stdDateTimeDaysInMonth", bi_dt_dim),
    ("stdDateTimeQuarter", bi_dt_quarter),
    ("stdDateTimeIsLeapYear", bi_dt_leap),
    ("stdDateTimeIsWeekend", bi_dt_weekend),
    ("stdDateTimeAddDays", bi_dt_add_days),
    ("stdDateTimeAddHours", bi_dt_add_hours),
    ("stdDateTimeAddMinutes", bi_dt_add_mins),
    ("stdDateTimeAddSeconds", bi_dt_add_secs),
    ("stdDateTimeAddMilliseconds", bi_dt_add_ms),
    ("stdDateTimeAddMicroseconds", bi_dt_add_us),
    ("stdDateTimeAddNanoseconds", bi_dt_add_ns),
    ("stdDateTimeAddMonths", bi_dt_add_months),
    ("stdDateTimeAddYears", bi_dt_add_years),
    ("stdDateTimeIsBefore", bi_dt_is_before),
    ("stdDateTimeIsAfter", bi_dt_is_after),
    ("stdDateTimeCompare", bi_dt_compare),
    ("stdDateTimeDaysBetween", bi_dt_days_between),
    ("stdDateTimeMonthsBetween", bi_dt_months_between),
    ("stdDateTimeYearsBetween", bi_dt_years_between),
    ("stdDateTimeHoursBetween", bi_dt_hours_between),
    ("stdDateTimeMinutesBetween", bi_dt_mins_between),
    ("stdDateTimeSecondsBetween", bi_dt_secs_between),
    ("stdDateTimeMillisecondsBetween", bi_dt_ms_between),
    ("stdDateTimeMicrosecondsBetween", bi_dt_us_between),
    ("stdDateTimeNanosecondsBetween", bi_dt_ns_between),
    ("stdDateTimeToTimeZone", bi_dt_to_tz),
    ("stdDateTimeToLocal", bi_dt_to_local),
    ("stdDateTimeToUtc", bi_dt_to_utc),
    ("stdDateTimeUtcOffset", bi_dt_utc_off),
    ("stdDateTimeLocalTimeZone", bi_dt_local_tz),
    ("stdDateTimeIsDaylightSavingTime", bi_dt_is_dst),
    ("stdDateTimeDstOffset", bi_dt_dst_off),
];

static INTRIN_MAP: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();

fn intrin_map() -> &'static HashMap<&'static str, u32> {
    INTRIN_MAP.get_or_init(|| {
        let mut m = HashMap::with_capacity(CUSTOM_INTRINSICS.len() + TABLE_INTRINSICS.len());
        for (i, &(name, _)) in CUSTOM_INTRINSICS.iter().enumerate() {
            m.entry(name).or_insert(i as u32);
        }
        let base = CUSTOM_INTRINSICS.len() as u32;
        for (i, d) in TABLE_INTRINSICS.iter().enumerate() {
            m.entry(d.name).or_insert(base + i as u32);
        }
        m
    })
}

pub fn fvm_intrinsic_resolve(name: &str) -> Option<u32> {
    if name.is_empty() {
        return None;
    }
    intrin_map().get(name).copied()
}

pub fn fvm_intrinsic_call(ctx: &mut FvmExecCtx, id: u32, args: &[FvmVal]) -> FvmVal {
    let idx = id as usize;
    if idx < CUSTOM_INTRINSICS.len() {
        return CUSTOM_INTRINSICS[idx].1(ctx, args);
    }
    let tidx = idx - CUSTOM_INTRINSICS.len();
    if tidx < TABLE_INTRINSICS.len() {
        return dispatch_table_intrinsic(&TABLE_INTRINSICS[tidx], args);
    }
    FvmVal::nil()
}

pub fn fvm_intrinsic_call_by_name(ctx: &mut FvmExecCtx, name: &str, args: &[FvmVal]) -> FvmVal {
    if let Some(id) = fvm_intrinsic_resolve(name) {
        return fvm_intrinsic_call(ctx, id, args);
    }
    if let Some(pos) = name.find("::") {
        let bare = &name[pos + 2..];
        if !bare.is_empty() {
            if let Some(id) = fvm_intrinsic_resolve(bare) {
                return fvm_intrinsic_call(ctx, id, args);
            }
        }
    }
    FvmVal::nil()
}
