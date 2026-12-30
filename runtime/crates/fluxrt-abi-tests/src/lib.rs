#[cfg(test)]
mod m2_low_ext_tests;

#[cfg(test)]
mod phase1_abi_tests {
    use fluxrt::collections::list::*;
    use fluxrt::collections::map::*;
    use fluxrt::collections::set::*;
    use fluxrt::collections::tensor::*;
    use fluxrt::core::complex::*;
    use fluxrt::core::value::*;
    use fluxrt::ffi_alloc::{free, malloc, FluxSimdList, FluxTypeTag};
    use fluxrt::mem::arc::*;
    use fluxrt::mem::arena::*;
    use fluxrt::mem::probe::*;
    use fluxrt::strings::*;
    use std::ffi::{c_char, c_void, CStr, CString};

    unsafe fn cstr(p: *const c_char) -> String {
        assert!(!p.is_null());
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }

    unsafe fn cstr_bytes(p: *const c_char) -> Vec<u8> {
        assert!(!p.is_null());
        CStr::from_ptr(p).to_bytes().to_vec()
    }

    #[test]
    fn list_1_based_grow_and_trusted_accessors() {
        unsafe {
            let lst = flux_list_build(0, 2);
            assert!(!lst.is_null());
            assert_eq!(flux_collection_len(lst), 0);
            for i in 1..=1024 {
                flux_list_set_tagged(lst, i, 2, i * 10);
            }
            assert_eq!(flux_collection_len(lst), 1024);
            assert_eq!(flux_list_len_fast(lst), 1024);
            for i in 1..=1024 {
                assert_eq!(flux_list_get_val(lst, i), i * 10);
                assert_eq!(flux_list_get_val_fast(lst, i), i * 10);
            }
            assert_eq!(flux_list_get_val(lst, 2000), 0);

            let tl = flux_list_build(16, 2);
            for i in 1..=16 {
                flux_list_set_i64_trusted(tl, i, i * 3);
            }
            for i in 1..=16 {
                assert_eq!(flux_list_get_i64_trusted(tl, i), i * 3);
            }
            assert_eq!(flux_list_get_i64_trusted(tl, 99), 0);
        }
    }

    #[test]
    fn map_set_get_rehash_keys_and_list_to_map() {
        unsafe {
            let m = flux_map_build(4);
            assert!(!m.is_null());
            assert_eq!(flux_collection_len(m), 0);
            for i in 0..64 {
                let k = CString::new(format!("key_{}", i)).unwrap();
                flux_map_set(m, k.as_ptr(), 2, i + 100);
            }
            assert_eq!(flux_collection_len(m), 64);
            for i in 0..64 {
                let k = CString::new(format!("key_{}", i)).unwrap();
                assert!(flux_map_contains_key(m, k.as_ptr()));
                assert_eq!(flux_map_get(m, k.as_ptr()), i + 100);
            }
            let missing = CString::new("missing_key").unwrap();
            assert!(!flux_map_contains_key(m, missing.as_ptr()));
            assert_eq!(cstr(flux_map_key_at(m, 1)), "key_0");

            let keys_lst = flux_map_keys(m);
            assert_eq!(flux_collection_len(keys_lst), 64);
            let k1 = flux_list_get_val(keys_lst, 1) as usize as *const c_char;
            assert_eq!(cstr(k1), "key_0");

            let pairs = flux_list_build(0, 5);
            let pair1 = flux_list_build(0, 2);
            let alpha = b"alpha\0".as_ptr() as usize as i64;
            flux_list_set_tagged(pair1, 1, 4, alpha);
            flux_list_set_tagged(pair1, 2, 2, 42);
            flux_list_set_tagged(pairs, 1, 5, pair1 as usize as i64);
            let m2 = flux_list_to_map(pairs);
            let kalpha = CString::new("alpha").unwrap();
            assert!(flux_map_contains_key(m2, kalpha.as_ptr()));
            assert_eq!(flux_map_get(m2, kalpha.as_ptr()), 42);
        }
    }

    #[test]
    fn heap_set_and_safety_guard() {
        unsafe {
            let s = flux_set_create(4);
            assert!(!s.is_null());
            for i in 0..32 {
                let k = CString::new(format!("item_{}", i)).unwrap();
                flux_set_add(s, k.as_ptr());
            }
            assert_eq!(flux_set_len(s), 32);
            assert!(flux_set_has(s, b"item_0\0".as_ptr() as *const c_char));
            assert!(flux_set_has(s, b"item_31\0".as_ptr() as *const c_char));
            assert!(!flux_set_has(s, b"item_99\0".as_ptr() as *const c_char));
            flux_set_free(s);

            // Guard: flux_set_free ignores non-FluxSetObj
            let lst = flux_list_build(4, 2);
            flux_set_free(lst as *mut FluxSet);
            assert_eq!(flux_collection_len(lst), 4);
        }
    }

    #[test]
    fn utf8_slicing_cursor_and_stray_bytes() {
        unsafe {
            let ascii = b"hello world\0".as_ptr() as *const c_char;
            assert_eq!(flux_collection_len(ascii as *const c_void), 11);
            assert_eq!(flux_str_char_len(ascii), 11);
            assert_eq!(cstr(flux_str_slice(ascii, 1, 5)), "hello");
            assert_eq!(cstr(flux_str_slice(ascii, 0, 0)), "");
            assert_eq!(cstr(flux_str_slice(ascii, 5, 2)), "");
            assert_eq!(cstr(flux_str_slice(ascii, 0, 5)), "hello");
            assert_eq!(cstr(flux_str_slice(ascii, 7, 0)), "world");
            assert_eq!(cstr(flux_str_slice(ascii, 7, 99)), "world");

            let utf8 = b"Mod\xC3\xBCl\0".as_ptr() as *const c_char;
            assert_eq!(flux_str_len(utf8), 6);
            assert_eq!(flux_collection_len(utf8 as *const c_void), 6);
            assert_eq!(flux_str_char_len(utf8), 5);
            assert_eq!(cstr_bytes(flux_str_slice(utf8, 4, 4)), b"\xC3\xBC");
            assert_eq!(cstr_bytes(flux_str_slice(utf8, 4, 5)), b"\xC3\xBCl");
            assert_eq!(cstr_bytes(flux_str_slice(utf8, 6, 9)), b"");

            // Stray UTF-8 continuation bytes after ASCII prefix
            let bad = b"(@a \x80)\0".as_ptr() as *const c_char;
            assert_eq!(cstr_bytes(flux_str_slice(bad, 1, 3)), b"(@a");
            assert_eq!(cstr_bytes(flux_str_slice(bad, 4, 4)), b" \x80");
            assert_eq!(cstr_bytes(flux_str_slice(bad, 5, 5)), b")");

            let lead = b"(@a \xC0)\0".as_ptr() as *const c_char;
            assert_eq!(cstr_bytes(flux_str_slice(lead, 4, 4)), b" ");
            assert_eq!(cstr_bytes(flux_str_slice(lead, 5, 5)), b"\xC0");

            // Long heap buffer > 64 bytes
            let hp = malloc(128) as *mut u8;
            assert!(!hp.is_null());
            std::ptr::write_bytes(hp, b'A', 100);
            *hp.add(100) = 0;
            #[cfg(windows)]
            assert!(!flux_is_immortal_ptr(hp as *const c_void, 1));
            assert_eq!(flux_str_char_len(hp as *const c_char), 100);
            assert_eq!(cstr(flux_str_slice(hp as *const c_char, 70, 74)), "AAAAA");
            free(hp as *mut c_void);

            // Immortal long arena string
            let imm = flux_tls_str_alloc(128) as *mut u8;
            std::ptr::write_bytes(imm, b'B', 90);
            *imm.add(90) = 0;
            assert!(flux_is_immortal_ptr(imm as *const c_void, 1));
            assert_eq!(flux_str_char_len(imm as *const c_char), 90);
            assert_eq!(cstr(flux_str_slice(imm as *const c_char, 70, 74)), "BBBBB");
        }
    }

