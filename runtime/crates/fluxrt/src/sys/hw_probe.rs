//! Hardware, OS, Extended ISA, GPU VRAM & Optimization Flags Probe (`flux_std_hw_*`, 9 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, free};
use crate::sys::arch::flux_arch_probe_cpu;
use crate::sys::process::{flux_std_os_arch, flux_std_os_cpu_count, flux_std_os_family};
use std::ffi::{c_char, c_int, c_void};

fn fmt_vram_size(bytes: u64) -> String {
    if bytes >= (1024 * 1024 * 1024) {
        format!("{:.2} GB", (bytes as f64) / (1024.0 * 1024.0 * 1024.0))
    } else if bytes >= (1024 * 1024) {
        format!("{:.0} MB", (bytes as f64) / (1024.0 * 1024.0))
    } else if bytes > 0 {
        format!("{} KB", bytes / 1024)
    } else {
        "0 MB".to_string()
    }
}

#[cfg(windows)]
mod win_hw {
    use super::fmt_vram_size;
    use crate::sys::process::win_memory_status;
    use std::ffi::{c_char, c_void};
    use std::ptr;

    type HModule = *mut c_void;
    type HKey = *mut c_void;
    const HKEY_LOCAL_MACHINE: HKey = 0x8000_0002usize as HKey;
    const KEY_READ: u32 = 0x20019;
    const ERROR_SUCCESS: i32 = 0;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleA(lp_module_name: *const c_char) -> HModule;
        fn LoadLibraryA(lp_lib_file_name: *const c_char) -> HModule;
        fn FreeLibrary(h_lib_module: HModule) -> i32;
        fn GetProcAddress(h_module: HModule, lp_proc_name: *const c_char) -> *mut c_void;
        fn GetLogicalProcessorInformationEx(
            relationship_type: u32,
            buffer: *mut u8,
            returned_length: *mut u32,
        ) -> i32;
        fn GetLogicalDriveStringsA(n_buffer_length: u32, lp_buffer: *mut u8) -> u32;
        fn GetDriveTypeA(lp_root_path_name: *const c_char) -> u32;
        fn GetDiskFreeSpaceExA(
            lp_directory_name: *const c_char,
            lp_free_bytes_available: *mut u64,
            lp_total_number_of_bytes: *mut u64,
            lp_total_number_of_free_bytes: *mut u64,
        ) -> i32;
        fn GetVolumeInformationA(
            lp_root_path_name: *const c_char,
            lp_volume_name_buffer: *mut u8,
            n_volume_name_size: u32,
            lp_volume_serial_number: *mut u32,
            lp_maximum_component_length: *mut u32,
            lp_file_system_flags: *mut u32,
            lp_file_system_name_buffer: *mut u8,
            n_file_system_name_size: u32,
        ) -> i32;
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExA(
            h_key: HKey,
            lp_sub_key: *const c_char,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut HKey,
        ) -> i32;
        fn RegQueryValueExA(
            h_key: HKey,
            lp_value_name: *const c_char,
            lp_reserved: *mut u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> i32;
        fn RegCloseKey(h_key: HKey) -> i32;
    }

    fn utf16_nul_to_string(slice: &[u16]) -> String {
        let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
        String::from_utf16_lossy(&slice[..len])
    }

    unsafe fn utf16_ptr_to_string(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        while len < 512 && *p.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }

