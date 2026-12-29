//! Architecture-specific CPU & Extended ISA probe (`flux_arch_probe_cpu`, 1 ABI symbol).
//!
//! Supports: x86_64 (CPUID + XGETBV), aarch64 (AT_HWCAP/2 + /proc/cpuinfo),
//! and riscv64 (AT_HWCAP + /proc/cpuinfo).

use std::ffi::{c_char, c_int};
use std::ptr;

unsafe fn write_cstr_buf(dst: *mut c_char, dst_sz: usize, text: &str) {
    if dst.is_null() || dst_sz == 0 {
        return;
    }
    let bytes = text.as_bytes();
    let n = bytes.len().min(dst_sz - 1);
    if n > 0 {
        ptr::copy_nonoverlapping(bytes.as_ptr(), dst as *mut u8, n);
    }
    *(dst as *mut u8).add(n) = 0;
}

#[cfg(target_arch = "x86_64")]
mod impl_arch {
    use core::arch::x86_64::__cpuid_count;

    #[target_feature(enable = "xsave")]
    unsafe fn read_xcr0() -> u64 {
        core::arch::x86_64::_xgetbv(0)
    }

    #[allow(unused_unsafe)]
    pub fn probe() -> (String, String, i32, i32, i32, i32, String) {
        let l0 = unsafe { __cpuid_count(0, 0) };
        let max_leaf = l0.eax;

        let mut ven_bytes = [0u8; 12];
        ven_bytes[0..4].copy_from_slice(&l0.ebx.to_le_bytes());
        ven_bytes[4..8].copy_from_slice(&l0.edx.to_le_bytes());
        ven_bytes[8..12].copy_from_slice(&l0.ecx.to_le_bytes());
        let vendor = String::from_utf8_lossy(&ven_bytes).trim().to_string();

        let (mut fam, mut model, mut step, mut has_osxsave) = (0i32, 0i32, 0i32, false);
        let (mut l1_ecx, mut l1_edx) = (0u32, 0u32);
        if max_leaf >= 1 {
            let l1 = unsafe { __cpuid_count(1, 0) };
            let eax = l1.eax;
            l1_ecx = l1.ecx;
            l1_edx = l1.edx;
            step = (eax & 0xF) as i32;
            let base_mod = ((eax >> 4) & 0xF) as i32;
            let base_fam = ((eax >> 8) & 0xF) as i32;
            let ext_mod = ((eax >> 16) & 0xF) as i32;
            let ext_fam = ((eax >> 20) & 0xFF) as i32;
            fam = if base_fam == 0xF {
                base_fam + ext_fam
            } else {
                base_fam
            };
            model = if base_fam == 0x6 || base_fam == 0xF {
                (ext_mod << 4) | base_mod
            } else {
                base_mod
            };
            has_osxsave = (l1_ecx & (1u32 << 27)) != 0;
        }

        let mhz = if max_leaf >= 0x16 {
            let l16 = unsafe { __cpuid_count(0x16, 0) };
            (l16.eax & 0xFFFF) as i32
        } else {
            0
        };

        let ext0 = unsafe { __cpuid_count(0x8000_0000, 0) };
        let brand = if ext0.eax >= 0x8000_0004 {
            let mut b = [0u8; 48];
            for i in 0..3u32 {
                let r = unsafe { __cpuid_count(0x8000_0002 + i, 0) };
                let off = (i as usize) * 16;
                b[off..off + 4].copy_from_slice(&r.eax.to_le_bytes());
                b[off + 4..off + 8].copy_from_slice(&r.ebx.to_le_bytes());
                b[off + 8..off + 12].copy_from_slice(&r.ecx.to_le_bytes());
                b[off + 12..off + 16].copy_from_slice(&r.edx.to_le_bytes());
            }
            let nul = b.iter().position(|&c| c == 0).unwrap_or(48);
            String::from_utf8_lossy(&b[..nul]).trim().to_string()
        } else if !vendor.is_empty() {
            vendor.clone()
        } else {
            "x86_64 CPU".to_string()
        };

        let xcr0 = if has_osxsave {
            unsafe { read_xcr0() }
        } else {
            0
        };
        let os_avx = has_osxsave && ((xcr0 & 0x6) == 0x6);
        let os_avx512 = os_avx && ((xcr0 & 0xE0) == 0xE0);

        let mut isa = Vec::<&'static str>::new();
        if (l1_edx & (1 << 25)) != 0 { isa.push("SSE"); }
        if (l1_edx & (1 << 26)) != 0 { isa.push("SSE2"); }
        if (l1_ecx & (1 << 0)) != 0 { isa.push("SSE3"); }
        if (l1_ecx & (1 << 9)) != 0 { isa.push("SSSE3"); }
        if (l1_ecx & (1 << 19)) != 0 { isa.push("SSE4.1"); }
        if (l1_ecx & (1 << 20)) != 0 { isa.push("SSE4.2"); }
        if (l1_ecx & (1 << 23)) != 0 { isa.push("POPCNT"); }
        if (l1_ecx & (1 << 25)) != 0 { isa.push("AES"); }
        if os_avx && (l1_ecx & (1 << 28)) != 0 { isa.push("AVX"); }
        if os_avx && (l1_ecx & (1 << 12)) != 0 { isa.push("FMA"); }
        if os_avx && (l1_ecx & (1 << 29)) != 0 { isa.push("F16C"); }

        if max_leaf >= 7 {
            let l7 = unsafe { __cpuid_count(7, 0) };
            let ebx = l7.ebx;
            let ecx = l7.ecx;
            if (ebx & (1 << 3)) != 0 { isa.push("BMI1"); }
            if (ebx & (1 << 8)) != 0 { isa.push("BMI2"); }
            if os_avx && (ebx & (1 << 5)) != 0 { isa.push("AVX2"); }
            if (ebx & (1 << 29)) != 0 { isa.push("SHA"); }
            if os_avx512 && (ebx & (1 << 16)) != 0 { isa.push("AVX512F"); }
            if os_avx512 && (ebx & (1 << 17)) != 0 { isa.push("AVX512DQ"); }
            if os_avx512 && (ebx & (1 << 30)) != 0 { isa.push("AVX512BW"); }
            if os_avx512 && (ebx & (1 << 31)) != 0 { isa.push("AVX512VL"); }
            if os_avx512 && (ecx & (1 << 11)) != 0 { isa.push("AVX512_VNNI"); }
        }

        (vendor, brand, fam, model, step, mhz, isa.join(", "))
    }
}