    #[test]
    fn memory_probe_tag_ring_complex_arc_tensor() {
        unsafe {
            assert!(!flux_is_readable_ptr(std::ptr::null(), 1));
            assert!(!flux_is_readable_ptr(42usize as *const c_void, 1));
            let lst = flux_list_build(2, 2);
            assert!(flux_is_readable_ptr(lst, std::mem::size_of::<FluxSimdList>()));

            let fd: f64 = 3.141592653589793;
            let fbits = fd.to_bits() as i64;
            flux_set_last_tag(3, fbits);
            assert_eq!(flux_get_last_tag(fbits), 3);
            assert_eq!(flux_infer_tag(0, fbits), 3);
            flux_set_last_tag(2, fbits);
            assert_eq!(flux_get_last_tag(fbits), 2);
            flux_set_last_tag(1, 1);
            assert_eq!(flux_infer_tag(0, 1), 1);

            // Float formatting parity
            let fs = flux_float_to_str(42.0);
            assert_eq!(cstr(fs), "42.0");
            free(fs as *mut c_void);
            let fneg = flux_float_to_str(-0.0);
            assert_eq!(cstr(fneg), "-0.0");
            free(fneg as *mut c_void);

            // Complex operations
            let ca = flux_complex_create(3.0, 4.0);
            let cb = flux_complex_from_str(b"1.0 - 2.0i\0".as_ptr() as *const c_char);
            let cd = flux_complex_from_str(b"2+3i\0".as_ptr() as *const c_char);
            assert_eq!(flux_complex_get_real(cd), 2.0);
            assert_eq!(flux_complex_get_imag(cd), 3.0);
            let ce = flux_complex_from_str(b"-2.5-i\0".as_ptr() as *const c_char);
            assert_eq!(flux_complex_get_real(ce), -2.5);
            assert_eq!(flux_complex_get_imag(ce), -1.0);
            let cf = flux_complex_from_str(b"1e-5+2.5i\0".as_ptr() as *const c_char);
            assert!((flux_complex_get_real(cf) - 1e-5).abs() < 1e-12);
            assert_eq!(flux_complex_get_imag(cf), 2.5);
            free(cd as *mut c_void);
            free(ce as *mut c_void);
            free(cf as *mut c_void);
            let cc = flux_complex_add(ca, cb);
            assert_eq!(flux_complex_get_real(cc), 4.0);
            assert_eq!(flux_complex_get_imag(cc), 2.0);
            let cs = flux_complex_to_str(cc);
            assert_eq!(cstr(cs), "4.0 + 2.0i");
            free(cs as *mut c_void);
            free(ca as *mut c_void);
            free(cb as *mut c_void);
            free(cc as *mut c_void);

            // ARC
            let ap = flux_arc_alloc(16, FluxTypeTag::Struct, None);
            assert!(!ap.is_null());
            flux_arc_retain(ap);
            flux_arc_release(ap);
            flux_arc_release(ap);

            // Tensor 2x3
            let shape = [2i64, 3i64];
            let t = flux_tensor_create(shape.as_ptr(), 2);
            let idx = [1i64, 2i64];
            flux_tensor_set(t, idx.as_ptr(), 9.5);
            assert_eq!(flux_tensor_get(t, idx.as_ptr()), 9.5);
            flux_tensor_free(t);

            // Special float casts
            assert_eq!(flux_cast_special_float(1.0, 5), 1.0);
            assert_eq!(flux_cast_special_float(3.5, 6), 3.5);
        }
    }

    #[test]
    fn phase2_io_sys_time_and_hw_gpu_vram() {
        use fluxrt::io::dir::*;
        use fluxrt::io::file::*;
        use fluxrt::sys::hw_probe::*;
        use fluxrt::sys::process::*;
        use fluxrt::sys::time::*;

        unsafe {
            // Path helpers
            let b = flux_std_io_path_base_name(b"a/b/file.flux\0".as_ptr() as *const c_char);
            assert_eq!(cstr(b), "file.flux");
            free(b as *mut c_void);
            let d = flux_std_io_path_dir_name(b"a/b/file.flux\0".as_ptr() as *const c_char);
            assert_eq!(cstr(d), "a/b");
            free(d as *mut c_void);
            let e = flux_std_io_path_extension(b"a/b/file.flux\0".as_ptr() as *const c_char);
            assert_eq!(cstr(e), "flux");
            free(e as *mut c_void);
            let j = flux_std_io_path_join(
                b"dir\\\0".as_ptr() as *const c_char,
                b"/sub.txt\0".as_ptr() as *const c_char,
            );
            assert_eq!(cstr(j), "dir/sub.txt");
            free(j as *mut c_void);

            // DateTime parse / iso / normalize pointer identity / format
            let ns = flux_std_datetime_parse_iso(b"2026-08-29T12:34:56.123456789Z\0".as_ptr() as *const c_char);
            assert_eq!(flux_std_datetime_year(ns), 2026);
            assert_eq!(flux_std_datetime_month(ns), 8);
            assert_eq!(flux_std_datetime_day(ns), 29);
            assert_eq!(flux_std_datetime_hour(ns), 12);
            assert_eq!(flux_std_datetime_minute(ns), 34);
            assert_eq!(flux_std_datetime_second(ns), 56);
            let m1 = flux_std_datetime_monotonic_now();
            let m2 = flux_std_datetime_monotonic_now();
            assert!(m1 > 0 && m2 >= m1, "monotonic m1={} m2={}", m1, m2);
            assert!(flux_std_datetime_monotonic_elapsed(m1) >= 0);
            let iso = flux_std_datetime_to_iso(ns);
            assert_eq!(cstr(iso), "2026-08-29T12:34:56.123456789Z");
            free(iso as *mut c_void);
            let plain = b"not_a_date\0".as_ptr() as *const c_char;
            assert_eq!(flux_std_datetime_normalize(plain) as *const c_char, plain);
            let fmt = flux_std_datetime_format(ns, b"%Y/%m/%d %H:%M\0".as_ptr() as *const c_char);
            assert_eq!(cstr(fmt), "2026/08/29 12:34");
            free(fmt as *mut c_void);

            // OS & Process
            assert!(flux_std_os_cpu_count() >= 1);
            assert!(flux_std_os_get_pid() > 0);
            assert!(flux_std_os_memory_total() > 0);
            #[cfg(windows)]
            {
                let qcmd = b"\"cmd.exe\" /c \"echo flux_exec_ok\"\0".as_ptr() as *const c_char;
                assert_eq!(flux_std_os_exec(qcmd), 0);
                let qout = flux_std_os_exec_output(qcmd);
                assert_eq!(cstr(qout), "flux_exec_ok");
                free(qout as *mut c_void);
            }

            // Hardware & GPU VRAM probe (live Windows DXGI / Linux NVML+DRM)
            let os = flux_std_hw_os_info();
            let os_s = cstr(os);
            assert!(os_s.contains("Sistema="), "os={}", os_s);
            free(os as *mut c_void);

            let cpu = flux_std_hw_cpu_info();
            let cpu_s = cstr(cpu);
            assert!(cpu_s.contains("Vendor=") && cpu_s.contains("ISA=["), "cpu={}", cpu_s);
            free(cpu as *mut c_void);

            let gpu = flux_std_hw_gpu_devices();
            let gpu_s = cstr(gpu);
            assert!(!gpu_s.is_empty() && gpu_s != "None", "gpu={}", gpu_s);
            #[cfg(windows)]
            assert!(gpu_s.contains("VRAM="), "Expected DXGI VRAM in Windows GPU output: {}", gpu_s);
            free(gpu as *mut c_void);

            let opt_p = flux_std_hw_opt_flags(b"portable\0".as_ptr() as *const c_char);
            let opt_n = flux_std_hw_opt_flags(b"native\0".as_ptr() as *const c_char);
            assert!(cstr(opt_p).contains("-O2"));
            assert!(cstr(opt_n).contains("-O3"));
            free(opt_p as *mut c_void);
            free(opt_n as *mut c_void);

            // Read file returns immortal arena pointer
            let rf = flux_std_io_read_file(b"../../Cargo.toml\0".as_ptr() as *const c_char);
            assert!(!rf.is_null());
            assert!(flux_is_immortal_ptr(rf as *const c_void, 1));
        }
    }
}