    unsafe fn reg_read_str(h_key: HKey, name: &[u8]) -> Option<String> {
        let mut buf = [0u8; 128];
        let mut sz = (buf.len() - 1) as u32;
        if RegQueryValueExA(
            h_key,
            name.as_ptr() as *const c_char,
            ptr::null_mut(),
            ptr::null_mut(),
            buf.as_mut_ptr(),
            &mut sz,
        ) == ERROR_SUCCESS
        {
            let end = buf.iter().position(|&b| b == 0).unwrap_or(sz as usize);
            let s = String::from_utf8_lossy(&buf[..end]).trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
        None
    }

    pub unsafe fn os_info(arch: &str, fam: &str, log_c: i32) -> String {
        #[repr(C)]
        struct RtlOsVersionInfoExW {
            dw_os_version_info_size: u32,
            dw_major_version: u32,
            dw_minor_version: u32,
            dw_build_number: u32,
            dw_platform_id: u32,
            sz_csd_version: [u16; 128],
            w_service_pack_major: u16,
            w_service_pack_minor: u16,
            w_suite_mask: u16,
            w_product_type: u8,
            w_reserved: u8,
        }
        type PfnRtlGetVersion = unsafe extern "system" fn(*mut RtlOsVersionInfoExW) -> i32;

        let (mut maj, mut min, mut bld, mut sp_maj, mut prod_type) = (0u32, 0u32, 0u32, 0u16, 1u8);
        let mut sp_str = String::new();

        let h_nt = GetModuleHandleA(b"ntdll.dll\0".as_ptr() as *const c_char);
        if !h_nt.is_null() {
            let sym = GetProcAddress(h_nt, b"RtlGetVersion\0".as_ptr() as *const c_char);
            if !sym.is_null() {
                let p_rtl: PfnRtlGetVersion = std::mem::transmute(sym);
                let mut vi = std::mem::zeroed::<RtlOsVersionInfoExW>();
                vi.dw_os_version_info_size = std::mem::size_of::<RtlOsVersionInfoExW>() as u32;
                if p_rtl(&mut vi) == 0 {
                    maj = vi.dw_major_version;
                    min = vi.dw_minor_version;
                    bld = vi.dw_build_number;
                    sp_maj = vi.w_service_pack_major;
                    prod_type = vi.w_product_type;
                    sp_str = utf16_nul_to_string(&vi.sz_csd_version).trim().to_string();
                }
            }
        }

        let mut edition = String::new();
        let mut disp_ver = String::new();
        let mut h_key: HKey = ptr::null_mut();
        if RegOpenKeyExA(
            HKEY_LOCAL_MACHINE,
            b"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\0".as_ptr() as *const c_char,
            0,
            KEY_READ,
            &mut h_key,
        ) == ERROR_SUCCESS
        {
            if let Some(e) = reg_read_str(h_key, b"EditionID\0") {
                edition = e;
            }
            if let Some(dv) = reg_read_str(h_key, b"DisplayVersion\0")
                .or_else(|| reg_read_str(h_key, b"ReleaseId\0"))
            {
                disp_ver = dv;
            }
            if bld == 0 {
                if let Some(bs) = reg_read_str(h_key, b"CurrentBuildNumber\0") {
                    bld = bs.parse().unwrap_or(0);
                }
            }
            RegCloseKey(h_key);
        }

        let win_name = match (maj, min) {
            (10, _) if prod_type != 1 => {
                if bld >= 26100 { "Windows Server 2025" }
                else if bld >= 20348 { "Windows Server 2022" }
                else if bld >= 17763 { "Windows Server 2019" }
                else { "Windows Server 2016" }
            }
            (10, _) => if bld >= 22000 { "Windows 11" } else { "Windows 10" },
            (6, 3) => if prod_type == 1 { "Windows 8.1" } else { "Windows Server 2012 R2" },
            (6, 2) => if prod_type == 1 { "Windows 8" } else { "Windows Server 2012" },
            (6, 1) => if prod_type == 1 { "Windows 7" } else { "Windows Server 2008 R2" },
            (6, 0) => if prod_type == 1 { "Windows Vista" } else { "Windows Server 2008" },
            (5, 1 | 2) => "Windows XP",
            _ => "Windows",
        };

        let sp_final = if !sp_str.is_empty() {
            sp_str
        } else if sp_maj > 0 {
            format!("Service Pack {}", sp_maj)
        } else {
            "Nenhum".to_string()
        };

        let full_name = if edition.is_empty() {
            win_name.to_string()
        } else {
            format!("{} {}", win_name, edition)
        };
        let dv_str = if disp_ver.is_empty() { "N/A" } else { disp_ver.as_str() };
        format!(
            "Sistema={} | Versao={} (Build {}) | ServicePack={} | Arquitetura={} | Familia={} | CPUsLogicas={}",
            full_name, dv_str, bld, sp_final, arch, fam, log_c
        )
    }

    pub unsafe fn physical_cores() -> i32 {
        let mut len: u32 = 0;
        // RelationProcessorCore = 0
        GetLogicalProcessorInformationEx(0, ptr::null_mut(), &mut len);
        if len == 0 {
            return 0;
        }
        let mut buf = vec![0u8; len as usize];
        let mut phys = 0i32;
        if GetLogicalProcessorInformationEx(0, buf.as_mut_ptr(), &mut len) != 0 {
            let mut off = 0usize;
            while off + 8 <= len as usize {
                let rel = u32::from_ne_bytes(buf[off..off + 4].try_into().unwrap());
                let sz = u32::from_ne_bytes(buf[off + 4..off + 8].try_into().unwrap()) as usize;
                if rel == 0 {
                    phys += 1;
                }
                if sz == 0 {
                    break;
                }
                off += sz;
            }
        }
        phys
    }

    pub unsafe fn fallback_mhz() -> i32 {
        let mut h_key: HKey = ptr::null_mut();
        if RegOpenKeyExA(
            HKEY_LOCAL_MACHINE,
            b"HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0\0".as_ptr() as *const c_char,
            0,
            KEY_READ,
            &mut h_key,
        ) == ERROR_SUCCESS
        {
            let mut mhz: u32 = 0;
            let mut sz: u32 = 4;
            let mut tp: u32 = 0;
            let rc = RegQueryValueExA(
                h_key,
                b"~MHz\0".as_ptr() as *const c_char,
                ptr::null_mut(),
                &mut tp,
                &mut mhz as *mut u32 as *mut u8,
                &mut sz,
            );
            RegCloseKey(h_key);
            if rc == ERROR_SUCCESS && mhz > 0 {
                return mhz as i32;
            }
        }
        0
    }

    pub unsafe fn mem_info() -> String {
        if let Some(ms) = win_memory_status() {
            let tot_gb = (ms.ull_total_phys as f64) / (1024.0 * 1024.0 * 1024.0);
            let free_gb = (ms.ull_avail_phys as f64) / (1024.0 * 1024.0 * 1024.0);
            format!(
                "Total={:.2} GB | Available={:.2} GB | Load={}%",
                tot_gb, free_gb, ms.dw_memory_load
            )
        } else {
            "Unknown".to_string()
        }
    }

    pub unsafe fn disks() -> String {
        let mut drives = [0u8; 512];
        let len = GetLogicalDriveStringsA((drives.len() - 1) as u32, drives.as_mut_ptr()) as usize;
        let mut items = Vec::<String>::new();
        if len > 0 && len < drives.len() {
            let mut off = 0usize;
            while off < len && drives[off] != 0 {
                let end = drives[off..len]
                    .iter()
                    .position(|&b| b == 0)
                    .map(|p| off + p)
                    .unwrap_or(len);
                let d_ptr = drives[off..].as_ptr() as *const c_char;
                let d_str = String::from_utf8_lossy(&drives[off..end]);
                let dtype = GetDriveTypeA(d_ptr);
                if dtype != 1 {
                    let (mut fa, mut tb, mut tf) = (0u64, 0u64, 0u64);
                    if GetDiskFreeSpaceExA(d_ptr, &mut fa, &mut tb, &mut tf) != 0 {
                        let mut fs_buf = [0u8; 32];
                        let mut fs_name = "Unknown".to_string();
                        if GetVolumeInformationA(
                            d_ptr,
                            ptr::null_mut(),
                            0,
                            ptr::null_mut(),
                            ptr::null_mut(),
                            ptr::null_mut(),
                            fs_buf.as_mut_ptr(),
                            fs_buf.len() as u32,
                        ) != 0
                        {
                            let flen = fs_buf.iter().position(|&b| b == 0).unwrap_or(fs_buf.len());
                            if flen > 0 {
                                fs_name = String::from_utf8_lossy(&fs_buf[..flen]).to_string();
                            }
                        }
                        let tot_gb = (tb as f64) / (1024.0 * 1024.0 * 1024.0);
                        let free_gb = (fa as f64) / (1024.0 * 1024.0 * 1024.0);
                        let kind = match dtype {
                            2 => "Removable",
                            4 => "Network",
                            5 => "Optical",
                            _ => "Fixed",
                        };
                        items.push(format!(
                            "{} ({}/{}, Total={:.1} GB, Free={:.1} GB)",
                            d_str, kind, fs_name, tot_gb, free_gb
                        ));
                    }
                }
                off = end + 1;
            }
        }
        if items.is_empty() { "None".to_string() } else { items.join(" | ") }
    }

    pub unsafe fn usb_devices() -> String {
        #[repr(C)]
        struct Guid {
            d1: u32,
            d2: u16,
            d3: u16,
            d4: [u8; 8],
        }
        #[repr(C)]
        struct SpDevInfoData {
            cb_size: u32,
            class_guid: Guid,
            dev_inst: u32,
            reserved: usize,
        }
        type PfnGetClassDevs = unsafe extern "system" fn(*const Guid, *const c_char, *mut c_void, u32) -> isize;
        type PfnEnum = unsafe extern "system" fn(isize, u32, *mut SpDevInfoData) -> i32;
        type PfnGetProp = unsafe extern "system" fn(isize, *mut SpDevInfoData, u32, *mut u32, *mut u8, u32, *mut u32) -> i32;
        type PfnDestroy = unsafe extern "system" fn(isize) -> i32;

        let mut items = Vec::<String>::new();
        let h_setup = LoadLibraryA(b"setupapi.dll\0".as_ptr() as *const c_char);
        if !h_setup.is_null() {
            let s1 = GetProcAddress(h_setup, b"SetupDiGetClassDevsA\0".as_ptr() as *const c_char);
            let s2 = GetProcAddress(h_setup, b"SetupDiEnumDeviceInfo\0".as_ptr() as *const c_char);
            let s3 = GetProcAddress(h_setup, b"SetupDiGetDeviceRegistryPropertyA\0".as_ptr() as *const c_char);
            let s4 = GetProcAddress(h_setup, b"SetupDiDestroyDeviceInfoList\0".as_ptr() as *const c_char);
            if !s1.is_null() && !s2.is_null() && !s3.is_null() && !s4.is_null() {
                let p_get_devs: PfnGetClassDevs = std::mem::transmute(s1);
                let p_enum: PfnEnum = std::mem::transmute(s2);
                let p_get_prop: PfnGetProp = std::mem::transmute(s3);
                let p_destroy: PfnDestroy = std::mem::transmute(s4);
                let devs = p_get_devs(ptr::null(), b"USB\0".as_ptr() as *const c_char, ptr::null_mut(), 0x6);
                if devs != 0 && devs != -1 {
                    let mut did = std::mem::zeroed::<SpDevInfoData>();
                    did.cb_size = std::mem::size_of::<SpDevInfoData>() as u32;
                    let mut i = 0u32;
                    while p_enum(devs, i, &mut did) != 0 {
                        let mut desc = [0u8; 256];
                        if p_get_prop(devs, &mut did, 12, ptr::null_mut(), desc.as_mut_ptr(), 255, ptr::null_mut()) == 0 {
                            p_get_prop(devs, &mut did, 0, ptr::null_mut(), desc.as_mut_ptr(), 255, ptr::null_mut());
                        }
                        let end = desc.iter().position(|&b| b == 0).unwrap_or(desc.len());
                        let s = String::from_utf8_lossy(&desc[..end]).trim().to_string();
                        if !s.is_empty() && !items.iter().any(|x| x == &s) {
                            items.push(s);
                        }
                        i += 1;
                    }
                    p_destroy(devs);
                }
            }
            FreeLibrary(h_setup);
        }
        if items.is_empty() { "None".to_string() } else { items.join(" | ") }
    }

    pub unsafe fn net_adapters() -> String {
        #[repr(C)]
        struct FluxAdapterHdr {
            length: u32,
            if_index: u32,
            next: *mut FluxAdapterHdr,
            adapter_name: *mut c_char,
            first_unicast: *mut c_void,
            first_anycast: *mut c_void,
            first_multicast: *mut c_void,
            first_dns: *mut c_void,
            dns_suffix: *mut u16,
            description: *mut u16,
            friendly_name: *mut u16,
            phys_addr: [u8; 8],
            phys_addr_len: u32,
            flags: u32,
            mtu: u32,
            if_type: u32,
            oper_status: i32,
        }
        type PfnGetAA = unsafe extern "system" fn(u32, u32, *mut c_void, *mut u8, *mut u32) -> u32;

        let mut items = Vec::<String>::new();
        let h_ip = LoadLibraryA(b"iphlpapi.dll\0".as_ptr() as *const c_char);
        if !h_ip.is_null() {
            let sym = GetProcAddress(h_ip, b"GetAdaptersAddresses\0".as_ptr() as *const c_char);
            if !sym.is_null() {
                let p_get_aa: PfnGetAA = std::mem::transmute(sym);
                let mut out_sz: u32 = 16384;
                let mut buf = vec![0u8; out_sz as usize];
                let mut rc = p_get_aa(0, 0x0010, ptr::null_mut(), buf.as_mut_ptr(), &mut out_sz);
                if rc == 111 {
                    // ERROR_BUFFER_OVERFLOW
                    buf.resize(out_sz as usize, 0);
                    rc = p_get_aa(0, 0x0010, ptr::null_mut(), buf.as_mut_ptr(), &mut out_sz);
                }
                if rc == 0 {
                    let mut a = buf.as_ptr() as *const FluxAdapterHdr;
                    while !a.is_null() {
                        if (*a).if_type != 24 {
                            let desc = utf16_ptr_to_string((*a).description);
                            let fname = utf16_ptr_to_string((*a).friendly_name);
                            let kind = match (*a).if_type {
                                71 => "Wi-Fi",
                                6 => "Ethernet",
                                _ => "Net",
                            };
                            let st = if (*a).oper_status == 1 { "Up" } else { "Down" };
                            let f_disp = if fname.is_empty() { "Adapter" } else { fname.as_str() };
                            let d_disp = if desc.is_empty() { "N/A" } else { desc.as_str() };
                            items.push(format!("[{}/{}] {} ({})", kind, st, f_disp, d_disp));
                        }
                        a = (*a).next;
                    }
                }
            }
            FreeLibrary(h_ip);
        }
        if items.is_empty() { "None".to_string() } else { items.join(" | ") }
    }

    pub unsafe fn gpu_devices() -> String {
        #[repr(C)]
        struct DxgiGuid {
            d1: u32,
            d2: u16,
            d3: u16,
            d4: [u8; 8],
        }
        #[repr(C)]
        struct DxgiAdapterDesc1 {
            description: [u16; 128],
            vendor_id: u32,
            device_id: u32,
            sub_sys_id: u32,
            revision: u32,
            dedicated_video_memory: usize,
            dedicated_system_memory: usize,
            shared_system_memory: usize,
            adapter_luid_low: u32,
            adapter_luid_high: i32,
            flags: u32,
        }
        type PfnCreateFactory1 = unsafe extern "system" fn(*const DxgiGuid, *mut *mut c_void) -> i32;
        type PfnRelease = unsafe extern "system" fn(*mut c_void) -> u32;
        type PfnEnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
        type PfnGetDesc1 = unsafe extern "system" fn(*mut c_void, *mut DxgiAdapterDesc1) -> i32;

        static IID_DXGI_FACTORY1: DxgiGuid = DxgiGuid {
            d1: 0x770a_ae78,
            d2: 0xf26f,
            d3: 0x4dba,
            d4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
        };

        let mut items = Vec::<String>::new();
        let h_dxgi = LoadLibraryA(b"dxgi.dll\0".as_ptr() as *const c_char);
        if !h_dxgi.is_null() {
            let sym = GetProcAddress(h_dxgi, b"CreateDXGIFactory1\0".as_ptr() as *const c_char);
            if !sym.is_null() {
                let p_create: PfnCreateFactory1 = std::mem::transmute(sym);
                let mut factory: *mut c_void = ptr::null_mut();
                if p_create(&IID_DXGI_FACTORY1, &mut factory) >= 0 && !factory.is_null() {
                    let f_vtbl = *(factory as *const *const *mut c_void);
                    let f_release: PfnRelease = std::mem::transmute(*f_vtbl.add(2));
                    let f_enum: PfnEnumAdapters1 = std::mem::transmute(*f_vtbl.add(12));
                    let mut seen: Vec<(u32, i32)> = Vec::new();

                    for idx in 0..32u32 {
                        let mut adapter: *mut c_void = ptr::null_mut();
                        if f_enum(factory, idx, &mut adapter) < 0 || adapter.is_null() {
                            break;
                        }
                        let a_vtbl = *(adapter as *const *const *mut c_void);
                        let a_release: PfnRelease = std::mem::transmute(*a_vtbl.add(2));
                        let a_desc1: PfnGetDesc1 = std::mem::transmute(*a_vtbl.add(10));

                        let mut desc = std::mem::zeroed::<DxgiAdapterDesc1>();
                        if a_desc1(adapter, &mut desc) >= 0 && (desc.flags & 2) == 0 {
                            let luid = (desc.adapter_luid_low, desc.adapter_luid_high);
                            if !seen.contains(&luid) {
                                seen.push(luid);
                                let name = utf16_nul_to_string(&desc.description).trim().to_string();
                                if !name.is_empty() {
                                    let mut vram = desc.dedicated_video_memory as u64;
                                    if vram == 0 && desc.dedicated_system_memory > 0 {
                                        vram = desc.dedicated_system_memory as u64;
                                    }
                                    let shared = desc.shared_system_memory as u64;
                                    let entry = if shared > 0 {
                                        format!(
                                            "{} (VRAM={}, Shared={})",
                                            name,
                                            fmt_vram_size(vram),
                                            fmt_vram_size(shared)
                                        )
                                    } else if vram > 0 {
                                        format!("{} (VRAM={})", name, fmt_vram_size(vram))
                                    } else {
                                        name
                                    };
                                    items.push(entry);
                                }
                            }
                        }
                        a_release(adapter);
                    }
                    f_release(factory);
                }
            }
            FreeLibrary(h_dxgi);
        }

        // Fallback: EnumDisplayDevicesA
        if items.is_empty() {
            #[repr(C)]
            struct DisplayDeviceA {
                cb: u32,
                device_name: [u8; 32],
                device_string: [u8; 128],
                state_flags: u32,
                device_id: [u8; 128],
                device_key: [u8; 128],
            }
            type PfnEnumDisp = unsafe extern "system" fn(*const c_char, u32, *mut DisplayDeviceA, u32) -> i32;
            let h_u32 = LoadLibraryA(b"user32.dll\0".as_ptr() as *const c_char);
            if !h_u32.is_null() {
                let sym = GetProcAddress(h_u32, b"EnumDisplayDevicesA\0".as_ptr() as *const c_char);
                if !sym.is_null() {
                    let p_enum: PfnEnumDisp = std::mem::transmute(sym);
                    let mut i = 0u32;
                    loop {
                        let mut dd = std::mem::zeroed::<DisplayDeviceA>();
                        dd.cb = std::mem::size_of::<DisplayDeviceA>() as u32;
                        if p_enum(ptr::null(), i, &mut dd, 0) == 0 {
                            break;
                        }
                        let end = dd.device_string.iter().position(|&b| b == 0).unwrap_or(128);
                        let s = String::from_utf8_lossy(&dd.device_string[..end]).trim().to_string();
                        if !s.is_empty() && !items.iter().any(|x| x == &s) {
                            items.push(s);
                        }
                        i += 1;
                    }
                }
                FreeLibrary(h_u32);
            }
        }
        if items.is_empty() { "None".to_string() } else { items.join(" | ") }
    }
}

#[cfg(not(windows))]
mod unix_hw {
    use super::fmt_vram_size;
    use std::ffi::{c_char, c_int, c_void};
    use std::fs;
    use std::path::Path;

