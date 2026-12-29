//! NativeGfxStdLib — Native Win32 GDI double-buffered window driver on Windows, headless stub on POSIX (19 ABI symbols).

use std::ffi::c_char;

#[cfg(windows)]
mod win_gfx {
    use crate::ffi_alloc::c_bytes_unchecked;
    use crate::sys::time::{flux_std_datetime_monotonic_elapsed, flux_std_datetime_monotonic_now};
    use std::ffi::{c_char, c_int, c_void};
    use std::ptr;
    use std::sync::atomic::{AtomicI64, Ordering};
    use std::sync::{Mutex, OnceLock};
    use std::thread;
    use std::time::Duration;

    type Hwnd = *mut c_void;
    type Hdc = *mut c_void;
    type Hbitmap = *mut c_void;
    type Hbrush = *mut c_void;
    type Hpen = *mut c_void;
    type Hgdiobj = *mut c_void;
    type Hinstance = *mut c_void;
    type Hicon = *mut c_void;
    type Hcursor = *mut c_void;
    type Hmenu = *mut c_void;

    const WM_DESTROY: u32 = 0x0002;
    const WM_PAINT: u32 = 0x000F;
    const WM_CLOSE: u32 = 0x0010;
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_KEYDOWN: u32 = 0x0100;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_RBUTTONDOWN: u32 = 0x0204;

    const CS_VREDRAW: u32 = 0x0001;
    const CS_HREDRAW: u32 = 0x0002;
    const WS_OVERLAPPED: u32 = 0x0000_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_MINIMIZEBOX: u32 = 0x0002_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const SW_SHOW: c_int = 5;
    const SRCCOPY: u32 = 0x00CC_0020;
    const PM_REMOVE: u32 = 0x0001;
    const NULL_BRUSH: c_int = 5;
    const PS_SOLID: c_int = 0;
    const TRANSPARENT: c_int = 1;

