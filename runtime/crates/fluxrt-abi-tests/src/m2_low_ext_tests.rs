#[cfg(test)]
mod m2_low_ext_tests {
    use fluxrt::collections::list::{flux_list_build, flux_list_push_tagged};
    use fluxrt::ffi_alloc::free;
    use fluxrt::low_ext::*;
    use std::ffi::{c_char, c_void, CStr, CString};
    use std::thread;

    extern "C" fn helper_add2(a: i64, b: i64) -> i64 {
        a * 10 + b
    }

    extern "C" fn helper_add6(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64) -> i64 {
        a + b + c + d + e + f
    }

    #[test]
    fn raw_memory_typed_load_store_aligned_and_cstr() {
        unsafe {
            let p = flux_low_raw_alloc_zeroed(64);
            assert_ne!(p, 0);
            flux_low_raw_store_i32(p, -123456);
            flux_low_raw_store_u16(p + 8, 0xBEEF);
            flux_low_raw_store_f64(p + 16, 3.25);
            flux_low_raw_store_f32(p + 24, 1.5);
            assert_eq!(flux_low_raw_load_i32(p), -123456);
            assert_eq!(flux_low_raw_load_u16(p + 8), 0xBEEF);
            assert_eq!(flux_low_raw_load_f64(p + 16), 3.25);
            assert_eq!(flux_low_raw_load_f32(p + 24), 1.5);

            let p2 = flux_low_raw_realloc(p, 128);
            assert_ne!(p2, 0);
            assert_eq!(flux_low_raw_load_i32(p2), -123456);
            assert_eq!(flux_low_raw_free(p2), 1);

            let aligned = flux_low_raw_alloc_aligned(128, 64);
            assert_ne!(aligned, 0);
            assert_eq!(aligned % 64, 0);
            flux_low_raw_memset(aligned, 0x2A, 16);
            assert_eq!(flux_low_raw_load_u8(aligned + 7), 0x2A);
            assert_eq!(flux_low_raw_free(aligned), 1);

            let msg = CString::new("TheFlux Raw CStr").unwrap();
            let cbuf = flux_low_raw_alloc_cstr(msg.as_ptr());
            assert_ne!(cbuf, 0);
            let read_back = flux_low_raw_read_cstr(cbuf);
            assert_eq!(
                CStr::from_ptr(read_back).to_string_lossy(),
                "TheFlux Raw CStr"
            );
            free(read_back as *mut c_void);
            assert_eq!(flux_low_raw_free(cbuf), 1);

            assert_eq!(
                flux_low_raw_call2(helper_add2 as *const () as usize as i64, 4, 7),
                47
            );
            assert_eq!(
                flux_low_raw_call6(helper_add6 as *const () as usize as i64, 1, 2, 3, 4, 5, 6),
                21
            );
        }
    }

    #[test]
    fn atomics_and_per_thread_tls() {
        unsafe {
            let p = flux_low_raw_alloc_aligned(16, 8);
            assert_ne!(p, 0);
            assert_eq!(flux_low_atomic_store_i64(p, 100), 1);
            assert_eq!(flux_low_atomic_load_i64(p), 100);
            assert_eq!(flux_low_atomic_fetch_add_i64(p, 25), 100);
            assert_eq!(flux_low_atomic_load_i64(p), 125);
            assert_eq!(flux_low_atomic_cas_i64(p, 125, 200), 1);
            assert_eq!(flux_low_atomic_cas_i64(p, 125, 300), 0);
            assert_eq!(flux_low_atomic_load_i64(p), 200);
            assert_eq!(flux_low_atomic_fence_seq_cst(), 1);
            assert_eq!(flux_low_raw_free(p), 1);

            flux_low_tls_set_i64(7, 111);
            let buf_main = flux_low_tls_buffer_ptr(3, 32);
            assert_ne!(buf_main, 0);
            flux_low_raw_store_i64(buf_main, 999);

            let child = thread::spawn(|| {
                assert_eq!(flux_low_tls_get_i64(7), 0);
                flux_low_tls_set_i64(7, 222);
                let buf_child = flux_low_tls_buffer_ptr(3, 32);
                assert_eq!(flux_low_raw_load_i64(buf_child), 0);
                flux_low_tls_get_i64(7)
            });
            assert_eq!(child.join().unwrap(), 222);
            assert_eq!(flux_low_tls_get_i64(7), 111);
            assert_eq!(flux_low_raw_load_i64(buf_main), 999);
        }
    }

    #[test]
    fn cpu_intrinsics_and_real_extern_call() {
        unsafe {
            let os_p = flux_low_cpu_target_os();
            let arch_p = flux_low_cpu_target_arch();
            let os_s = CStr::from_ptr(os_p).to_string_lossy().into_owned();
            let arch_s = CStr::from_ptr(arch_p).to_string_lossy().into_owned();
            free(os_p as *mut c_void);
            free(arch_p as *mut c_void);
            assert!(!os_s.is_empty());
            assert!(!arch_s.is_empty());

            assert!((flux_low_cpu_fma_f64(2.5, 4.0, 1.5) - 11.5).abs() < 1e-12);
            assert!((flux_low_cpu_sqrt_f64(81.0) - 9.0).abs() < 1e-12);
            assert_eq!(flux_low_cpu_pause(), 1);

            #[cfg(target_arch = "x86_64")]
            {
                let regs = flux_low_raw_alloc_zeroed(16);
                assert_eq!(flux_low_cpu_cpuid(0, 0, regs), 1);
                assert!(flux_low_cpu_cpuid_reg(0, 0, 0) > 0);
                assert!(flux_low_cpu_rdtsc() != 0);
                let _ = flux_low_cpu_xgetbv(0);
                flux_low_raw_free(regs);
            }

            // Real dynamic libc call: strlen("TheFlux") == 7
            let lib_c = CString::new("libc").unwrap();
            let sym_strlen = CString::new("strlen").unwrap();
            let rk_i64 = CString::new("int64").unwrap();
            let lst = flux_list_build(0, 4);
            let s_arg = CString::new("s:TheFlux").unwrap();
            flux_list_push_tagged(lst, 4, s_arg.as_ptr() as usize as i64);
            let res_p = flux_low_extern_invoke_tagged(
                lib_c.as_ptr(),
                sym_strlen.as_ptr(),
                rk_i64.as_ptr(),
                lst,
            );
            let res_s = CStr::from_ptr(res_p as *const c_char).to_string_lossy().into_owned();
            free(res_p as *mut c_void);
            assert_eq!(res_s, "ok:i:7");

            // Real Win32 / POSIX call check
            #[cfg(windows)]
            {
                let k32 = CString::new("kernel32.dll").unwrap();
                let sym = CString::new("GetCurrentProcessId").unwrap();
                let rk_u32 = CString::new("uint32").unwrap();
                let empty_lst = flux_list_build(0, 4);
                let pid_p = flux_low_extern_invoke_tagged(
                    k32.as_ptr(),
                    sym.as_ptr(),
                    rk_u32.as_ptr(),
                    empty_lst,
                );
                let pid_s = CStr::from_ptr(pid_p as *const c_char).to_string_lossy().into_owned();
                free(pid_p as *mut c_void);
                let pid_val: i64 = pid_s.strip_prefix("ok:i:").unwrap().parse().unwrap();
                assert!(pid_val > 0);
            }
        }
    }
}