#[cfg(test)]
mod phase3_intrinsics_abi_tests {
    use fluxrt::collections::list::{flux_list_build, flux_list_get_val, flux_list_set_tagged};
    use fluxrt::collections::map::{flux_map_build, flux_map_get, flux_map_set};
    use fluxrt::ffi_alloc::free;
    use fluxrt::intrinsics::archive::*;
    use fluxrt::intrinsics::char_str::*;
    use fluxrt::intrinsics::compress::*;
    use fluxrt::intrinsics::db::*;
    use fluxrt::intrinsics::dsl::*;
    use fluxrt::intrinsics::filesig::*;
    use fluxrt::intrinsics::math::*;
    use fluxrt::intrinsics::net::*;
    use fluxrt::intrinsics::runtime::*;
    use std::ffi::{c_char, c_void, CStr, CString};

    unsafe fn cstr(p: *const c_char) -> String {
        assert!(!p.is_null());
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }

    #[test]
    fn char_string_and_runtime_intrinsics() {
        unsafe {
            assert_eq!(flux_std_char_is_digit(b'7' as i64), 1);
            assert_eq!(flux_std_char_is_digit(b'a' as i64), 0);
            assert_eq!(flux_std_char_is_alpha(b'Z' as i64), 1);
            assert_eq!(flux_std_char_is_alphanumeric(b'9' as i64), 1);
            assert_eq!(flux_std_char_is_whitespace(b'\n' as i64), 1);
            assert_eq!(flux_std_char_to_lower(b'A' as i64), b'a' as i64);
            assert_eq!(flux_std_char_to_upper(b'm' as i64), b'M' as i64);
            assert_eq!(flux_std_char_to_int(b'5' as i64), 5);
            assert_eq!(flux_std_char_from_int(5), b'5' as i64);
            assert_eq!(flux_std_char_from_int(65), 0);

            let lo = flux_std_string_to_lower(b"TheFlux\0".as_ptr() as *const c_char);
            let up = flux_std_string_to_upper(b"TheFlux\0".as_ptr() as *const c_char);
            assert_eq!(cstr(lo), "theflux");
            assert_eq!(cstr(up), "THEFLUX");
            free(lo as *mut c_void);
            free(up as *mut c_void);

            assert_eq!(
                flux_std_string_starts_with(
                    b"flux_lang\0".as_ptr() as *const c_char,
                    b"flux\0".as_ptr() as *const c_char
                ),
                1
            );
            assert_eq!(
                flux_std_string_ends_with(
                    b"flux_lang\0".as_ptr() as *const c_char,
                    b"lang\0".as_ptr() as *const c_char
                ),
                1
            );
            assert_eq!(
                flux_std_string_contains(
                    b"flux_lang\0".as_ptr() as *const c_char,
                    b"_la\0".as_ptr() as *const c_char
                ),
                1
            );
            let h = flux_std_crypto_hash_dummy(b"x\0".as_ptr() as *const c_char);
            assert_eq!(cstr(h), "");
            free(h as *mut c_void);

            assert_eq!(cstr(flux_std_runtime_backend()), "llvm");
            assert_eq!(cstr(flux_std_runtime_compiler_version()), "1.2.0");
            assert!(!cstr(flux_std_runtime_executable_path()).is_empty());
            assert!(flux_std_runtime_allocated_memory() > 0);
            let x = 42i64;
            assert_eq!(
                flux_std_runtime_pointer_of((&x as *const i64) as *mut c_void),
                (&x as *const i64) as usize as i64
            );
        }
    }

    #[test]
    fn simd_math_and_matrix_intrinsics() {
        unsafe {
            let a = flux_list_build(3, 3);
            let b = flux_list_build(3, 3);
            let vals_a = [1.0f64, 2.0, 5.0];
            let vals_b = [10.0f64, 4.0, 2.0];
            for i in 0..3 {
                flux_list_set_tagged(a, (i + 1) as i64, 3, vals_a[i].to_bits() as i64);
                flux_list_set_tagged(b, (i + 1) as i64, 3, vals_b[i].to_bits() as i64);
            }
            let sum_vec = flux_std_simd_vector_binop(a, b, 0, 0);
            assert!((f64::from_bits(flux_list_get_val(sum_vec, 1) as u64) - 11.0).abs() < 1e-9);
            assert!((f64::from_bits(flux_list_get_val(sum_vec, 3) as u64) - 7.0).abs() < 1e-9);

            assert!((flux_std_simd_dot_product(a, b, 0) - 28.0).abs() < 1e-9);
            assert!((flux_std_simd_vector_sum(a, 0) - 8.0).abs() < 1e-9);

            let clamped = flux_std_simd_vector_clamp(a, 2.0, 4.0, 0);
            assert!((f64::from_bits(flux_list_get_val(clamped, 1) as u64) - 2.0).abs() < 1e-9);
            assert!((f64::from_bits(flux_list_get_val(clamped, 3) as u64) - 4.0).abs() < 1e-9);

            let mask = flux_list_build(3, 1);
            flux_list_set_tagged(mask, 1, 1, 1);
            flux_list_set_tagged(mask, 2, 1, 0);
            flux_list_set_tagged(mask, 3, 1, 1);
            let sel = flux_std_simd_select(mask, a, b, 0);
            assert!((f64::from_bits(flux_list_get_val(sel, 1) as u64) - 1.0).abs() < 1e-9);
            assert!((f64::from_bits(flux_list_get_val(sel, 2) as u64) - 4.0).abs() < 1e-9);
            assert!((f64::from_bits(flux_list_get_val(sel, 3) as u64) - 5.0).abs() < 1e-9);

            // 2x2 * 2x2 matrix multiplication
            let s22 = flux_list_build(2, 2);
            flux_list_set_tagged(s22, 1, 2, 2);
            flux_list_set_tagged(s22, 2, 2, 2);
            let dl = flux_list_build(4, 3);
            let dr = flux_list_build(4, 3);
            for (i, v) in [1.0f64, 2.0, 3.0, 4.0].iter().enumerate() {
                flux_list_set_tagged(dl, (i + 1) as i64, 3, v.to_bits() as i64);
            }
            for (i, v) in [5.0f64, 6.0, 7.0, 8.0].iter().enumerate() {
                flux_list_set_tagged(dr, (i + 1) as i64, 3, v.to_bits() as i64);
            }
            let ml = flux_map_build(0);
            flux_map_set(ml, b"shape\0".as_ptr() as *const c_char, 5, s22 as usize as i64);
            flux_map_set(ml, b"data\0".as_ptr() as *const c_char, 5, dl as usize as i64);
            let mr = flux_map_build(0);
            flux_map_set(mr, b"shape\0".as_ptr() as *const c_char, 5, s22 as usize as i64);
            flux_map_set(mr, b"data\0".as_ptr() as *const c_char, 5, dr as usize as i64);

            let out_m = flux_std_simd_matrix_mul_2d(ml, mr, 0);
            let out_d = flux_map_get(out_m, b"data\0".as_ptr() as *const c_char) as usize as *mut c_void;
            // [1*5+2*7=19, 1*6+2*8=22, 3*5+4*7=43, 3*6+4*8=50]
            assert!((f64::from_bits(flux_list_get_val(out_d, 1) as u64) - 19.0).abs() < 1e-9);
            assert!((f64::from_bits(flux_list_get_val(out_d, 2) as u64) - 22.0).abs() < 1e-9);
            assert!((f64::from_bits(flux_list_get_val(out_d, 3) as u64) - 43.0).abs() < 1e-9);
            assert!((f64::from_bits(flux_list_get_val(out_d, 4) as u64) - 50.0).abs() < 1e-9);
        }
    }