    #[repr(C)]
    #[derive(Copy, Clone, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct PaintStruct {
        hdc: Hdc,
        f_erase: i32,
        rc_paint: Rect,
        f_restore: i32,
        f_inc_update: i32,
        rgb_reserved: [u8; 32],
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt: Point,
        l_private: u32,
    }

    #[repr(C)]
    struct WndClassExA {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
        cb_cls_extra: c_int,
        cb_wnd_extra: c_int,
        h_instance: Hinstance,
        h_icon: Hicon,
        h_cursor: Hcursor,
        hbr_background: Hbrush,
        lpsz_menu_name: *const c_char,
        lpsz_class_name: *const c_char,
        h_icon_sm: Hicon,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleA(name: *const c_char) -> Hinstance;
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExA(wc: *const WndClassExA) -> u16;
        fn LoadIconA(hinst: Hinstance, name: usize) -> Hicon;
        fn LoadCursorA(hinst: Hinstance, name: usize) -> Hcursor;
        fn AdjustWindowRect(rect: *mut Rect, style: u32, menu: i32) -> i32;
        fn CreateWindowExA(
            ex_style: u32,
            class_name: *const c_char,
            window_name: *const c_char,
            style: u32,
            x: c_int,
            y: c_int,
            w: c_int,
            h: c_int,
            parent: Hwnd,
            menu: Hmenu,
            inst: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn ShowWindow(hwnd: Hwnd, cmd: c_int) -> i32;
        fn UpdateWindow(hwnd: Hwnd) -> i32;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn GetDC(hwnd: Hwnd) -> Hdc;
        fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> c_int;
        fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
        fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
        fn PostQuitMessage(code: c_int);
        fn DefWindowProcA(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
        fn PeekMessageA(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
        fn PeekMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageA(msg: *const Msg) -> isize;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn FillRect(hdc: Hdc, rc: *const Rect, brush: Hbrush) -> c_int;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn GetStockObject(obj: c_int) -> Hgdiobj;
        fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
        fn CreateCompatibleBitmap(hdc: Hdc, cx: c_int, cy: c_int) -> Hbitmap;
        fn SelectObject(hdc: Hdc, obj: Hgdiobj) -> Hgdiobj;
        fn DeleteObject(obj: Hgdiobj) -> i32;
        fn DeleteDC(hdc: Hdc) -> i32;
        fn BitBlt(
            dst: Hdc, x: c_int, y: c_int, cx: c_int, cy: c_int,
            src: Hdc, x1: c_int, y1: c_int, rop: u32,
        ) -> i32;
        fn GdiFlush() -> i32;
        fn CreateSolidBrush(color: u32) -> Hbrush;
        fn CreatePen(style: c_int, width: c_int, color: u32) -> Hpen;
        fn Rectangle(hdc: Hdc, left: c_int, top: c_int, right: c_int, bottom: c_int) -> i32;
        fn MoveToEx(hdc: Hdc, x: c_int, y: c_int, pt: *mut Point) -> i32;
        fn LineTo(hdc: Hdc, x: c_int, y: c_int) -> i32;
        fn Ellipse(hdc: Hdc, left: c_int, top: c_int, right: c_int, bottom: c_int) -> i32;
        fn SetBkMode(hdc: Hdc, mode: c_int) -> c_int;
        fn SetTextColor(hdc: Hdc, color: u32) -> u32;
        fn TextOutA(hdc: Hdc, x: c_int, y: c_int, s: *const c_char, c: c_int) -> i32;
    }

    const MAX_GFX_WINDOWS: usize = 64;
    const CLASS_NAME: &[u8] = b"TheFluxNativeGfxClassRs\0";

    #[derive(Copy, Clone, Default)]
    struct GfxWin {
        hwnd: usize,
        win_dc: usize,
        mem_dc: usize,
        mem_bmp: usize,
        old_bmp: usize,
        width: i64,
        height: i64,
        is_closed: bool,
    }

    struct GfxState {
        wins: [GfxWin; MAX_GFX_WINDOWS],
        next_id: usize,
        class_registered: bool,
    }

    fn state() -> &'static Mutex<GfxState> {
        static ST: OnceLock<Mutex<GfxState>> = OnceLock::new();
        ST.get_or_init(|| {
            Mutex::new(GfxState {
                wins: [GfxWin::default(); MAX_GFX_WINDOWS],
                next_id: 1,
                class_registered: false,
            })
        })
    }

    static LAST_X: AtomicI64 = AtomicI64::new(0);
    static LAST_Y: AtomicI64 = AtomicI64::new(0);
    static LAST_KEY: AtomicI64 = AtomicI64::new(0);

    #[inline]
    fn rgb(r: i64, g: i64, b: i64) -> u32 {
        let rc = r.clamp(0, 255) as u32;
        let gc = g.clamp(0, 255) as u32;
        let bc = b.clamp(0, 255) as u32;
        rc | (gc << 8) | (bc << 16)
    }

    unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize {
        if msg == WM_PAINT {
            let mut ps = std::mem::zeroed::<PaintStruct>();
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Ok(st) = state().try_lock() {
                for w in &st.wins[1..] {
                    if w.hwnd == hwnd as usize && w.mem_dc != 0 {
                        BitBlt(
                            hdc, 0, 0, w.width as c_int, w.height as c_int,
                            w.mem_dc as Hdc, 0, 0, SRCCOPY,
                        );
                        break;
                    }
                }
            }
            EndPaint(hwnd, &ps);
            return 0;
        }
        if msg == WM_ERASEBKGND {
            return 1;
        }
        if msg == WM_CLOSE {
            if let Ok(mut st) = state().try_lock() {
                for w in &mut st.wins[1..] {
                    if w.hwnd == hwnd as usize {
                        w.is_closed = true;
                        break;
                    }
                }
            }
            DestroyWindow(hwnd);
            return 0;
        }
        if msg == WM_DESTROY {
            PostQuitMessage(0);
            return 0;
        }
        DefWindowProcA(hwnd, msg, wp, lp)
    }

    pub unsafe fn window_create(w: i64, h: i64, title: *const c_char) -> i64 {
        let mut st = state().lock().unwrap();
        let win_id = st.next_id;
        st.next_id += 1;
        if win_id >= MAX_GFX_WINDOWS {
            return 1;
        }
        if !st.class_registered {
            let wcex = WndClassExA {
                cb_size: std::mem::size_of::<WndClassExA>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfn_wnd_proc: wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: GetModuleHandleA(ptr::null()),
                h_icon: LoadIconA(ptr::null_mut(), 32512),
                h_cursor: LoadCursorA(ptr::null_mut(), 32512),
                hbr_background: GetStockObject(NULL_BRUSH),
                lpsz_menu_name: ptr::null(),
                lpsz_class_name: CLASS_NAME.as_ptr() as *const c_char,
                h_icon_sm: ptr::null_mut(),
            };
            RegisterClassExA(&wcex);
            st.class_registered = true;
        }
        let width = w.max(10) as c_int;
        let height = h.max(10) as c_int;
        let title_ptr = if !title.is_null() && *title != 0 {
            title
        } else {
            b"TheFlux Native Graphics\0".as_ptr() as *const c_char
        };
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE;
        let mut rc = Rect { left: 0, top: 0, right: width, bottom: height };
        AdjustWindowRect(&mut rc, style, 0);
        let hwnd = CreateWindowExA(
            0,
            CLASS_NAME.as_ptr() as *const c_char,
            title_ptr,
            style,
            100,
            100,
            rc.right - rc.left,
            rc.bottom - rc.top,
            ptr::null_mut(),
            ptr::null_mut(),
            GetModuleHandleA(ptr::null()),
            ptr::null_mut(),
        );
        if hwnd.is_null() {
            st.wins[win_id].width = width as i64;
            st.wins[win_id].height = height as i64;
            st.wins[win_id].is_closed = false;
            return win_id as i64;
        }
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let win_dc = GetDC(hwnd);
        let mem_dc = CreateCompatibleDC(win_dc);
        let mem_bmp = CreateCompatibleBitmap(win_dc, width, height);
        let old_bmp = SelectObject(mem_dc, mem_bmp);
        st.wins[win_id] = GfxWin {
            hwnd: hwnd as usize,
            win_dc: win_dc as usize,
            mem_dc: mem_dc as usize,
            mem_bmp: mem_bmp as usize,
            old_bmp: old_bmp as usize,
            width: width as i64,
            height: height as i64,
            is_closed: false,
        };
        drop(st);
        clear(win_id as i64, 30, 30, 35);
        window_flush(win_id as i64);
        win_id as i64
    }

    pub unsafe fn window_close(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 0;
        }
        let mut st = state().lock().unwrap();
        let w = &mut st.wins[win_id as usize];
        w.is_closed = true;
        if w.hwnd != 0 {
            SelectObject(w.mem_dc as Hdc, w.old_bmp as Hgdiobj);
            DeleteObject(w.mem_bmp as Hgdiobj);
            DeleteDC(w.mem_dc as Hdc);
            ReleaseDC(w.hwnd as Hwnd, w.win_dc as Hdc);
            let hwnd = w.hwnd as Hwnd;
            w.hwnd = 0;
            drop(st);
            DestroyWindow(hwnd);
        }
        1
    }

    pub unsafe fn window_flush(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 0;
        }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.hwnd == 0 {
            return 0;
        }
        BitBlt(w.win_dc as Hdc, 0, 0, w.width as c_int, w.height as c_int, w.mem_dc as Hdc, 0, 0, SRCCOPY);
        GdiFlush();
        UpdateWindow(w.hwnd as Hwnd);
        let mut msg = std::mem::zeroed::<Msg>();
        while PeekMessageW(&mut msg, w.hwnd as Hwnd, 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        1
    }

    pub unsafe fn clear(win_id: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.mem_dc == 0 { return 0; }
        let brush = CreateSolidBrush(rgb(r, g, b));
        let rc = Rect { left: 0, top: 0, right: w.width as i32, bottom: w.height as i32 };
        FillRect(w.mem_dc as Hdc, &rc, brush);
        DeleteObject(brush);
        1
    }

    pub unsafe fn fill_rect(win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.mem_dc == 0 { return 0; }
        let brush = CreateSolidBrush(rgb(r, g, b));
        let rc = Rect { left: x as i32, top: y as i32, right: (x + rw) as i32, bottom: (y + rh) as i32 };
        FillRect(w.mem_dc as Hdc, &rc, brush);
        DeleteObject(brush);
        1
    }

    pub unsafe fn draw_rect(win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.mem_dc == 0 { return 0; }
        let pen = CreatePen(PS_SOLID, 1, rgb(r, g, b));
        let old_pen = SelectObject(w.mem_dc as Hdc, pen);
        let old_brush = SelectObject(w.mem_dc as Hdc, GetStockObject(NULL_BRUSH));
        Rectangle(w.mem_dc as Hdc, x as c_int, y as c_int, (x + rw) as c_int, (y + rh) as c_int);
        SelectObject(w.mem_dc as Hdc, old_pen);
        SelectObject(w.mem_dc as Hdc, old_brush);
        DeleteObject(pen);
        1
    }

    pub unsafe fn draw_line(win_id: i64, x1: i64, y1: i64, x2: i64, y2: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.mem_dc == 0 { return 0; }
        let pen = CreatePen(PS_SOLID, 1, rgb(r, g, b));
        let old_pen = SelectObject(w.mem_dc as Hdc, pen);
        MoveToEx(w.mem_dc as Hdc, x1 as c_int, y1 as c_int, ptr::null_mut());
        LineTo(w.mem_dc as Hdc, x2 as c_int, y2 as c_int);
        SelectObject(w.mem_dc as Hdc, old_pen);
        DeleteObject(pen);
        1
    }

    pub unsafe fn draw_circle(win_id: i64, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.mem_dc == 0 { return 0; }
        let pen = CreatePen(PS_SOLID, 1, rgb(r, g, b));
        let old_pen = SelectObject(w.mem_dc as Hdc, pen);
        let old_brush = SelectObject(w.mem_dc as Hdc, GetStockObject(NULL_BRUSH));
        Ellipse(
            w.mem_dc as Hdc,
            (cx - radius) as c_int,
            (cy - radius) as c_int,
            (cx + radius) as c_int,
            (cy + radius) as c_int,
        );
        SelectObject(w.mem_dc as Hdc, old_pen);
        SelectObject(w.mem_dc as Hdc, old_brush);
        DeleteObject(pen);
        1
    }

    pub unsafe fn fill_circle(win_id: i64, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.mem_dc == 0 { return 0; }
        let color = rgb(r, g, b);
        let brush = CreateSolidBrush(color);
        let pen = CreatePen(PS_SOLID, 1, color);
        let old_brush = SelectObject(w.mem_dc as Hdc, brush);
        let old_pen = SelectObject(w.mem_dc as Hdc, pen);
        Ellipse(
            w.mem_dc as Hdc,
            (cx - radius) as c_int,
            (cy - radius) as c_int,
            (cx + radius) as c_int,
            (cy + radius) as c_int,
        );
        SelectObject(w.mem_dc as Hdc, old_brush);
        SelectObject(w.mem_dc as Hdc, old_pen);
        DeleteObject(brush);
        DeleteObject(pen);
        1
    }

    pub unsafe fn draw_text(win_id: i64, x: i64, y: i64, text: *const c_char, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed || w.mem_dc == 0 { return 0; }
        SetBkMode(w.mem_dc as Hdc, TRANSPARENT);
        SetTextColor(w.mem_dc as Hdc, rgb(r, g, b));
        let len = if text.is_null() { 0 } else { c_bytes_unchecked(text).len() };
        let sp = if text.is_null() { b"\0".as_ptr() as *const c_char } else { text };
        TextOutA(w.mem_dc as Hdc, x as c_int, y as c_int, sp, len as c_int);
        1
    }

    pub unsafe fn event_poll(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return -1; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed { return -1; }
        if w.hwnd == 0 { return 0; }
        let mut msg = std::mem::zeroed::<Msg>();
        while PeekMessageA(&mut msg, w.hwnd as Hwnd, 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_CLOSE || msg.message == WM_DESTROY {
                state().lock().unwrap().wins[win_id as usize].is_closed = true;
                return -1;
            } else if msg.message == WM_LBUTTONDOWN {
                LAST_X.store((msg.l_param & 0xFFFF) as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i64, Ordering::Relaxed);
                return 1;
            } else if msg.message == WM_RBUTTONDOWN {
                LAST_X.store((msg.l_param & 0xFFFF) as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i64, Ordering::Relaxed);
                return 2;
            } else if msg.message == WM_MOUSEMOVE {
                LAST_X.store((msg.l_param & 0xFFFF) as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i64, Ordering::Relaxed);
                return 3;
            } else if msg.message == WM_KEYDOWN {
                LAST_KEY.store(msg.w_param as i64, Ordering::Relaxed);
                return 4;
            }
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
        0
    }

    pub fn event_x() -> i64 { LAST_X.load(Ordering::Relaxed) }
    pub fn event_y() -> i64 { LAST_Y.load(Ordering::Relaxed) }
    pub fn event_key() -> i64 { LAST_KEY.load(Ordering::Relaxed) }

    pub fn window_closed(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 1; }
        if state().lock().unwrap().wins[win_id as usize].is_closed { 1 } else { 0 }
    }

    pub fn window_width(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 800; }
        state().lock().unwrap().wins[win_id as usize].width
    }

    pub fn window_height(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 600; }
        state().lock().unwrap().wins[win_id as usize].height
    }

    pub unsafe fn window_wait(win_id: i64, ms: i64) -> i64 {
        if std::env::var_os("FLUX_CI").is_some() {
            return 1;
        }
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let is_persistent = ms <= 0;
        let dur_ns = if ms > 0 { ms * 1_000_000 } else { 0 };
        let start_ns = flux_std_datetime_monotonic_now();
        loop {
            let w = state().lock().unwrap().wins[win_id as usize];
            if w.is_closed || w.hwnd == 0 {
                return 1;
            }
            if !is_persistent && flux_std_datetime_monotonic_elapsed(start_ns) >= dur_ns {
                break;
            }
            let mut msg = std::mem::zeroed::<Msg>();
            while PeekMessageW(&mut msg, w.hwnd as Hwnd, 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_CLOSE || msg.message == WM_DESTROY {
                    state().lock().unwrap().wins[win_id as usize].is_closed = true;
                    return 1;
                }
                if msg.message == WM_KEYDOWN && msg.w_param == 27 {
                    state().lock().unwrap().wins[win_id as usize].is_closed = true;
                    DestroyWindow(w.hwnd as Hwnd);
                    return 1;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if w.win_dc != 0 && w.mem_dc != 0 {
                BitBlt(w.win_dc as Hdc, 0, 0, w.width as c_int, w.height as c_int, w.mem_dc as Hdc, 0, 0, SRCCOPY);
                GdiFlush();
            }
            thread::sleep(Duration::from_millis(16));
        }
        1
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_window_create(w: i64, h: i64, title: *const c_char) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_create(w, h, title) }
    #[cfg(not(windows))]
    { let _ = (w, h, title); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_window_close(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_close(win_id) }
    #[cfg(not(windows))]
    { let _ = win_id; 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_window_flush(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_flush(win_id) }
    #[cfg(not(windows))]
    { let _ = win_id; 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_clear(win_id: i64, r: i64, g: i64, b: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::clear(win_id, r, g, b) }
    #[cfg(not(windows))]
    { let _ = (win_id, r, g, b); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_fill_rect(
    win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::fill_rect(win_id, x, y, rw, rh, r, g, b) }
    #[cfg(not(windows))]
    { let _ = (win_id, x, y, rw, rh, r, g, b); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_rect(
    win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_rect(win_id, x, y, rw, rh, r, g, b) }
    #[cfg(not(windows))]
    { let _ = (win_id, x, y, rw, rh, r, g, b); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_line(
    win_id: i64, x1: i64, y1: i64, x2: i64, y2: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_line(win_id, x1, y1, x2, y2, r, g, b) }
    #[cfg(not(windows))]
    { let _ = (win_id, x1, y1, x2, y2, r, g, b); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_circle(
    win_id: i64, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_circle(win_id, cx, cy, radius, r, g, b) }
    #[cfg(not(windows))]
    { let _ = (win_id, cx, cy, radius, r, g, b); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_fill_circle(
    win_id: i64, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::fill_circle(win_id, cx, cy, radius, r, g, b) }
    #[cfg(not(windows))]
    { let _ = (win_id, cx, cy, radius, r, g, b); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_text(
    win_id: i64, x: i64, y: i64, text: *const c_char, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_text(win_id, x, y, text, r, g, b) }
    #[cfg(not(windows))]
    { let _ = (win_id, x, y, text, r, g, b); 1 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_event_poll(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::event_poll(win_id) }
    #[cfg(not(windows))]
    { let _ = win_id; 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_event_x() -> i64 {
    #[cfg(windows)]
    { win_gfx::event_x() }
    #[cfg(not(windows))]
    { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_event_y() -> i64 {
    #[cfg(windows)]
    { win_gfx::event_y() }
    #[cfg(not(windows))]
    { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_event_key() -> i64 {
    #[cfg(windows)]
    { win_gfx::event_key() }
    #[cfg(not(windows))]
    { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_window_closed(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_closed(win_id) }
    #[cfg(not(windows))]
    { let _ = win_id; 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_window_width(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_width(win_id) }
    #[cfg(not(windows))]
    { let _ = win_id; 800 }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_window_height(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_height(win_id) }
    #[cfg(not(windows))]
    { let _ = win_id; 600 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_window_wait(win_id: i64, ms: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_wait(win_id, ms) }
    #[cfg(not(windows))]
    { let _ = (win_id, ms); 1 }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_export_html(_win_id: i64, _path: *const c_char) -> i64 { 1 }