    pub unsafe fn os_info(arch: &str, fam: &str, log_c: i32) -> String {
        #[cfg(target_os = "linux")]
        {
            let mut pretty = "Linux".to_string();
            if let Ok(content) = fs::read_to_string("/etc/os-release") {
                for line in content.lines() {
                    if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                        pretty = rest.trim().trim_matches('"').to_string();
                        break;
                    }
                }
            }
            format!(
                "Sistema={} | ServicePack=N/A | Arquitetura={} | Familia={} | CPUsLogicas={}",
                pretty, arch, fam, log_c
            )
        }
        #[cfg(not(target_os = "linux"))]
        {
            format!(
                "Sistema=macOS/Darwin | ServicePack=N/A | Arquitetura={} | Familia={} | CPUsLogicas={}",
                arch, fam, log_c
            )
        }
    }

    pub unsafe fn physical_cores() -> i32 {
        if let Ok(content) = fs::read_to_string("/proc/cpuinfo") {
            for line in content.lines() {
                if line.starts_with("cpu cores") {
                    if let Some((_, rhs)) = line.split_once(':') {
                        if let Ok(n) = rhs.trim().parse::<i32>() {
                            if n > 0 {
                                return n;
                            }
                        }
                    }
                }
            }
        }
        0
    }

    pub unsafe fn fallback_mhz() -> i32 {
        if let Ok(content) = fs::read_to_string("/proc/cpuinfo") {
            for line in content.lines() {
                if line.starts_with("cpu MHz") {
                    if let Some((_, rhs)) = line.split_once(':') {
                        if let Ok(v) = rhs.trim().parse::<f64>() {
                            return v as i32;
                        }
                    }
                }
            }
        }
        0
    }