    #[test]
    fn compress_archive_and_filesig_crypto() {
        unsafe {
            let cz = flux_std_compress_zstd_level(b"hello_flux\0".as_ptr() as *const c_char, 3);
            assert_eq!(cstr(cz), "hello_flux");
            free(cz as *mut c_void);
            assert_eq!(flux_std_compress_is_format_supported(b"zstd\0".as_ptr() as *const c_char), 1);

            let fmt = flux_std_archive_detect_format(b"pkg.tar.gz\0".as_ptr() as *const c_char);
            assert_eq!(cstr(fmt), "tar.gz");
            free(fmt as *mut c_void);
            let lst = flux_std_archive_list_files_simple(b"test.zip\0".as_ptr() as *const c_char);
            assert!(!lst.is_null());

            // Real RFC / IEEE crypto & signature checks on temp files
            let tmp_dir = std::env::temp_dir();
            let abc_path = tmp_dir.join("flux_phase3_abc.txt");
            let crc_path = tmp_dir.join("flux_phase3_crc.txt");
            let pdf_path = tmp_dir.join("flux_phase3_hdr.bin");
            std::fs::write(&abc_path, b"abc").unwrap();
            std::fs::write(&crc_path, b"123456789").unwrap();
            std::fs::write(&pdf_path, b"%PDF-1.7\n%\x00\x01").unwrap();

            let c_abc = CString::new(abc_path.to_str().unwrap()).unwrap();
            let c_crc = CString::new(crc_path.to_str().unwrap()).unwrap();
            let c_pdf = CString::new(pdf_path.to_str().unwrap()).unwrap();

            assert_eq!(flux_std_file_crc32(c_crc.as_ptr()), 0xcbf43926u32 as i64);

            let md5 = flux_std_file_md5(c_abc.as_ptr());
            assert_eq!(cstr(md5), "900150983cd24fb0d6963f7d28e17f72");
            free(md5 as *mut c_void);

            let sha1 = flux_std_file_sha1(c_abc.as_ptr());
            assert_eq!(cstr(sha1), "a9993e364706816aba3e25717850c26c9cd0d89d");
            free(sha1 as *mut c_void);

            let sha256 = flux_std_file_sha256(c_abc.as_ptr());
            assert_eq!(
                cstr(sha256),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            );
            free(sha256 as *mut c_void);

            // HMAC-SHA256("abc", key="key")
            let hsha = flux_std_file_hmac_sha256(c_abc.as_ptr(), b"key\0".as_ptr() as *const c_char);
            assert_eq!(cstr(hsha).len(), 64);
            free(hsha as *mut c_void);

            let hmd5 = flux_std_file_hmac_md5(c_abc.as_ptr(), b"key\0".as_ptr() as *const c_char);
            assert_eq!(cstr(hmd5).len(), 32);
            free(hmd5 as *mut c_void);

            let mag = flux_std_file_magic_bytes(c_pdf.as_ptr(), 4);
            assert_eq!(cstr(mag), "25504446");
            free(mag as *mut c_void);

            let dtyp = flux_std_file_detect_type(c_pdf.as_ptr());
            assert_eq!(cstr(dtyp), "pdf");
            free(dtyp as *mut c_void);
            assert_eq!(flux_std_file_is_binary(c_pdf.as_ptr()), 1);
            assert_eq!(flux_std_file_is_binary(c_abc.as_ptr()), 0);

            let _ = std::fs::remove_file(&abc_path);
            let _ = std::fs::remove_file(&crc_path);
            let _ = std::fs::remove_file(&pdf_path);
        }
    }

    #[test]
    fn net_url_ip_and_struct_field() {
        unsafe {
            let url = b"https://api.theflux.dev:8443/v1/run?a=1#top\0".as_ptr() as *const c_char;
            let scheme = flux_std_net_url_get_scheme(url);
            let host = flux_std_net_url_get_host(url);
            let path = flux_std_net_url_get_path(url);
            let query = flux_std_net_url_get_query(url);
            let frag = flux_std_net_url_get_fragment(url);
            assert_eq!(cstr(scheme), "https");
            assert_eq!(cstr(host), "api.theflux.dev");
            assert_eq!(flux_std_net_url_get_port(url), 8443);
            assert_eq!(cstr(path), "/v1/run");
            assert_eq!(cstr(query), "a=1");
            assert_eq!(cstr(frag), "top");
            for p in [scheme, host, path, query, frag] {
                free(p as *mut c_void);
            }

            let enc = flux_std_net_url_encode(b"a b+c\0".as_ptr() as *const c_char);
            assert_eq!(cstr(enc), "a%20b%2Bc");
            let dec = flux_std_net_url_decode(enc);
            assert_eq!(cstr(dec), "a b+c");
            free(enc as *mut c_void);
            free(dec as *mut c_void);

            let joined = flux_std_net_url_join(
                b"https://x.test/base/\0".as_ptr() as *const c_char,
                b"/sub\0".as_ptr() as *const c_char,
            );
            assert_eq!(cstr(joined), "https://x.test/base/sub");
            free(joined as *mut c_void);

            assert_eq!(flux_std_net_ip_is_v4(b"192.168.1.10\0".as_ptr() as *const c_char), 1);
            assert_eq!(flux_std_net_ip_is_private(b"192.168.1.10\0".as_ptr() as *const c_char), 1);
            assert_eq!(flux_std_net_ip_is_loopback(b"127.0.0.1\0".as_ptr() as *const c_char), 1);
            assert_eq!(flux_std_net_ip_is_v6(b"::1\0".as_ptr() as *const c_char), 1);

            let fld = flux_extract_struct_field(
                b"(.nome: \"Flux\", .nested: (.k: 1), .versao: 2)\0".as_ptr() as *const c_char,
                b"nested\0".as_ptr() as *const c_char,
            );
            assert_eq!(cstr(fld), "(.k: 1)");
            free(fld as *mut c_void);
        }
    }