#[cfg(target_arch = "aarch64")]
mod impl_arch {
    #[allow(unused_unsafe)]
    pub fn probe() -> (String, String, i32, i32, i32, i32, String) {
        let mut vendor = "ARM/AArch64".to_string();
        let brand = "AArch64 Processor".to_string();
        let mut fam = 8i32;
        let mut model = 0i32;
        let mut step = 0i32;
        let mut isa = vec!["AArch64", "NEON/ASIMD"];

        #[cfg(target_os = "linux")]
        {
            extern "C" {
                fn getauxval(kind: usize) -> usize;
            }
            const AT_HWCAP: usize = 16;
            const AT_HWCAP2: usize = 26;
            let hwcap = unsafe { getauxval(AT_HWCAP) };
            let hwcap2 = unsafe { getauxval(AT_HWCAP2) };
            if (hwcap & (1usize << 3)) != 0 { isa.push("AES"); }
            if (hwcap & (1usize << 6)) != 0 { isa.push("SHA2"); }
            if (hwcap & (1usize << 7)) != 0 { isa.push("CRC32"); }
            if (hwcap & (1usize << 8)) != 0 { isa.push("ATOMICS/LSE"); }
            if (hwcap & (1usize << 20)) != 0 { isa.push("DOTPROD"); }
            if (hwcap & (1usize << 22)) != 0 { isa.push("SVE"); }
            if (hwcap2 & (1usize << 1)) != 0 { isa.push("SVE2"); }

            if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
                for line in content.lines() {
                    if let Some((_, rhs)) = line.split_once(':') {
                        let v = rhs.trim();
                        if line.starts_with("CPU implementer") {
                            let imp = usize::from_str_radix(v.trim_start_matches("0x"), 16).unwrap_or(0);
                            match imp {
                                0x41 => vendor = "ARM Ltd".to_string(),
                                0x61 => vendor = "Apple".to_string(),
                                0x51 => vendor = "Qualcomm".to_string(),
                                0xc0 => vendor = "Ampere".to_string(),
                                _ => {}
                            }
                        } else if line.starts_with("CPU architecture") {
                            if let Ok(n) = v.parse::<i32>() { fam = n; }
                        } else if line.starts_with("CPU part") {
                            if let Ok(n) = i32::from_str_radix(v.trim_start_matches("0x"), 16) { model = n; }
                        } else if line.starts_with("CPU revision") {
                            if let Ok(n) = v.parse::<i32>() { step = n; }
                        }
                    }
                }
            }
        }

