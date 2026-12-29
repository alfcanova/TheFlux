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
            assert_eq!(cstr(flux_std_runtime_compiler_version()), "1.1.0");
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