    pub unsafe fn mem_info() -> String {
        if let Ok(content) = fs::read_to_string("/proc/meminfo") {
            let mut tot_kb: u64 = 0;
            let mut free_kb: u64 = 0;
            for line in content.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    tot_kb = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
                } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                    free_kb = rest.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0);
                }
            }
            if tot_kb > 0 {
                let tot_gb = (tot_kb as f64) / (1024.0 * 1024.0);
                let free_gb = (free_kb as f64) / (1024.0 * 1024.0);
                return format!("Total={:.2} GB | Free={:.2} GB", tot_gb, free_gb);
            }
        }
        "Unknown".to_string()
    }

    pub unsafe fn disks() -> String {
        #[repr(C)]
        struct StatVfs {
            f_bsize: usize,
            f_frsize: usize,
            f_blocks: u64,
            f_bfree: u64,
            f_bavail: u64,
            f_files: u64,
            f_ffree: u64,
            f_favail: u64,
            f_fsid: usize,
            f_flag: usize,
            f_namemax: usize,
            _spare: [i32; 6],
        }
        extern "C" {
            fn statvfs(path: *const c_char, buf: *mut StatVfs) -> c_int;
        }
        let mut vfs = std::mem::zeroed::<StatVfs>();
        if statvfs(b"/\0".as_ptr() as *const c_char, &mut vfs) == 0 {
            let tot_gb = ((vfs.f_blocks as f64) * (vfs.f_frsize as f64)) / (1024.0 * 1024.0 * 1024.0);
            let free_gb = ((vfs.f_bavail as f64) * (vfs.f_frsize as f64)) / (1024.0 * 1024.0 * 1024.0);
            return format!("/ (Total={:.1} GB, Free={:.1} GB)", tot_gb, free_gb);
        }
        "None".to_string()
    }

    pub unsafe fn usb_devices() -> String {
        let mut items = Vec::<String>::new();
        if let Ok(entries) = fs::read_dir("/sys/bus/usb/devices") {
            for ent in entries.flatten() {
                let p = ent.path().join("product");
                if let Ok(prod) = fs::read_to_string(p) {
                    let s = prod.trim().to_string();
                    if !s.is_empty() {
                        items.push(s);
                    }
                }
            }
        }
        if items.is_empty() { "None".to_string() } else { items.join(" | ") }
    }

    pub unsafe fn net_adapters() -> String {
        let mut items = Vec::<String>::new();
        if let Ok(entries) = fs::read_dir("/sys/class/net") {
            for ent in entries.flatten() {
                let name = ent.file_name().to_string_lossy().to_string();
                if name == "lo" || name.starts_with('.') {
                    continue;
                }
                let is_wifi = Path::new("/sys/class/net").join(&name).join("wireless").exists();
                items.push(format!("[{}] {}", if is_wifi { "Wi-Fi" } else { "Net" }, name));
            }
        }
        if items.is_empty() { "None".to_string() } else { items.join(" | ") }
    }

    pub unsafe fn gpu_devices() -> String {
        extern "C" {
            fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
            fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
            fn dlclose(handle: *mut c_void) -> c_int;
        }
        const RTLD_LAZY: c_int = 1;

        #[repr(C)]
        struct NvmlMem {
            total: u64,
            free: u64,
            used: u64,
        }
        type PfnInit = unsafe extern "C" fn() -> c_int;
        type PfnShutdown = unsafe extern "C" fn() -> c_int;
        type PfnGetCount = unsafe extern "C" fn(*mut u32) -> c_int;
        type PfnGetHandle = unsafe extern "C" fn(u32, *mut *mut c_void) -> c_int;
        type PfnGetName = unsafe extern "C" fn(*mut c_void, *mut u8, u32) -> c_int;
        type PfnGetMem = unsafe extern "C" fn(*mut c_void, *mut NvmlMem) -> c_int;

        let mut items = Vec::<String>::new();
        let mut nvml_found = 0usize;

        let mut h = dlopen(b"libnvidia-ml.so.1\0".as_ptr() as *const c_char, RTLD_LAZY);
        if h.is_null() {
            h = dlopen(b"/usr/lib/wsl/lib/libnvidia-ml.so.1\0".as_ptr() as *const c_char, RTLD_LAZY);
        }
        if !h.is_null() {
            let s_init = {
                let p = dlsym(h, b"nvmlInit_v2\0".as_ptr() as *const c_char);
                if p.is_null() { dlsym(h, b"nvmlInit\0".as_ptr() as *const c_char) } else { p }
            };
            let s_shut = dlsym(h, b"nvmlShutdown\0".as_ptr() as *const c_char);
            let s_cnt = {
                let p = dlsym(h, b"nvmlDeviceGetCount_v2\0".as_ptr() as *const c_char);
                if p.is_null() { dlsym(h, b"nvmlDeviceGetCount\0".as_ptr() as *const c_char) } else { p }
            };
            let s_hdl = {
                let p = dlsym(h, b"nvmlDeviceGetHandleByIndex_v2\0".as_ptr() as *const c_char);
                if p.is_null() { dlsym(h, b"nvmlDeviceGetHandleByIndex\0".as_ptr() as *const c_char) } else { p }
            };
            let s_name = dlsym(h, b"nvmlDeviceGetName\0".as_ptr() as *const c_char);
            let s_mem = dlsym(h, b"nvmlDeviceGetMemoryInfo\0".as_ptr() as *const c_char);

            if !s_init.is_null() && !s_shut.is_null() && !s_cnt.is_null()
                && !s_hdl.is_null() && !s_name.is_null() && !s_mem.is_null()
            {
                let p_init: PfnInit = std::mem::transmute(s_init);
                let p_shut: PfnShutdown = std::mem::transmute(s_shut);
                let p_cnt: PfnGetCount = std::mem::transmute(s_cnt);
                let p_hdl: PfnGetHandle = std::mem::transmute(s_hdl);
                let p_name: PfnGetName = std::mem::transmute(s_name);
                let p_mem: PfnGetMem = std::mem::transmute(s_mem);

                if p_init() == 0 {
                    let mut count: u32 = 0;
                    if p_cnt(&mut count) == 0 && count > 0 {
                        for i in 0..count.min(32) {
                            let mut dev: *mut c_void = std::ptr::null_mut();
                            if p_hdl(i, &mut dev) == 0 && !dev.is_null() {
                                let mut nbuf = [0u8; 128];
                                let name = if p_name(dev, nbuf.as_mut_ptr(), 127) == 0 {
                                    let end = nbuf.iter().position(|&b| b == 0).unwrap_or(128);
                                    let s = String::from_utf8_lossy(&nbuf[..end]).trim().to_string();
                                    if s.is_empty() { format!("NVIDIA GPU {}", i) } else { s }
                                } else {
                                    format!("NVIDIA GPU {}", i)
                                };
                                let mut mem = NvmlMem { total: 0, free: 0, used: 0 };
                                let entry = if p_mem(dev, &mut mem) == 0 && mem.total > 0 {
                                    format!(
                                        "{} (VRAM={}, Free={})",
                                        name,
                                        fmt_vram_size(mem.total),
                                        fmt_vram_size(mem.free)
                                    )
                                } else {
                                    name
                                };
                                items.push(entry);
                                nvml_found += 1;
                            }
                        }
                    }
                    p_shut();
                }
            }
            dlclose(h);
        }

        // DRM sysfs scan for AMD / Intel / VirtIO / etc.
        if let Ok(entries) = fs::read_dir("/sys/class/drm") {
            for ent in entries.flatten() {
                let cname = ent.file_name().to_string_lossy().to_string();
                if !cname.starts_with("card") || cname.contains('-') {
                    continue;
                }
                let dev_dir = ent.path().join("device");
                let (Ok(ven_s), Ok(dev_s)) = (
                    fs::read_to_string(dev_dir.join("vendor")),
                    fs::read_to_string(dev_dir.join("device")),
                ) else {
                    continue;
                };
                let ven = ven_s.trim();
                let dev = dev_s.trim();
                let is_nvidia = ven.eq_ignore_ascii_case("0x10de");
                if nvml_found > 0 && is_nvidia {
                    continue;
                }
                let vname = match ven.to_ascii_lowercase().as_str() {
                    "0x1002" => Some("AMD"),
                    "0x10de" => Some("NVIDIA"),
                    "0x8086" => Some("Intel"),
                    "0x1af4" => Some("VirtIO"),
                    "0x15ad" => Some("VMware"),
                    "0x1414" => Some("Microsoft"),
                    _ => None,
                };
                let vram: u64 = fs::read_to_string(dev_dir.join("mem_info_vram_total"))
                    .ok()
                    .and_then(|s| s.trim().parse().ok())
                    .unwrap_or(0);
                let gtt: u64 = fs::read_to_string(dev_dir.join("mem_info_gtt_total"))
                    .ok()
                    .and_then(|s| s.trim().parse().ok())
                    .unwrap_or(0);
                let label = match vname {
                    Some(v) => format!("{} GPU ({})", v, cname),
                    None => cname,
                };
                let entry = if vram > 0 && gtt > 0 {
                    format!(
                        "{} (vendor={}, device={}, VRAM={}, Shared={})",
                        label, ven, dev, fmt_vram_size(vram), fmt_vram_size(gtt)
                    )
                } else if vram > 0 {
                    format!("{} (vendor={}, device={}, VRAM={})", label, ven, dev, fmt_vram_size(vram))
                } else if gtt > 0 {
                    format!("{} (vendor={}, device={}, Shared={})", label, ven, dev, fmt_vram_size(gtt))
                } else {
                    format!("{} (vendor={}, device={})", label, ven, dev)
                };
                items.push(entry);
            }
        }
        if items.is_empty() { "None".to_string() } else { items.join(" | ") }
    }
}

