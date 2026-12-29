//! OS-backed memory readability probe & immortal TLS region cache.
//!
//! Exports: `flux_register_immortal_region`, `flux_is_readable_ptr`, `flux_is_immortal_ptr`.

use std::ffi::c_void;

#[cfg(windows)]
mod platform {
    use std::cell::RefCell;
    use std::ffi::c_void;

    const MEM_COMMIT: u32 = 0x1000;
    const MEM_IMAGE: u32 = 0x100_0000;
    const PAGE_NOACCESS: u32 = 0x01;
    const PAGE_READONLY: u32 = 0x02;
    const PAGE_READWRITE: u32 = 0x04;
    const PAGE_WRITECOPY: u32 = 0x08;
    const PAGE_EXECUTE_READ: u32 = 0x20;
    const PAGE_EXECUTE_READWRITE: u32 = 0x40;
    const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;
    const PAGE_GUARD: u32 = 0x100;

    #[repr(C)]
    struct MemoryBasicInformation {
        base_address: *mut c_void,
        allocation_base: *mut c_void,
        allocation_protect: u32,
        #[cfg(target_pointer_width = "64")]
        partition_id: u16,
        region_size: usize,
        state: u32,
        protect: u32,
        type_: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn VirtualQuery(
            lp_address: *const c_void,
            lp_buffer: *mut MemoryBasicInformation,
            dw_length: usize,
        ) -> usize;
    }

    #[derive(Copy, Clone)]
    struct Region {
        base: usize,
        end: usize,
    }

    struct ImmortalCache {
        regions: Vec<Region>,
        last_base: usize,
        last_end: usize,
    }

    impl ImmortalCache {
        fn new() -> Self {
            Self {
                regions: Vec::with_capacity(64),
                last_base: 0,
                last_end: 0,
            }
        }

        fn register(&mut self, b: usize, e: usize) {
            if e <= b {
                return;
            }
            if b >= self.last_base && e <= self.last_end {
                return;
            }
            for r in &mut self.regions {
                if b >= r.base && e <= r.end {
                    self.last_base = r.base;
                    self.last_end = r.end;
                    return;
                }
                if b <= r.end && e >= r.base {
                    if b < r.base {
                        r.base = b;
                    }
                    if e > r.end {
                        r.end = e;
                    }
                    self.last_base = r.base;
                    self.last_end = r.end;
                    return;
                }
            }
            if self.regions.len() >= 65536 {
                return;
            }
            self.regions.push(Region { base: b, end: e });
            self.last_base = b;
            self.last_end = e;
        }

        fn contains(&mut self, u: usize, end: usize, swap_mru: bool) -> bool {
            if u >= self.last_base && end <= self.last_end {
                return true;
            }
            for i in 0..self.regions.len() {
                let r = self.regions[i];
                if u >= r.base && end <= r.end {
                    self.last_base = r.base;
                    self.last_end = r.end;
                    if swap_mru && i > 0 {
                        self.regions.swap(0, i);
                    }
                    return true;
                }
            }
            false
        }
    }

    thread_local! {
        static CACHE: RefCell<ImmortalCache> = RefCell::new(ImmortalCache::new());
    }

    pub unsafe fn register_immortal(base: *const c_void, size: usize) {
        if base.is_null() || size == 0 {
            return;
        }
        let b = base as usize;
        let e = b.wrapping_add(size);
        if e <= b {
            return;
        }
        CACHE.with(|c| c.borrow_mut().register(b, e));
    }

    pub unsafe fn is_immortal(p: *const c_void, size: usize) -> bool {
        if p.is_null() || size == 0 {
            return false;
        }
        let u = p as usize;
        if u < 0x10000 || u > 0x0000_7fff_ffff_ffff {
            return false;
        }
        let end = match u.checked_add(size) {
            Some(e) if e - 1 <= 0x0000_7fff_ffff_ffff => e,
            _ => return false,
        };
        CACHE.with(|c| c.borrow_mut().contains(u, end, false))
    }