    #[test]
    fn db_multi_engine_intrinsics() {
        unsafe {
            let h_sql = flux_std_db_sql_open(b":memory:\0".as_ptr() as *const c_char);
            assert_eq!(
                flux_std_db_sql_execute(
                    h_sql,
                    b"CREATE TABLE usuarios (id INT)\0".as_ptr() as *const c_char,
                    std::ptr::null_mut()
                ),
                1
            );
            assert_eq!(
                flux_std_db_sql_table_exists(h_sql, b"usuarios\0".as_ptr() as *const c_char),
                1
            );
            flux_std_db_sql_execute(
                h_sql,
                b"INSERT INTO usuarios VALUES (1)\0".as_ptr() as *const c_char,
                std::ptr::null_mut(),
            );
            assert_eq!(flux_std_db_sql_last_insert_id(h_sql), 1);
            assert_eq!(flux_std_db_sql_changes(h_sql), 1);

            let h_kv = flux_std_db_kv_open(
                b"mem\0".as_ptr() as *const c_char,
                b":memory:\0".as_ptr() as *const c_char,
            );
            flux_std_db_kv_put(
                h_kv,
                b"k1\0".as_ptr() as *const c_char,
                b"v1\0".as_ptr() as *const c_char,
            );
            assert_eq!(flux_std_db_kv_exists(h_kv, b"k1\0".as_ptr() as *const c_char), 1);
            let kvv = flux_std_db_kv_get(h_kv, b"k1\0".as_ptr() as *const c_char);
            assert_eq!(cstr(kvv), "v1");
            free(kvv as *mut c_void);
            assert_eq!(flux_std_db_kv_delete(h_kv, b"k1\0".as_ptr() as *const c_char), 1);
            assert_eq!(flux_std_db_kv_exists(h_kv, b"k1\0".as_ptr() as *const c_char), 0);

            let h_doc = flux_std_db_doc_open(b":memory:\0".as_ptr() as *const c_char);
            let did = flux_std_db_doc_store(
                h_doc,
                b"items\0".as_ptr() as *const c_char,
                flux_map_build(0),
            );
            assert_eq!(cstr(did), "doc1");
            assert_eq!(flux_std_db_doc_count(h_doc, b"items\0".as_ptr() as *const c_char), 1);
            assert_eq!(flux_std_db_doc_delete(h_doc, b"items\0".as_ptr() as *const c_char, did), 1);
            free(did as *mut c_void);

            let san = flux_std_db_sanitize_identifier(b"user-name; DROP!\0".as_ptr() as *const c_char);
            assert_eq!(cstr(san), "usernameDROP");
            free(san as *mut c_void);
            let esc = flux_std_db_escape_string(b"O'Reilly\0".as_ptr() as *const c_char);
            assert_eq!(cstr(esc), "O''Reilly");
            free(esc as *mut c_void);
        }
    }

    #[test]
    fn dsl_channels_and_threads() {
        unsafe {
            let lex = flux_std_dsl_create_lexer(std::ptr::null_mut());
            let toks = flux_std_dsl_tokenize(lex, b"total + 250\0".as_ptr() as *const c_char);
            assert!(!toks.is_null());
            let parser = flux_std_dsl_create_parser(lex, std::ptr::null_mut());
            assert_eq!(flux_std_dsl_is_valid_syntax(parser, b"10 + 20\0".as_ptr() as *const c_char), 1);
            assert_eq!(flux_std_dsl_is_valid_syntax(parser, b"10 + + 20\0".as_ptr() as *const c_char), 0);
            let ctx = flux_std_dsl_execute_inline(parser, b"10 + 20\0".as_ptr() as *const c_char, std::ptr::null_mut());
            assert_eq!(flux_map_get(ctx, b"resultado\0".as_ptr() as *const c_char), 30);

            // Channel send/recv/close
            let ch = flux_std_channel_create(4);
            let port = flux_map_get(ch, b"send\0".as_ptr() as *const c_char);
            let msg = CString::new("ping").unwrap();
            assert_eq!(flux_std_channel_try_send(port, msg.as_ptr() as *mut c_void), 1);
            assert_eq!(flux_std_channel_length(port), 1);
            let recv = flux_std_channel_recv(port) as *const c_char;
            assert_eq!(cstr(recv), "ping");
            assert_eq!(flux_std_channel_is_empty(port), 1);
            assert_eq!(flux_std_channel_close(port), 1);
            assert_eq!(flux_std_channel_is_closed(port), 1);

            // Mutex, Atomic & WaitGroup
            let mid = flux_std_thread_mutex_create();
            assert_eq!(flux_std_thread_mutex_lock(mid), 1);
            assert_eq!(flux_std_thread_mutex_try_lock(mid), 0);
            assert_eq!(flux_std_thread_mutex_unlock(mid), 1);
            assert_eq!(flux_std_thread_mutex_destroy(mid), 1);

            let aid = flux_std_thread_atomic_create(10);
            assert_eq!(flux_std_thread_atomic_add(aid, 5), 15);
            assert_eq!(flux_std_thread_atomic_cas(aid, 15, 99), 1);
            assert_eq!(flux_std_thread_atomic_get(aid), 99);
            assert_eq!(flux_std_thread_atomic_destroy(aid), 1);

            let wgid = flux_std_thread_wait_group_create();
            assert_eq!(flux_std_thread_wait_group_add(wgid, 2), 1);
            assert_eq!(flux_std_thread_wait_group_done(wgid), 1);
            assert_eq!(flux_std_thread_wait_group_done(wgid), 1);
            assert_eq!(flux_std_thread_wait_group_wait(wgid), 1);
            assert_eq!(flux_std_thread_wait_group_destroy(wgid), 1);
            assert!(flux_std_thread_hardware_concurrency() >= 1);
        }
    }
}

#[cfg(test)]
mod phase4_lowlevel_abi_tests {
    use fluxrt::collections::list::{flux_infer_tag, flux_val_to_str};
    use fluxrt::collections::map::{flux_map_build, flux_map_get, flux_map_set};
    use fluxrt::ffi_alloc::free;
    use fluxrt::low::*;
    use std::ffi::{c_char, c_void, CStr, CString};

    unsafe fn cstr_owned(p: *mut c_char) -> String {
        assert!(!p.is_null());
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        free(p as *mut c_void);
        s
    }

    #[test]
    fn mem_ops_real_ram_and_bounds_safety() {
        unsafe {
            assert_eq!(flux_low_mem_alloc(-1), 0);
            let h = flux_low_mem_alloc(32);
            assert!(h > 0);
            assert_eq!(flux_low_mem_ptr(h), h);

            // Real little-endian poke/peek at widths 1, 2, 4, 8
            assert_eq!(flux_low_mem_poke(h, 0, 1, 0x1AB), h);
            assert_eq!(flux_low_mem_peek(h, 0, 1), 0xAB);

            assert_eq!(flux_low_mem_poke(h, 2, 2, 0x1234), h);
            assert_eq!(flux_low_mem_peek(h, 2, 1), 0x34);
            assert_eq!(flux_low_mem_peek(h, 3, 1), 0x12);
            assert_eq!(flux_low_mem_peek(h, 2, 2), 0x1234);

            assert_eq!(flux_low_mem_poke(h, 4, 4, 0x1234_5678), h);
            assert_eq!(flux_low_mem_peek(h, 4, 4), 0x1234_5678);

            assert_eq!(flux_low_mem_poke(h, 8, 8, 0x0102_0304_0506_0708), h);
            assert_eq!(flux_low_mem_peek(h, 8, 8), 0x0102_0304_0506_0708);

            // Direct RAM pointer inspection proves zero simulation
            let raw_ptr = flux_low_mem_ptr(h) as *const u8;
            assert_eq!(*raw_ptr.add(0), 0xAB);
            assert_eq!(*raw_ptr.add(2), 0x34);
            assert_eq!(*raw_ptr.add(3), 0x12);

            // Overlapping mem_copy (memmove semantics) + mem_cmp + mem_set + mem_dump
            assert_eq!(flux_low_mem_set(h, 16, 0xAA, 4), h);
            assert_eq!(flux_low_mem_poke(h, 17, 1, 0xBB), h);
            assert_eq!(flux_low_mem_copy(h, 16, h, 18, 4), h);
            assert_eq!(cstr_owned(flux_low_mem_dump(h, 16, 6)), "AA BB AA BB AA AA");

            let h2 = flux_low_mem_alloc(16);
            assert!(h2 > 0);
            assert_eq!(flux_low_mem_copy(h, 16, h2, 0, 6), h2);
            assert_eq!(flux_low_mem_cmp(h, 16, h2, 0, 6), 0);
            assert_eq!(flux_low_mem_poke(h2, 1, 1, 0xBC), h2);
            assert_eq!(flux_low_mem_cmp(h, 16, h2, 0, 6), -1);
            assert_eq!(flux_low_mem_cmp(h2, 0, h, 16, 6), 1);

            // Out-of-bounds & invalid-handle safety
            assert_eq!(flux_low_mem_peek(h, 30, 4), 0);
            assert_eq!(flux_low_mem_peek(h, -1, 1), 0);
            assert_eq!(flux_low_mem_poke(h, 30, 4, 0xFF), h);
            assert_eq!(flux_low_mem_peek(12345, 0, 1), 0);
            assert_eq!(flux_low_mem_free(12345), 0);

            assert_eq!(flux_low_mem_free(h), 1);
            assert_eq!(flux_low_mem_free(h), 0); // double free blocked
            assert_eq!(flux_low_mem_ptr(h), 0);
            assert_eq!(flux_low_mem_free(h2), 1);

            // Regression: heap addresses holding zeroes or ASCII bytes must keep integer
            // identity when tagged with tag=2 in maps/tags (used by InterpBackend & data containers).
            let zmem = flux_low_mem_alloc(32);
            assert!(zmem > 0);
            let m = flux_map_build(4);
            let k = CString::new("val").unwrap();
            flux_map_set(m, k.as_ptr(), 2, zmem);
            let retrieved = flux_map_get(m, k.as_ptr());
            assert_eq!(retrieved, zmem);
            assert_eq!(flux_infer_tag(0, retrieved), 2);
            assert_eq!(cstr_owned(flux_val_to_str(retrieved)), zmem.to_string());

            assert_eq!(flux_low_mem_poke(zmem, 0, 4, 0x0043_4241), zmem); // "ABC\0"
            flux_map_set(m, k.as_ptr(), 2, zmem);
            let retrieved_ascii = flux_map_get(m, k.as_ptr());
            assert_eq!(flux_infer_tag(0, retrieved_ascii), 2);
            assert_eq!(cstr_owned(flux_val_to_str(retrieved_ascii)), zmem.to_string());
            assert_eq!(flux_low_mem_free(zmem), 1);
        }
    }