        (vendor, brand, fam, model, step, 0, isa.join(", "))
    }
}

#[cfg(target_arch = "riscv64")]
mod impl_arch {
    #[allow(unused_unsafe)]
    pub fn probe() -> (String, String, i32, i32, i32, i32, String) {
        let vendor = "RISC-V".to_string();
        let mut brand = "RISC-V 64-bit Processor".to_string();
        let mut isa = vec!["RV64GC"];

        #[cfg(target_os = "linux")]
        {
            extern "C" {
                fn getauxval(kind: usize) -> usize;
            }
            const AT_HWCAP: usize = 16;
            let hwcap = unsafe { getauxval(AT_HWCAP) };
            if (hwcap & (1usize << (b'V' - b'A'))) != 0 {
                isa.push("RVV");
            }
            if let Ok(content) = std::fs::read_to_string("/proc/cpuinfo") {
                for line in content.lines() {
                    if let Some((lhs, rhs)) = line.split_once(':') {
                        let key = lhs.trim();
                        let val = rhs.trim();
                        if key == "uarch" && !val.is_empty() {
                            brand = val.to_string();
                        } else if key == "isa" {
                            if val.contains("_zba") { isa.push("Zba"); }
                            if val.contains("_zbb") { isa.push("Zbb"); }
                            if val.contains("_zbc") { isa.push("Zbc"); }
                            if val.contains("_zbs") { isa.push("Zbs"); }
                        }
                    }
                }
            }
        }

        (vendor, brand, 64, 0, 0, 0, isa.join(", "))
    }
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")))]
mod impl_arch {
    #[allow(unused_unsafe)]
    pub fn probe() -> (String, String, i32, i32, i32, i32, String) {
        ("Unknown".into(), "Unknown CPU".into(), 0, 0, 0, 0, "base".into())
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_arch_probe_cpu(
    vendor: *mut c_char,
    vendor_sz: usize,
    brand: *mut c_char,
    brand_sz: usize,
    out_family: *mut c_int,
    out_model: *mut c_int,
    out_stepping: *mut c_int,
    out_mhz: *mut c_int,
    isa_buf: *mut c_char,
    isa_sz: usize,
) {
    let (v, b, fam, model, step, mhz, isa) = impl_arch::probe();
    write_cstr_buf(vendor, vendor_sz, &v);
    write_cstr_buf(brand, brand_sz, &b);
    if !out_family.is_null() {
        *out_family = fam as c_int;
    }
    if !out_model.is_null() {
        *out_model = model as c_int;
    }
    if !out_stepping.is_null() {
        *out_stepping = step as c_int;
    }
    if !out_mhz.is_null() {
        *out_mhz = mhz as c_int;
    }
    write_cstr_buf(isa_buf, isa_sz, &isa);
}