unsafe fn take_owned_cstr(p: *mut c_char, fallback: &str) -> String {
    if p.is_null() {
        return fallback.to_string();
    }
    let s = String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned();
    free(p as *mut c_void);
    s
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_os_info() -> *mut c_char {
    let arch = take_owned_cstr(flux_std_os_arch(), "unknown");
    let fam = take_owned_cstr(flux_std_os_family(), "unknown");
    let log_c = flux_std_os_cpu_count() as i32;
    #[cfg(windows)]
    let out = win_hw::os_info(&arch, &fam, log_c);
    #[cfg(not(windows))]
    let out = unix_hw::os_info(&arch, &fam, log_c);
    c_malloc_str(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_cpu_isa() -> *mut c_char {
    let mut vendor = [0 as c_char; 64];
    let mut brand = [0 as c_char; 128];
    let mut isa = [0 as c_char; 512];
    let (mut fam, mut model, mut step, mut mhz): (c_int, c_int, c_int, c_int) = (0, 0, 0, 0);
    flux_arch_probe_cpu(
        vendor.as_mut_ptr(),
        vendor.len(),
        brand.as_mut_ptr(),
        brand.len(),
        &mut fam,
        &mut model,
        &mut step,
        &mut mhz,
        isa.as_mut_ptr(),
        isa.len(),
    );
    let s = String::from_utf8_lossy(c_bytes_unchecked(isa.as_ptr())).into_owned();
    c_malloc_str(if s.is_empty() { "unknown" } else { &s })
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_cpu_info() -> *mut c_char {
    let arch = take_owned_cstr(flux_std_os_arch(), "unknown");
    let log_c = flux_std_os_cpu_count() as i32;
    #[cfg(windows)]
    let mut phys = win_hw::physical_cores();
    #[cfg(not(windows))]
    let mut phys = unix_hw::physical_cores();
    if phys <= 0 {
        phys = log_c;
    }

    let mut vendor = [0 as c_char; 64];
    let mut brand = [0 as c_char; 128];
    let mut isa = [0 as c_char; 512];
    let (mut fam, mut model, mut step, mut mhz): (c_int, c_int, c_int, c_int) = (0, 0, 0, 0);
    flux_arch_probe_cpu(
        vendor.as_mut_ptr(),
        vendor.len(),
        brand.as_mut_ptr(),
        brand.len(),
        &mut fam,
        &mut model,
        &mut step,
        &mut mhz,
        isa.as_mut_ptr(),
        isa.len(),
    );
    if mhz <= 0 {
        #[cfg(windows)]
        { mhz = win_hw::fallback_mhz(); }
        #[cfg(not(windows))]
        { mhz = unix_hw::fallback_mhz(); }
    }
    let v_str = String::from_utf8_lossy(c_bytes_unchecked(vendor.as_ptr())).into_owned();
    let b_str = String::from_utf8_lossy(c_bytes_unchecked(brand.as_ptr())).into_owned();
    let i_str = String::from_utf8_lossy(c_bytes_unchecked(isa.as_ptr())).into_owned();
    let out = format!(
        "Vendor={} | Model={} | Arch={} | Family={} | ModelId={} | Stepping={} | ClockMHz={} | Cores={} | Threads={} | ISA=[{}]",
        if v_str.is_empty() { "Unknown" } else { &v_str },
        if b_str.is_empty() { "Unknown CPU" } else { &b_str },
        arch,
        fam,
        model,
        step,
        mhz,
        phys,
        log_c,
        if i_str.is_empty() { "base" } else { &i_str }
    );
    c_malloc_str(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_mem_info() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str(&win_hw::mem_info());
    #[cfg(not(windows))]
    return c_malloc_str(&unix_hw::mem_info());
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_disks() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str(&win_hw::disks());
    #[cfg(not(windows))]
    return c_malloc_str(&unix_hw::disks());
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_usb_devices() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str(&win_hw::usb_devices());
    #[cfg(not(windows))]
    return c_malloc_str(&unix_hw::usb_devices());
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_net_adapters() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str(&win_hw::net_adapters());
    #[cfg(not(windows))]
    return c_malloc_str(&unix_hw::net_adapters());
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_gpu_devices() -> *mut c_char {
    #[cfg(windows)]
    return c_malloc_str(&win_hw::gpu_devices());
    #[cfg(not(windows))]
    return c_malloc_str(&unix_hw::gpu_devices());
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_hw_opt_flags(mode: *const c_char) -> *mut c_char {
    let arch = take_owned_cstr(flux_std_os_arch(), "unknown");
    let m_str = if mode.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(mode)).into_owned()
    };
    let is_native = matches!(m_str.as_str(), "native" | "host" | "max");
    let out = match arch.as_str() {
        "x86_64" => {
            if is_native {
                let isa = take_owned_cstr(flux_std_hw_cpu_isa(), "");
                if isa.contains("AVX512F") {
                    "-O3 -march=native -mtune=native -mavx512f -mavx2 -mfma"
                } else if isa.contains("AVX2") && isa.contains("FMA") {
                    "-O3 -march=native -mtune=native -mavx2 -mfma"
                } else {
                    "-O3 -march=native -mtune=native"
                }
            } else {
                "-O2 -march=x86-64-v2"
            }
        }
        "arm64" | "aarch64" => {
            if is_native { "-O3 -mcpu=native" } else { "-O2 -march=armv8-a" }
        }
        "riscv64" => {
            if is_native { "-O3 -mcpu=native" } else { "-O2 -march=rv64gc -mabi=lp64d" }
        }
        _ => if is_native { "-O3" } else { "-O2" },
    };
    c_malloc_str(out)
}