    #[test]
    fn buf_ops_real_realloc_and_hex() {
        unsafe {
            let b = flux_low_buf_new(4);
            assert!(b > 0);
            assert_eq!(flux_low_buf_cap(b), 4);
            assert_eq!(flux_low_buf_len(b), 0);

            assert_eq!(flux_low_buf_write(b, 1, 0xFF), b);
            assert_eq!(flux_low_buf_write(b, 2, 0x1234), b);
            assert_eq!(flux_low_buf_write(b, 4, 0x1234_5678), b); // triggers realloc
            assert!(flux_low_buf_cap(b) >= 7);
            assert_eq!(flux_low_buf_write(b, 8, 0x0102_0304_0506_0708), b);
            assert_eq!(flux_low_buf_len(b), 15);

            assert_eq!(
                cstr_owned(flux_low_buf_to_hex(b)),
                "FF3412785634120807060504030201"
            );
            assert_eq!(flux_low_buf_read(b, 0, 1), 0xFF);
            assert_eq!(flux_low_buf_read(b, 1, 2), 0x1234);
            assert_eq!(flux_low_buf_read(b, 3, 4), 0x1234_5678);
            assert_eq!(flux_low_buf_read(b, 7, 8), 0x0102_0304_0506_0708);
            assert_eq!(flux_low_buf_read(b, 14, 2), 0); // OOB

            let hx = CString::new("DEADBEEF").unwrap();
            let hb = flux_low_buf_from_hex(hx.as_ptr());
            assert!(hb > 0);
            assert_eq!(flux_low_buf_len(hb), 4);
            assert_eq!(flux_low_buf_read(hb, 0, 1), 0xDE);
            assert_eq!(flux_low_buf_read(hb, 1, 1), 0xAD);
            assert_eq!(flux_low_buf_read(hb, 2, 1), 0xBE);
            assert_eq!(flux_low_buf_read(hb, 3, 1), 0xEF);
            assert_eq!(cstr_owned(flux_low_buf_to_hex(hb)), "DEADBEEF");

            assert_eq!(flux_low_buf_free(b), 1);
            assert_eq!(flux_low_buf_free(b), 0);
            assert_eq!(flux_low_buf_free(hb), 1);
        }
    }

    #[test]
    fn endianness_and_real_os_dylib() {
        unsafe {
            assert_eq!(flux_low_is_little_endian(), 1);

            let missing = CString::new("nonexistent_flux_test_lib_12345.so").unwrap();
            assert_eq!(flux_low_dylib_open(missing.as_ptr()), 0);
            let err = cstr_owned(flux_low_dylib_last_error());
            assert!(!err.is_empty());

            #[cfg(windows)]
            {
                let lib = CString::new("kernel32.dll").unwrap();
                let sym_name = CString::new("GetCurrentProcessId").unwrap();
                let h = flux_low_dylib_open(lib.as_ptr());
                assert!(h > 0);
                let addr = flux_low_dylib_symbol(h, sym_name.as_ptr());
                assert!(addr > 0);
                let f: unsafe extern "system" fn() -> u32 = std::mem::transmute(addr as usize);
                let pid = f();
                assert_eq!(pid, std::process::id());
                assert_eq!(flux_low_dylib_close(h), 1);
                assert_eq!(flux_low_dylib_symbol(h, sym_name.as_ptr()), 0);
                assert_eq!(flux_low_dylib_close(h), 0);
            }

            #[cfg(not(windows))]
            {
                let lib = CString::new("libc.so.6").unwrap();
                let sym_name = CString::new("getpid").unwrap();
                let h = flux_low_dylib_open(lib.as_ptr());
                assert!(h > 0);
                let addr = flux_low_dylib_symbol(h, sym_name.as_ptr());
                assert!(addr > 0);
                let f: unsafe extern "C" fn() -> i32 = std::mem::transmute(addr as usize);
                let pid = f();
                assert_eq!(pid as u32, std::process::id());
                assert_eq!(flux_low_dylib_close(h), 1);
                assert_eq!(flux_low_dylib_symbol(h, sym_name.as_ptr()), 0);
                assert_eq!(flux_low_dylib_close(h), 0);
            }
        }
    }

    #[test]
    fn runtime_memory_queries_real_process_metrics() {
        use fluxrt::intrinsics::runtime::*;
        let alloc = flux_std_runtime_allocated_memory();
        let heap = flux_std_runtime_heap_size();
        assert!(alloc > 0 && alloc != 1_048_576, "alloc={}", alloc);
        assert!(heap > 0 && heap != 16_777_216, "heap={}", heap);
    }