    pub unsafe fn is_readable(p: *const c_void, size: usize) -> bool {
        if p.is_null() || size == 0 {
            return false;
        }
        let u = p as usize;
        if u < 0x10000 || u > 0x0000_7fff_ffff_ffff {
            return false;
        }
        let end = match u.checked_add(size) {
            Some(e) if e - 1 <= 0x0000_7fff_ffff_ffff => e,
            _ => return false,
        };
        if CACHE.with(|c| c.borrow_mut().contains(u, end, true)) {
            return true;
        }

        let mut cur = u;
        while cur < end {
            let mut mbi = std::mem::zeroed::<MemoryBasicInformation>();
            if VirtualQuery(
                cur as *const c_void,
                &mut mbi,
                std::mem::size_of::<MemoryBasicInformation>(),
            ) == 0
            {
                return false;
            }
            if mbi.state != MEM_COMMIT {
                return false;
            }
            if (mbi.protect & (PAGE_GUARD | PAGE_NOACCESS)) != 0 {
                return false;
            }
            let prot = mbi.protect & 0xFF;
            if prot != PAGE_READONLY
                && prot != PAGE_READWRITE
                && prot != PAGE_WRITECOPY
                && prot != PAGE_EXECUTE_READ
                && prot != PAGE_EXECUTE_READWRITE
                && prot != PAGE_EXECUTE_WRITECOPY
            {
                return false;
            }
            let region_base = mbi.base_address as usize;
            let region_end = region_base.wrapping_add(mbi.region_size);
            if region_end <= cur {
                return false;
            }
            if mbi.type_ == MEM_IMAGE && mbi.region_size >= 4096 {
                register_immortal(region_base as *const c_void, mbi.region_size);
            }
            cur = region_end;
        }
        true
    }
}

#[cfg(not(windows))]
mod platform {
    use std::ffi::{c_int, c_long, c_void};
    use std::sync::atomic::{AtomicUsize, Ordering};

    const MS_ASYNC: c_int = 1;
    #[cfg(target_os = "linux")]
    const SC_PAGESIZE: c_int = 30;
    #[cfg(target_os = "macos")]
    const SC_PAGESIZE: c_int = 29;
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    const SC_PAGESIZE: c_int = 30;

    extern "C" {
        fn sysconf(name: c_int) -> c_long;
        fn msync(addr: *mut c_void, len: usize, flags: c_int) -> c_int;
    }

    static PAGE_SIZE: AtomicUsize = AtomicUsize::new(0);

    pub unsafe fn register_immortal(_base: *const c_void, _size: usize) {}

    pub unsafe fn is_immortal(p: *const c_void, size: usize) -> bool {
        if p.is_null() || size == 0 {
            return false;
        }
        let u = p as usize;
        if u < 0x10000 || u > 0x0000_7fff_ffff_ffff {
            return false;
        }
        match u.checked_add(size) {
            Some(e) => e - 1 <= 0x0000_7fff_ffff_ffff,
            None => false,
        }
    }

    pub unsafe fn is_readable(p: *const c_void, size: usize) -> bool {
        if p.is_null() || size == 0 {
            return false;
        }
        let u = p as usize;
        if u < 0x10000 || u > 0x0000_7fff_ffff_ffff {
            return false;
        }
        let end = match u.checked_add(size) {
            Some(e) if e - 1 <= 0x0000_7fff_ffff_ffff => e,
            _ => return false,
        };
        let mut ps = PAGE_SIZE.load(Ordering::Relaxed);
        if ps == 0 {
            let v = sysconf(SC_PAGESIZE);
            ps = if v > 0 { v as usize } else { 4096 };
            PAGE_SIZE.store(ps, Ordering::Relaxed);
        }
        let page_start = u & !(ps - 1);
        let check_len = end - page_start;
        msync(page_start as *mut c_void, check_len, MS_ASYNC) == 0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_register_immortal_region(base: *const c_void, size: usize) {
    platform::register_immortal(base, size);
}

#[no_mangle]
pub unsafe extern "C" fn flux_is_readable_ptr(p: *const c_void, size: usize) -> bool {
    platform::is_readable(p, size)
}

#[no_mangle]
pub unsafe extern "C" fn flux_is_immortal_ptr(p: *const c_void, size: usize) -> bool {
    platform::is_immortal(p, size)
}