    #[test]
    fn net_real_sockets_http_and_dns() {
        use fluxrt::intrinsics::net::*;
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let port = listener.local_addr().unwrap().port();
        assert_eq!(flux_std_net_port_is_available(port as i64), 0);

        let srv = std::thread::spawn(move || {
            for _ in 0..5 {
                if let Ok((mut conn, _)) = listener.accept() {
                    let mut buf = [0u8; 2048];
                    let n = conn.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    let resp = if req.starts_with("GET ") {
                        "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nConnection: close\r\n\r\nflux_ok_1"
                            .to_string()
                    } else if req.starts_with("POST ") {
                        let body_in = req.split("\r\n\r\n").nth(1).unwrap_or("");
                        let out = format!("posted:{}", body_in);
                        format!(
                            "HTTP/1.1 201 Created\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            out.len(),
                            out
                        )
                    } else if req.starts_with("PUT ") {
                        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n3\r\nput\r\n0\r\n\r\n"
                            .to_string()
                    } else if req.starts_with("DELETE ") {
                        "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            .to_string()
                    } else {
                        "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            .to_string()
                    };
                    let _ = conn.write_all(resp.as_bytes());
                }
            }
        });

        unsafe {
            extern "C" {
                fn free(ptr: *mut c_void);
            }
            let cstr = |p: *const c_char| -> String {
                if p.is_null() {
                    String::new()
                } else {
                    std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
                }
            };
            let h_loop = CString::new("127.0.0.1").unwrap();
            let h_name = CString::new("localhost").unwrap();
            assert_eq!(flux_std_net_tcp_ping(h_loop.as_ptr(), port as i64, 500), 1);

            let res_ip = flux_std_net_resolve_host(h_name.as_ptr());
            assert_eq!(cstr(res_ip), "127.0.0.1");
            free(res_ip as *mut c_void);

            let rev_host = flux_std_net_resolve_ip(h_loop.as_ptr());
            assert!(!cstr(rev_host).is_empty());
            free(rev_host as *mut c_void);

            let lip = flux_std_net_local_ip();
            assert!(!cstr(lip).is_empty());
            free(lip as *mut c_void);

            let bad_ip = CString::new("1:2:3").unwrap();
            assert_eq!(flux_std_net_ip_is_v6(bad_ip.as_ptr()), 0);
            let bad_host = CString::new("nonexistent.invalid").unwrap();
            assert_eq!(flux_std_net_ping(bad_host.as_ptr()), 0);
            let ping_local = flux_std_net_ping(h_name.as_ptr());
            assert!(ping_local == 0 || ping_local == 1);

            let base_url = CString::new(format!("http://127.0.0.1:{}/items?a=1", port)).unwrap();
            let body = flux_std_net_http_get(base_url.as_ptr());
            assert_eq!(cstr(body), "flux_ok_1");
            free(body as *mut c_void);

            let payload = CString::new("payload42").unwrap();
            let ct = CString::new("text/plain").unwrap();
            let p_resp = flux_std_net_http_post(base_url.as_ptr(), payload.as_ptr(), ct.as_ptr());
            assert_eq!(cstr(p_resp), "posted:payload42");
            free(p_resp as *mut c_void);

            let put_resp = flux_std_net_http_put(base_url.as_ptr(), payload.as_ptr(), ct.as_ptr());
            assert_eq!(cstr(put_resp), "put");
            free(put_resp as *mut c_void);

            let del_code = flux_std_net_http_delete(base_url.as_ptr());
            assert_eq!(del_code, 204);
        }
        srv.join().unwrap();
        assert_eq!(flux_std_net_port_is_available(port as i64), 1);
    }

    #[test]
    fn dsl_real_engine_lexer_parser_ast_exec_asm_sandbox() {
        use fluxrt::collections::list::{flux_list_build, flux_list_get_val, flux_list_len};
        use fluxrt::collections::map::{flux_map_build, flux_map_get, flux_map_set};
        use fluxrt::intrinsics::dsl::*;
        use fluxrt::ffi_alloc::FluxSimdList;
        use std::ffi::CStr;
        unsafe {
            let cstr = |p: *const c_char| -> String {
                if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
            };
            // 1. Pattern-driven Lexer + Parser + Error diagnostics
            let pats = flux_map_build(4);
            let k_num = CString::new("NUM").unwrap();
            let v_num = CString::new("[0-9]+").unwrap();
            let k_id = CString::new("ID").unwrap();
            let v_id = CString::new("[a-zA-Z_][a-zA-Z0-9_]*").unwrap();
            let k_add = CString::new("SOMA").unwrap();
            let v_add = CString::new("\\+").unwrap();
            flux_map_set(pats, k_num.as_ptr(), 4, fluxrt::ffi_alloc::c_malloc_str(v_num.to_str().unwrap()) as usize as i64);
            flux_map_set(pats, k_id.as_ptr(), 4, fluxrt::ffi_alloc::c_malloc_str(v_id.to_str().unwrap()) as usize as i64);
            flux_map_set(pats, k_add.as_ptr(), 4, fluxrt::ffi_alloc::c_malloc_str(v_add.to_str().unwrap()) as usize as i64);

            let lex = flux_std_dsl_create_lexer(pats);
            assert!(lex > 0);
            let tnames = flux_std_dsl_get_lexer_tokens(lex);
            assert_eq!(flux_list_len(tnames), 3);
            let first_name = cstr(flux_list_get_val(tnames, 1) as usize as *const c_char);
            assert_eq!(first_name, "NUM");

            let parser = flux_std_dsl_create_parser(lex, flux_map_build(0));
            assert_eq!(flux_std_dsl_is_valid_syntax(parser, b"(12 + 8) * 3\0".as_ptr() as *const c_char), 1);
            assert_eq!(flux_std_dsl_is_valid_syntax(parser, b"10 + + 20\0".as_ptr() as *const c_char), 0);
            let errs = flux_std_dsl_get_errors(parser, b"10 + + 20\0".as_ptr() as *const c_char);
            assert_eq!(flux_list_len(errs), 1);
            let fmt = flux_std_dsl_format_errors(errs, b"10 + + 20\0".as_ptr() as *const c_char);
            assert!(cstr(fmt).contains("Coluna 6") && cstr(fmt).contains("^"));

            // 2. AST constant folding: 6 * 7 -> 42 (not hardcoded 5!)
            let ast = flux_std_dsl_generate_ast(parser, b"6 * 7\0".as_ptr() as *const c_char);
            let folded = flux_std_dsl_transform_ast(ast, flux_map_build(0));
            let fnums = flux_std_dsl_find_ast_nodes(folded, b"NUM\0".as_ptr() as *const c_char);
            assert_eq!(flux_list_len(fnums), 1);
            let fnode = flux_list_get_val(fnums, 1) as usize as *mut c_void;
            assert_eq!(cstr(flux_map_get(fnode, b"valor\0".as_ptr() as *const c_char) as usize as *const c_char), "42");
            assert!(flux_std_dsl_compile(ast, b"vmbc\0".as_ptr() as *const c_char) > 0);

            // 3. Inline Calc, Rule, Logo & Gas limit enforcement
            let res_calc = flux_std_dsl_execute_inline(parser, b"(12 + 8) * 3 - 5\0".as_ptr() as *const c_char, flux_map_build(0));
            assert_eq!(flux_map_get(res_calc, b"resultado\0".as_ptr() as *const c_char), 55);

            let r_ctx_bad = flux_map_build(0);
            flux_map_set(r_ctx_bad, b"saldo\0".as_ptr() as *const c_char, 2, 500);
            let r_bad = flux_std_dsl_execute_inline(parser, b"se saldo > 1000 entao aprovar\0".as_ptr() as *const c_char, r_ctx_bad);
            assert_eq!(cstr(flux_map_get(r_bad, b"status\0".as_ptr() as *const c_char) as usize as *const c_char), "rejeitado");

            let r_ctx_ok = flux_map_build(0);
            flux_map_set(r_ctx_ok, b"saldo\0".as_ptr() as *const c_char, 2, 1500);
            let r_ok = flux_std_dsl_execute_inline(parser, b"se saldo > 1000 entao aprovar\0".as_ptr() as *const c_char, r_ctx_ok);
            assert_eq!(cstr(flux_map_get(r_ok, b"status\0".as_ptr() as *const c_char) as usize as *const c_char), "aprovado");

            let logo_out = flux_std_dsl_execute_inline(parser, b"FRENTE 15; GIRAR ESQUERDA; FRENTE 5\0".as_ptr() as *const c_char, flux_map_build(0));
            assert_eq!(flux_map_get(logo_out, b"x\0".as_ptr() as *const c_char), -5);
            assert_eq!(flux_map_get(logo_out, b"y\0".as_ptr() as *const c_char), 15);
            assert_eq!(cstr(flux_map_get(logo_out, b"direcao\0".as_ptr() as *const c_char) as usize as *const c_char), "OESTE");

            // Sandbox gas limit triggers on deep arithmetic
            assert_eq!(flux_std_dsl_set_instruction_limit(parser, 2), 1);
            let gas_out = flux_std_dsl_execute_inline(parser, b"1 + 2 + 3 + 4\0".as_ptr() as *const c_char, flux_map_build(0));
            assert_eq!(cstr(flux_map_get(gas_out, b"status\0".as_ptr() as *const c_char) as usize as *const c_char), "gas_limit_exceeded");
            flux_std_dsl_set_instruction_limit(parser, 100_000);

            // 4. Multi-arch Assembler / Disassembler & Register validator
            let eng = flux_std_dsl_get_asm_engine(b"x86_64\0".as_ptr() as *const c_char);
            let mc = flux_std_dsl_asm_assemble(eng, b"add rbx, rdx\nnop\nret\0".as_ptr() as *const c_char);
            assert_eq!(flux_list_len(mc), 5);
            let dis = flux_std_dsl_asm_disassemble(eng, mc);
            assert_eq!(cstr(dis), "add rbx, rdx\nnop\nret");

            let reg_list = flux_list_build(2, 4) as *mut FluxSimdList;
            let rr = (*reg_list).data_ptr as usize as *mut fluxrt::ffi_alloc::FluxSimdRow;
            let r0 = fluxrt::ffi_alloc::c_malloc_str("r15") as usize as i64;
            let r1 = fluxrt::ffi_alloc::c_malloc_str("bogus_reg") as usize as i64;
            (*rr.add(0)).tag = 4; (*rr.add(0)).val = r0; (*rr.add(0)).sval = r0;
            (*rr.add(1)).tag = 4; (*rr.add(1)).val = r1; (*rr.add(1)).sval = r1;
            assert_eq!(flux_std_dsl_asm_validate_registers(eng, reg_list as *mut c_void), 0);
        }
    }

    #[test]
    fn gfx_real_canvas_drawing_dimensions_and_html_export() {
        use fluxrt::intrinsics::gfx::*;
        unsafe {
            let html_path = std::env::temp_dir().join("flux_gfx_m37_test.html");
            let _ = std::fs::remove_file(&html_path);

            let title = CString::new("Flux M3.7 Test").unwrap();
            let win = flux_std_gfx_window_create(120, 80, title.as_ptr());
            assert!(win > 0);
            assert_eq!(flux_std_gfx_window_width(win), 120);
            assert_eq!(flux_std_gfx_window_height(win), 80);
            assert_eq!(flux_std_gfx_window_closed(win), 0);

            assert_eq!(flux_std_gfx_clear(win, 10, 20, 30), 1);
            assert_eq!(gfx_debug_pixel(win, 1, 1), Some(0xFF0A_141E));

            assert_eq!(flux_std_gfx_fill_rect(win, 10, 10, 20, 15, 200, 100, 50), 1);
            assert_eq!(gfx_debug_pixel(win, 15, 15), Some(0xFFC8_6432));

            assert_eq!(flux_std_gfx_draw_rect(win, 40, 10, 10, 10, 0, 255, 0), 1);
            assert_eq!(gfx_debug_pixel(win, 40, 10), Some(0xFF00_FF00));

            assert_eq!(flux_std_gfx_draw_line(win, 0, 0, 10, 10, 255, 255, 0), 1);
            assert_eq!(gfx_debug_pixel(win, 5, 5), Some(0xFFFF_FF00));

            assert_eq!(flux_std_gfx_fill_circle(win, 80, 40, 8, 255, 0, 128), 1);
            assert_eq!(gfx_debug_pixel(win, 80, 40), Some(0xFFFF_0080));

            assert_eq!(flux_std_gfx_draw_text(win, 5, 60, b"A\0".as_ptr() as *const c_char, 255, 255, 255), 1);
            // 'A' row 0 = 0x0E -> bits 1,2,3 (x+1, x+2, x+3)
            assert_eq!(gfx_debug_pixel(win, 7, 60), Some(0xFFFF_FFFF));

            let c_html = CString::new(html_path.to_str().unwrap()).unwrap();
            assert_eq!(flux_std_gfx_export_html(win, c_html.as_ptr()), 1);
            let html = std::fs::read_to_string(&html_path).unwrap();
            assert!(html.contains("data:image/bmp;base64,"));
            assert!(html.contains("width=\"120\" height=\"80\""));
            let _ = std::fs::remove_file(&html_path);

            std::env::set_var("FLUX_CI", "1");
            assert_eq!(flux_std_gfx_window_wait(win, 50), 1);
            assert!(flux_std_gfx_event_poll(win) >= -1);
            assert_eq!(flux_std_gfx_window_close(win), 1);
            assert_eq!(flux_std_gfx_window_closed(win), 1);
        }
    }

    #[test]
    fn dsl_rule_lexer_op_comp_evaluates_conditions() {
        use fluxrt::intrinsics::dsl::*;
        unsafe {
            let map_cstr = |ptr: i64| -> String {
                assert!(ptr != 0);
                CStr::from_ptr(ptr as usize as *const c_char).to_string_lossy().into_owned()
            };
            let pats = flux_map_build(0);
            for (k, v) in [
                (&b"SE\0"[..], "se\\b"),
                (&b"ENTAO\0"[..], "entao\\b"),
                (&b"SENAO\0"[..], "senao\\b"),
                (&b"OP_COMP\0"[..], ">|<|=="),
                (&b"NUM\0"[..], "[0-9]+"),
                (&b"IDENT\0"[..], "[a-zA-Z_][a-zA-Z0-9_]*"),
            ] {
                let cv = CString::new(v).unwrap();
                flux_map_set(pats, k.as_ptr() as *const c_char, 4, cv.as_ptr() as usize as i64);
            }
            let rlex = flux_std_dsl_create_lexer(pats);
            let gram = flux_map_build(0);
            let gp = CString::new("SE condicao ENTAO acao").unwrap();
            flux_map_set(gram, b"regra\0".as_ptr() as *const c_char, 4, gp.as_ptr() as usize as i64);
            let rparser = flux_std_dsl_create_parser(rlex, gram);

            let ctx_ok = flux_map_build(0);
            flux_map_set(ctx_ok, b"saldo\0".as_ptr() as *const c_char, 2, 1500);
            let code_ok = CString::new("se saldo > 1000 entao aprovar").unwrap();
            let res_ok = flux_std_dsl_execute_inline(rparser, code_ok.as_ptr(), ctx_ok);
            assert_eq!(map_cstr(flux_map_get(res_ok, b"status\0".as_ptr() as *const c_char)), "aprovado");

            let ctx_lib = flux_map_build(0);
            flux_map_set(ctx_lib, b"limite\0".as_ptr() as *const c_char, 2, 1000);
            let code_lib = CString::new("se limite > 500 entao liberar").unwrap();
            let res_lib = flux_std_dsl_execute_inline(rparser, code_lib.as_ptr(), ctx_lib);
            assert_eq!(map_cstr(flux_map_get(res_lib, b"status\0".as_ptr() as *const c_char)), "aprovado");

            let ctx_rej = flux_map_build(0);
            flux_map_set(ctx_rej, b"saldo\0".as_ptr() as *const c_char, 2, 500);
            let res_rej = flux_std_dsl_execute_inline(rparser, code_ok.as_ptr(), ctx_rej);
            assert_eq!(map_cstr(flux_map_get(res_rej, b"status\0".as_ptr() as *const c_char)), "rejeitado");
        }
    }
}
