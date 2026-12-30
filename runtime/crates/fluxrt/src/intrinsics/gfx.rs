//! NativeGfxStdLib — Native Win32 GDI + SoftCanvas (Windows) and X11 (`dlopen("libX11.so.6")`) +
//! headless SoftCanvas framebuffer fallback (Linux/POSIX) — 19 ABI symbols.

use std::ffi::c_char;
use std::sync::{Mutex, OnceLock};

pub mod soft_canvas {
    use std::fs;
    use std::path::Path;

    #[derive(Clone)]
    pub struct SoftCanvas {
        pub width: i64,
        pub height: i64,
        pub title: String,
        /// Pixel buffer in little-endian BGRA/XRGB8888 (`0xFF_RR_GG_BB`).
        pub pixels: Vec<u32>,
    }

    #[inline]
    fn pack_rgb(r: i64, g: i64, b: i64) -> u32 {
        let rc = r.clamp(0, 255) as u32;
        let gc = g.clamp(0, 255) as u32;
        let bc = b.clamp(0, 255) as u32;
        0xFF00_0000 | (rc << 16) | (gc << 8) | bc
    }

    /// Compact 5x7 monochrome bitmap font for printable ASCII (`0x20..=0x7E`), rows top-to-bottom.
    fn glyph_5x7(ch: u8) -> [u8; 7] {
        match ch {
            b' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
            b'!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
            b'"' => [0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00],
            b'#' => [0x0A, 0x1F, 0x0A, 0x0A, 0x1F, 0x0A, 0x00],
            b'$' => [0x04, 0x0F, 0x14, 0x0E, 0x05, 0x1E, 0x04],
            b'%' => [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03],
            b'&' => [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D],
            b'\'' => [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
            b'(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
            b')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
            b'*' => [0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00],
            b'+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
            b',' => [0x00, 0x00, 0x00, 0x00, 0x04, 0x04, 0x08],
            b'-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
            b'.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
            b'/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
            b'0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
            b'1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
            b'2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
            b'3' => [0x1F, 0x02, 0x04, 0x06, 0x01, 0x11, 0x0E],
            b'4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
            b'5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
            b'6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
            b'7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
            b'8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
            b'9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
            b':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
            b';' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x08],
            b'<' => [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
            b'=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
            b'>' => [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
            b'?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
            b'@' => [0x0E, 0x11, 0x17, 0x15, 0x17, 0x10, 0x0F],
            b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
            b'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
            b'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
            b'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
            b'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
            b'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
            b'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
            b'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
            b'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
            b'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
            b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
            b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
            b'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
            b'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
            b'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
            b'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
            b'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
            b'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
            b'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
            b'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
            b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
            b'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
            b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
            b'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
            b'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
            b'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
            b'[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
            b'\\' => [0x10, 0x10, 0x08, 0x04, 0x02, 0x01, 0x01],
            b']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
            b'^' => [0x04, 0x0A, 0x11, 0x00, 0x00, 0x00, 0x00],
            b'_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
            b'`' => [0x08, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00],
            b'a' => [0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
            b'b' => [0x10, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x1E],
            b'c' => [0x00, 0x00, 0x0F, 0x10, 0x10, 0x10, 0x0F],
            b'd' => [0x01, 0x01, 0x0F, 0x11, 0x11, 0x11, 0x0F],
            b'e' => [0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E],
            b'f' => [0x06, 0x08, 0x1C, 0x08, 0x08, 0x08, 0x08],
            b'g' => [0x00, 0x00, 0x0F, 0x11, 0x0F, 0x01, 0x0E],
            b'h' => [0x10, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x11],
            b'i' => [0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E],
            b'j' => [0x02, 0x00, 0x06, 0x02, 0x02, 0x12, 0x0C],
            b'k' => [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12],
            b'l' => [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
            b'm' => [0x00, 0x00, 0x1A, 0x15, 0x15, 0x11, 0x11],
            b'n' => [0x00, 0x00, 0x1E, 0x11, 0x11, 0x11, 0x11],
            b'o' => [0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E],
            b'p' => [0x00, 0x00, 0x1E, 0x11, 0x1E, 0x10, 0x10],
            b'q' => [0x00, 0x00, 0x0F, 0x11, 0x0F, 0x01, 0x01],
            b'r' => [0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10],
            b's' => [0x00, 0x00, 0x0F, 0x10, 0x0E, 0x01, 0x1E],
            b't' => [0x08, 0x08, 0x1E, 0x08, 0x08, 0x09, 0x06],
            b'u' => [0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D],
            b'v' => [0x00, 0x00, 0x11, 0x11, 0x11, 0x0A, 0x04],
            b'w' => [0x00, 0x00, 0x11, 0x11, 0x15, 0x1B, 0x11],
            b'x' => [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11],
            b'y' => [0x00, 0x00, 0x11, 0x11, 0x0F, 0x01, 0x0E],
            b'z' => [0x00, 0x00, 0x1F, 0x02, 0x04, 0x08, 0x1F],
            b'{' => [0x02, 0x04, 0x04, 0x08, 0x04, 0x04, 0x02],
            b'|' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
            b'}' => [0x08, 0x04, 0x04, 0x02, 0x04, 0x04, 0x08],
            b'~' => [0x00, 0x00, 0x08, 0x15, 0x02, 0x00, 0x00],
            _ => [0x1F, 0x11, 0x15, 0x15, 0x15, 0x11, 0x1F],
        }
    }

    fn base64_encode(data: &[u8]) -> String {
        const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::with_capacity(((data.len() + 2) / 3) * 4);
        for chunk in data.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
            let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
            let n = (b0 << 16) | (b1 << 8) | b2;
            out.push(TBL[((n >> 18) & 0x3F) as usize] as char);
            out.push(TBL[((n >> 12) & 0x3F) as usize] as char);
            out.push(if chunk.len() > 1 { TBL[((n >> 6) & 0x3F) as usize] as char } else { '=' });
            out.push(if chunk.len() > 2 { TBL[(n & 0x3F) as usize] as char } else { '=' });
        }
        out
    }

    impl SoftCanvas {
        pub fn new(width: i64, height: i64, title: String) -> Self {
            let w = width.max(10);
            let h = height.max(10);
            Self {
                width: w,
                height: h,
                title,
                pixels: vec![0xFF1E_1E23; (w * h) as usize],
            }
        }

        #[inline]
        fn put_pixel(&mut self, x: i64, y: i64, px: u32) {
            if x >= 0 && y >= 0 && x < self.width && y < self.height {
                self.pixels[(y * self.width + x) as usize] = px;
            }
        }

        pub fn clear(&mut self, r: i64, g: i64, b: i64) {
            self.pixels.fill(pack_rgb(r, g, b));
        }

        pub fn fill_rect(&mut self, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64) {
            if rw <= 0 || rh <= 0 {
                return;
            }
            let px = pack_rgb(r, g, b);
            let x0 = x.max(0);
            let y0 = y.max(0);
            let x1 = (x + rw).min(self.width);
            let y1 = (y + rh).min(self.height);
            for yy in y0..y1 {
                let row = (yy * self.width) as usize;
                for xx in x0..x1 {
                    self.pixels[row + xx as usize] = px;
                }
            }
        }

        pub fn draw_rect(&mut self, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64) {
            if rw <= 0 || rh <= 0 {
                return;
            }
            let px = pack_rgb(r, g, b);
            let x1 = x + rw - 1;
            let y1 = y + rh - 1;
            for xx in x..=x1 {
                self.put_pixel(xx, y, px);
                self.put_pixel(xx, y1, px);
            }
            for yy in y..=y1 {
                self.put_pixel(x, yy, px);
                self.put_pixel(x1, yy, px);
            }
        }

        pub fn draw_line(&mut self, x1: i64, y1: i64, x2: i64, y2: i64, r: i64, g: i64, b: i64) {
            let px = pack_rgb(r, g, b);
            let mut cx = x1;
            let mut cy = y1;
            let dx = (x2 - x1).abs();
            let sx = if x1 < x2 { 1 } else { -1 };
            let dy = -(y2 - y1).abs();
            let sy = if y1 < y2 { 1 } else { -1 };
            let mut err = dx + dy;
            loop {
                self.put_pixel(cx, cy, px);
                if cx == x2 && cy == y2 {
                    break;
                }
                let e2 = 2 * err;
                if e2 >= dy {
                    if cx == x2 {
                        break;
                    }
                    err += dy;
                    cx += sx;
                }
                if e2 <= dx {
                    if cy == y2 {
                        break;
                    }
                    err += dx;
                    cy += sy;
                }
            }
        }

        pub fn draw_circle(&mut self, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64) {
            if radius < 0 {
                return;
            }
            let px = pack_rgb(r, g, b);
            let mut x = radius;
            let mut y = 0;
            let mut err = 1 - x;
            while x >= y {
                self.put_pixel(cx + x, cy + y, px);
                self.put_pixel(cx + y, cy + x, px);
                self.put_pixel(cx - y, cy + x, px);
                self.put_pixel(cx - x, cy + y, px);
                self.put_pixel(cx - x, cy - y, px);
                self.put_pixel(cx - y, cy - x, px);
                self.put_pixel(cx + y, cy - x, px);
                self.put_pixel(cx + x, cy - y, px);
                y += 1;
                if err < 0 {
                    err += 2 * y + 1;
                } else {
                    x -= 1;
                    err += 2 * (y - x) + 1;
                }
            }
        }

        pub fn fill_circle(&mut self, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64) {
            if radius < 0 {
                return;
            }
            let px = pack_rgb(r, g, b);
            let r2 = radius * radius;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx * dx + dy * dy <= r2 {
                        self.put_pixel(cx + dx, cy + dy, px);
                    }
                }
            }
        }

        pub fn draw_text(&mut self, x: i64, y: i64, text: &str, r: i64, g: i64, b: i64) {
            let px = pack_rgb(r, g, b);
            let mut cur_x = x;
            let mut cur_y = y;
            for ch in text.bytes() {
                if ch == b'\n' {
                    cur_x = x;
                    cur_y += 9;
                    continue;
                }
                let glyph = glyph_5x7(ch);
                for (row_idx, &bits) in glyph.iter().enumerate() {
                    for col in 0..5 {
                        if (bits & (1 << (4 - col))) != 0 {
                            self.put_pixel(cur_x + col, cur_y + row_idx as i64, px);
                        }
                    }
                }
                cur_x += 6;
            }
        }

        pub fn to_bmp_bytes(&self) -> Vec<u8> {
            let img_bytes = self.pixels.len() * 4;
            let file_size = 54 + img_bytes;
            let mut out = Vec::with_capacity(file_size);
            out.extend_from_slice(b"BM");
            out.extend_from_slice(&(file_size as u32).to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&54u32.to_le_bytes());
            out.extend_from_slice(&40u32.to_le_bytes());
            out.extend_from_slice(&(self.width as i32).to_le_bytes());
            out.extend_from_slice(&(-(self.height as i32)).to_le_bytes()); // top-down
            out.extend_from_slice(&1u16.to_le_bytes());
            out.extend_from_slice(&32u16.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&(img_bytes as u32).to_le_bytes());
            out.extend_from_slice(&2835i32.to_le_bytes());
            out.extend_from_slice(&2835i32.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            for &px in &self.pixels {
                out.extend_from_slice(&px.to_le_bytes());
            }
            out
        }

        pub fn export_html(&self, out_path: &str) -> bool {
            let p = Path::new(out_path);
            if out_path.trim().is_empty() {
                return false;
            }
            if let Some(parent) = p.parent() {
                if !parent.as_os_str().is_empty() {
                    let _ = fs::create_dir_all(parent);
                }
            }
            let b64 = base64_encode(&self.to_bmp_bytes());
            let title_esc = self
                .title
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let html = format!(
                "<!DOCTYPE html>\n<html lang=\"en\">\n<head><meta charset=\"utf-8\"><title>{}</title>\n\
                 <style>body{{margin:0;background:#111;display:flex;justify-content:center;align-items:center;min-height:100vh;}}\
                 canvas{{border:1px solid #333;image-rendering:pixelated;}}</style></head>\n\
                 <body><canvas id=\"flux\" width=\"{}\" height=\"{}\"></canvas>\n\
                 <script>\n\
                 const c = document.getElementById('flux'); const ctx = c.getContext('2d');\n\
                 const img = new Image(); img.onload = () => ctx.drawImage(img, 0, 0);\n\
                 img.src = 'data:image/bmp;base64,{}';\n\
                 </script></body></html>\n",
                title_esc, self.width, self.height, b64
            );
            fs::write(p, html).is_ok()
        }
    }
}

use soft_canvas::SoftCanvas;

const MAX_GFX_WINDOWS: usize = 64;

fn shadow_canvases() -> &'static Mutex<Vec<Option<SoftCanvas>>> {
    static TBL: OnceLock<Mutex<Vec<Option<SoftCanvas>>>> = OnceLock::new();
    TBL.get_or_init(|| Mutex::new(vec![None; MAX_GFX_WINDOWS]))
}

#[doc(hidden)]
pub fn gfx_debug_pixel(win_id: i64, x: i64, y: i64) -> Option<u32> {
    if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
        return None;
    }
    let tbl = shadow_canvases().lock().unwrap();
    let cv = tbl[win_id as usize].as_ref()?;
    if x < 0 || y < 0 || x >= cv.width || y >= cv.height {
        return None;
    }
    Some(cv.pixels[(y * cv.width + x) as usize])
}

#[cfg(windows)]
mod win_gfx {
    use super::{shadow_canvases, SoftCanvas, MAX_GFX_WINDOWS};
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
    const WM_KEYUP: u32 = 0x0101;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_RBUTTONDOWN: u32 = 0x0204;
    const WM_RBUTTONUP: u32 = 0x0205;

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
        let title_str = if !title.is_null() && *title != 0 {
            String::from_utf8_lossy(c_bytes_unchecked(title)).into_owned()
        } else {
            "TheFlux Native Graphics".to_string()
        };
        let width = w.max(10) as c_int;
        let height = h.max(10) as c_int;
        {
            let mut tbl = shadow_canvases().lock().unwrap();
            tbl[win_id] = Some(SoftCanvas::new(width as i64, height as i64, title_str));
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
        if w.is_closed {
            return 0;
        }
        if w.hwnd == 0 {
            return 1;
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
        if w.is_closed { return 0; }
        if let Some(cv) = &mut shadow_canvases().lock().unwrap()[win_id as usize] {
            cv.clear(r, g, b);
        }
        if w.mem_dc == 0 { return 1; }
        let brush = CreateSolidBrush(rgb(r, g, b));
        let rc = Rect { left: 0, top: 0, right: w.width as i32, bottom: w.height as i32 };
        FillRect(w.mem_dc as Hdc, &rc, brush);
        DeleteObject(brush);
        1
    }

    pub unsafe fn fill_rect(win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed { return 0; }
        if let Some(cv) = &mut shadow_canvases().lock().unwrap()[win_id as usize] {
            cv.fill_rect(x, y, rw, rh, r, g, b);
        }
        if w.mem_dc == 0 { return 1; }
        let brush = CreateSolidBrush(rgb(r, g, b));
        let rc = Rect { left: x as i32, top: y as i32, right: (x + rw) as i32, bottom: (y + rh) as i32 };
        FillRect(w.mem_dc as Hdc, &rc, brush);
        DeleteObject(brush);
        1
    }

    pub unsafe fn draw_rect(win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS { return 0; }
        let w = state().lock().unwrap().wins[win_id as usize];
        if w.is_closed { return 0; }
        if let Some(cv) = &mut shadow_canvases().lock().unwrap()[win_id as usize] {
            cv.draw_rect(x, y, rw, rh, r, g, b);
        }
        if w.mem_dc == 0 { return 1; }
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
        if w.is_closed { return 0; }
        if let Some(cv) = &mut shadow_canvases().lock().unwrap()[win_id as usize] {
            cv.draw_line(x1, y1, x2, y2, r, g, b);
        }
        if w.mem_dc == 0 { return 1; }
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
        if w.is_closed { return 0; }
        if let Some(cv) = &mut shadow_canvases().lock().unwrap()[win_id as usize] {
            cv.draw_circle(cx, cy, radius, r, g, b);
        }
        if w.mem_dc == 0 { return 1; }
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
        if w.is_closed { return 0; }
        if let Some(cv) = &mut shadow_canvases().lock().unwrap()[win_id as usize] {
            cv.fill_circle(cx, cy, radius, r, g, b);
        }
        if w.mem_dc == 0 { return 1; }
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
        if w.is_closed { return 0; }
        if let Some(cv) = &mut shadow_canvases().lock().unwrap()[win_id as usize] {
            let txt = if text.is_null() { "" } else { &String::from_utf8_lossy(c_bytes_unchecked(text)) };
            cv.draw_text(x, y, txt, r, g, b);
        }
        if w.mem_dc == 0 { return 1; }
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
                LAST_X.store((msg.l_param & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                return 1;
            } else if msg.message == WM_RBUTTONDOWN {
                LAST_X.store((msg.l_param & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                return 2;
            } else if msg.message == WM_MOUSEMOVE {
                LAST_X.store((msg.l_param & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                return 3;
            } else if msg.message == WM_KEYDOWN {
                LAST_KEY.store(msg.w_param as i64, Ordering::Relaxed);
                return 4;
            } else if msg.message == WM_KEYUP {
                LAST_KEY.store(msg.w_param as i64, Ordering::Relaxed);
                return 5;
            } else if msg.message == WM_LBUTTONUP {
                LAST_X.store((msg.l_param & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                return 6;
            } else if msg.message == WM_RBUTTONUP {
                LAST_X.store((msg.l_param & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                LAST_Y.store(((msg.l_param >> 16) & 0xFFFF) as i16 as i64, Ordering::Relaxed);
                return 7;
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

#[cfg(not(windows))]
mod posix_gfx {
    use super::{shadow_canvases, SoftCanvas, MAX_GFX_WINDOWS};
    use crate::ffi_alloc::c_bytes_unchecked;
    use crate::sys::time::{flux_std_datetime_monotonic_elapsed, flux_std_datetime_monotonic_now};
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
    use std::ptr;
    use std::sync::atomic::{AtomicI64, Ordering};
    use std::sync::{Mutex, OnceLock};
    use std::thread;
    use std::time::Duration;

    const RTLD_LAZY: c_int = 1;
    const KEY_PRESS: c_int = 2;
    const KEY_RELEASE: c_int = 3;
    const BUTTON_PRESS: c_int = 4;
    const BUTTON_RELEASE: c_int = 5;
    const MOTION_NOTIFY: c_int = 6;
    const EXPOSE: c_int = 12;
    const DESTROY_NOTIFY: c_int = 17;
    const CLIENT_MESSAGE: c_int = 33;
    const ZPIXMAP: c_int = 2;

    const EVENT_MASK: c_long =
        (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 6) | (1 << 15) | (1 << 17);

    extern "C" {
        fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn malloc(size: usize) -> *mut c_void;
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct XKeyEvent {
        type_id: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut c_void,
        window: c_ulong,
        root: c_ulong,
        subwindow: c_ulong,
        time: c_ulong,
        x: c_int,
        y: c_int,
        x_root: c_int,
        y_root: c_int,
        state: c_uint,
        keycode: c_uint,
        same_screen: c_int,
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct XButtonEvent {
        type_id: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut c_void,
        window: c_ulong,
        root: c_ulong,
        subwindow: c_ulong,
        time: c_ulong,
        x: c_int,
        y: c_int,
        x_root: c_int,
        y_root: c_int,
        state: c_uint,
        button: c_uint,
        same_screen: c_int,
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct XMotionEvent {
        type_id: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut c_void,
        window: c_ulong,
        root: c_ulong,
        subwindow: c_ulong,
        time: c_ulong,
        x: c_int,
        y: c_int,
        x_root: c_int,
        y_root: c_int,
        state: c_uint,
        is_hint: c_char,
        same_screen: c_int,
    }

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct XClientMessageEvent {
        type_id: c_int,
        serial: c_ulong,
        send_event: c_int,
        display: *mut c_void,
        window: c_ulong,
        message_type: c_ulong,
        format: c_int,
        data: [c_long; 5],
    }

    #[repr(C)]
    union RawXEvent {
        type_id: c_int,
        key: XKeyEvent,
        button: XButtonEvent,
        motion: XMotionEvent,
        client: XClientMessageEvent,
        _pad: [c_long; 24],
    }

    struct X11Api {
        open_display: unsafe extern "C" fn(*const c_char) -> *mut c_void,
        default_screen: unsafe extern "C" fn(*mut c_void) -> c_int,
        root_window: unsafe extern "C" fn(*mut c_void, c_int) -> c_ulong,
        black_pixel: unsafe extern "C" fn(*mut c_void, c_int) -> c_ulong,
        create_simple_window: unsafe extern "C" fn(
            *mut c_void, c_ulong, c_int, c_int, c_uint, c_uint, c_uint, c_ulong, c_ulong,
        ) -> c_ulong,
        store_name: unsafe extern "C" fn(*mut c_void, c_ulong, *const c_char) -> c_int,
        select_input: unsafe extern "C" fn(*mut c_void, c_ulong, c_long) -> c_int,
        intern_atom: unsafe extern "C" fn(*mut c_void, *const c_char, c_int) -> c_ulong,
        set_wm_protocols: unsafe extern "C" fn(*mut c_void, c_ulong, *mut c_ulong, c_int) -> c_int,
        map_window: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int,
        destroy_window: unsafe extern "C" fn(*mut c_void, c_ulong) -> c_int,
        close_display: unsafe extern "C" fn(*mut c_void) -> c_int,
        default_visual: unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void,
        default_depth: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
        default_gc: unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void,
        create_image: unsafe extern "C" fn(
            *mut c_void, *mut c_void, c_uint, c_int, c_int, *mut c_char, c_uint, c_uint, c_int, c_int,
        ) -> *mut c_void,
        put_image: unsafe extern "C" fn(
            *mut c_void, c_ulong, *mut c_void, *mut c_void, c_int, c_int, c_int, c_int, c_uint, c_uint,
        ) -> c_int,
        destroy_image: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
        flush: unsafe extern "C" fn(*mut c_void) -> c_int,
        pending: unsafe extern "C" fn(*mut c_void) -> c_int,
        next_event: unsafe extern "C" fn(*mut c_void, *mut RawXEvent) -> c_int,
        lookup_keysym: unsafe extern "C" fn(*mut XKeyEvent, c_int) -> c_ulong,
    }

    unsafe fn sym<T: Copy>(h: *mut c_void, name: &[u8]) -> Option<T> {
        let p = dlsym(h, name.as_ptr() as *const c_char);
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute_copy(&p))
        }
    }

    fn load_x11() -> Option<&'static X11Api> {
        static API: OnceLock<Option<X11Api>> = OnceLock::new();
        API.get_or_init(|| unsafe {
            let mut h = dlopen(b"libX11.so.6\0".as_ptr() as *const c_char, RTLD_LAZY);
            if h.is_null() {
                h = dlopen(b"libX11.so\0".as_ptr() as *const c_char, RTLD_LAZY);
            }
            if h.is_null() {
                return None;
            }
            if let Some(init_threads) = sym::<unsafe extern "C" fn() -> c_int>(h, b"XInitThreads\0") {
                let _ = init_threads();
            }
            Some(X11Api {
                open_display: sym(h, b"XOpenDisplay\0")?,
                default_screen: sym(h, b"XDefaultScreen\0")?,
                root_window: sym(h, b"XRootWindow\0")?,
                black_pixel: sym(h, b"XBlackPixel\0")?,
                create_simple_window: sym(h, b"XCreateSimpleWindow\0")?,
                store_name: sym(h, b"XStoreName\0")?,
                select_input: sym(h, b"XSelectInput\0")?,
                intern_atom: sym(h, b"XInternAtom\0")?,
                set_wm_protocols: sym(h, b"XSetWMProtocols\0")?,
                map_window: sym(h, b"XMapWindow\0")?,
                destroy_window: sym(h, b"XDestroyWindow\0")?,
                close_display: sym(h, b"XCloseDisplay\0")?,
                default_visual: sym(h, b"XDefaultVisual\0")?,
                default_depth: sym(h, b"XDefaultDepth\0")?,
                default_gc: sym(h, b"XDefaultGC\0")?,
                create_image: sym(h, b"XCreateImage\0")?,
                put_image: sym(h, b"XPutImage\0")?,
                destroy_image: sym(h, b"XDestroyImage\0"),
                flush: sym(h, b"XFlush\0")?,
                pending: sym(h, b"XPending\0")?,
                next_event: sym(h, b"XNextEvent\0")?,
                lookup_keysym: sym(h, b"XLookupKeysym\0")?,
            })
        })
        .as_ref()
    }

    #[derive(Copy, Clone, Default)]
    struct PosixWin {
        dpy: usize,
        window: c_ulong,
        wm_delete: c_ulong,
        depth: c_int,
        width: i64,
        height: i64,
        is_closed: bool,
    }

    struct PosixState {
        wins: [PosixWin; MAX_GFX_WINDOWS],
        next_id: usize,
    }

    fn state() -> &'static Mutex<PosixState> {
        static ST: OnceLock<Mutex<PosixState>> = OnceLock::new();
        ST.get_or_init(|| {
            Mutex::new(PosixState {
                wins: [PosixWin::default(); MAX_GFX_WINDOWS],
                next_id: 1,
            })
        })
    }

    static LAST_X: AtomicI64 = AtomicI64::new(0);
    static LAST_Y: AtomicI64 = AtomicI64::new(0);
    static LAST_KEY: AtomicI64 = AtomicI64::new(0);

    fn keysym_to_vk(ks: c_ulong) -> i64 {
        match ks {
            0xFF0D => 13, // Return -> ENTER
            0xFF1B => 27, // Escape -> ESC
            0xFF08 => 8,  // BackSpace -> BACKSPACE
            0xFF09 => 9,  // Tab -> TAB
            0xFF51 => 37, // Left
            0xFF52 => 38, // Up
            0xFF53 => 39, // Right
            0xFF54 => 40, // Down
            0x0020..=0x007E => {
                let c = ks as u8;
                if c.is_ascii_lowercase() { c.to_ascii_uppercase() as i64 } else { c as i64 }
            }
            _ => ks as i64,
        }
    }

    unsafe fn present_x11(api: &X11Api, pw: PosixWin, cv: &SoftCanvas) {
        if pw.dpy == 0 || pw.window == 0 || (pw.depth != 24 && pw.depth != 32) {
            return;
        }
        let dpy = pw.dpy as *mut c_void;
        let scr = (api.default_screen)(dpy);
        let vis = (api.default_visual)(dpy, scr);
        let gc = (api.default_gc)(dpy, scr);
        let nbytes = cv.pixels.len() * 4;
        let buf = malloc(nbytes);
        if buf.is_null() {
            return;
        }
        ptr::copy_nonoverlapping(cv.pixels.as_ptr() as *const u8, buf as *mut u8, nbytes);
        let ximg = (api.create_image)(
            dpy,
            vis,
            pw.depth as c_uint,
            ZPIXMAP,
            0,
            buf as *mut c_char,
            cv.width as c_uint,
            cv.height as c_uint,
            32,
            0,
        );
        if !ximg.is_null() {
            (api.put_image)(
                dpy,
                pw.window,
                gc,
                ximg,
                0,
                0,
                0,
                0,
                cv.width as c_uint,
                cv.height as c_uint,
            );
            if let Some(destroy_fn) = api.destroy_image {
                destroy_fn(ximg);
            }
            (api.flush)(dpy);
        }
    }

    pub unsafe fn window_create(w: i64, h: i64, title: *const c_char) -> i64 {
        let width = w.max(10);
        let height = h.max(10);
        let title_str = if !title.is_null() && *title != 0 {
            String::from_utf8_lossy(c_bytes_unchecked(title)).into_owned()
        } else {
            "TheFlux Native Graphics".to_string()
        };
        let mut st = state().lock().unwrap();
        let win_id = st.next_id;
        st.next_id += 1;
        if win_id >= MAX_GFX_WINDOWS {
            return 1;
        }
        {
            let mut tbl = shadow_canvases().lock().unwrap();
            tbl[win_id] = Some(SoftCanvas::new(width, height, title_str.clone()));
        }
        let mut pw = PosixWin {
            width,
            height,
            is_closed: false,
            ..PosixWin::default()
        };
        let has_display = std::env::var("DISPLAY").map(|v| !v.trim().is_empty()).unwrap_or(false);
        if has_display {
            if let Some(api) = load_x11() {
                let dpy = (api.open_display)(ptr::null());
                if !dpy.is_null() {
                    let scr = (api.default_screen)(dpy);
                    let root = (api.root_window)(dpy, scr);
                    let black = (api.black_pixel)(dpy, scr);
                    let depth = (api.default_depth)(dpy, scr);
                    let xwin = (api.create_simple_window)(
                        dpy,
                        root,
                        100,
                        100,
                        width as c_uint,
                        height as c_uint,
                        0,
                        black,
                        black,
                    );
                    if xwin != 0 {
                        let ctitle = std::ffi::CString::new(title_str).unwrap_or_default();
                        (api.store_name)(dpy, xwin, ctitle.as_ptr());
                        (api.select_input)(dpy, xwin, EVENT_MASK);
                        let mut wm_del = (api.intern_atom)(dpy, b"WM_DELETE_WINDOW\0".as_ptr() as *const c_char, 0);
                        if wm_del != 0 {
                            (api.set_wm_protocols)(dpy, xwin, &mut wm_del, 1);
                        }
                        (api.map_window)(dpy, xwin);
                        (api.flush)(dpy);
                        pw.dpy = dpy as usize;
                        pw.window = xwin;
                        pw.wm_delete = wm_del;
                        pw.depth = depth;
                    } else {
                        (api.close_display)(dpy);
                    }
                }
            }
        }
        st.wins[win_id] = pw;
        drop(st);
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
        let dpy = w.dpy;
        let xwin = w.window;
        w.dpy = 0;
        w.window = 0;
        drop(st);
        if dpy != 0 {
            if let Some(api) = load_x11() {
                if xwin != 0 {
                    (api.destroy_window)(dpy as *mut c_void, xwin);
                }
                (api.flush)(dpy as *mut c_void);
                (api.close_display)(dpy as *mut c_void);
            }
        }
        1
    }

    pub unsafe fn window_flush(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 0;
        }
        let pw = state().lock().unwrap().wins[win_id as usize];
        if pw.is_closed {
            return 0;
        }
        if pw.dpy != 0 && pw.window != 0 {
            if let Some(api) = load_x11() {
                let tbl = shadow_canvases().lock().unwrap();
                if let Some(cv) = tbl[win_id as usize].as_ref() {
                    present_x11(api, pw, cv);
                }
            }
        }
        1
    }

    pub unsafe fn draw_op<F>(win_id: i64, op: F) -> i64
    where
        F: FnOnce(&mut SoftCanvas),
    {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 0;
        }
        if state().lock().unwrap().wins[win_id as usize].is_closed {
            return 0;
        }
        let mut tbl = shadow_canvases().lock().unwrap();
        if let Some(cv) = tbl[win_id as usize].as_mut() {
            op(cv);
            1
        } else {
            0
        }
    }

    pub unsafe fn event_poll(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return -1;
        }
        let pw = state().lock().unwrap().wins[win_id as usize];
        if pw.is_closed {
            return -1;
        }
        if pw.dpy == 0 {
            return 0;
        }
        let Some(api) = load_x11() else {
            return 0;
        };
        let dpy = pw.dpy as *mut c_void;
        while (api.pending)(dpy) > 0 {
            let mut ev = RawXEvent { _pad: [0; 24] };
            (api.next_event)(dpy, &mut ev);
            match ev.type_id {
                CLIENT_MESSAGE => {
                    if ev.client.data[0] as c_ulong == pw.wm_delete {
                        state().lock().unwrap().wins[win_id as usize].is_closed = true;
                        return -1;
                    }
                }
                DESTROY_NOTIFY => {
                    state().lock().unwrap().wins[win_id as usize].is_closed = true;
                    return -1;
                }
                EXPOSE => {
                    let tbl = shadow_canvases().lock().unwrap();
                    if let Some(cv) = tbl[win_id as usize].as_ref() {
                        present_x11(api, pw, cv);
                    }
                }
                BUTTON_PRESS => {
                    LAST_X.store(ev.button.x as i64, Ordering::Relaxed);
                    LAST_Y.store(ev.button.y as i64, Ordering::Relaxed);
                    if ev.button.button == 3 {
                        return 2;
                    }
                    return 1;
                }
                BUTTON_RELEASE => {
                    LAST_X.store(ev.button.x as i64, Ordering::Relaxed);
                    LAST_Y.store(ev.button.y as i64, Ordering::Relaxed);
                    if ev.button.button == 3 {
                        return 7;
                    }
                    return 6;
                }
                MOTION_NOTIFY => {
                    LAST_X.store(ev.motion.x as i64, Ordering::Relaxed);
                    LAST_Y.store(ev.motion.y as i64, Ordering::Relaxed);
                    return 3;
                }
                KEY_PRESS => {
                    let ks = (api.lookup_keysym)(&mut ev.key, 0);
                    LAST_KEY.store(keysym_to_vk(ks), Ordering::Relaxed);
                    return 4;
                }
                KEY_RELEASE => {
                    let ks = (api.lookup_keysym)(&mut ev.key, 0);
                    LAST_KEY.store(keysym_to_vk(ks), Ordering::Relaxed);
                    return 5;
                }
                _ => {}
            }
        }
        0
    }

    pub fn event_x() -> i64 { LAST_X.load(Ordering::Relaxed) }
    pub fn event_y() -> i64 { LAST_Y.load(Ordering::Relaxed) }
    pub fn event_key() -> i64 { LAST_KEY.load(Ordering::Relaxed) }

    pub fn window_closed(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 1;
        }
        if state().lock().unwrap().wins[win_id as usize].is_closed { 1 } else { 0 }
    }

    pub fn window_width(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 800;
        }
        state().lock().unwrap().wins[win_id as usize].width
    }

    pub fn window_height(win_id: i64) -> i64 {
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 600;
        }
        state().lock().unwrap().wins[win_id as usize].height
    }

    pub unsafe fn window_wait(win_id: i64, ms: i64) -> i64 {
        if std::env::var_os("FLUX_CI").is_some() {
            return 1;
        }
        if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS {
            return 0;
        }
        let is_persistent = ms <= 0;
        let dur_ns = if ms > 0 { ms * 1_000_000 } else { 0 };
        let start_ns = flux_std_datetime_monotonic_now();
        loop {
            let pw = state().lock().unwrap().wins[win_id as usize];
            if pw.is_closed || pw.dpy == 0 {
                return 1;
            }
            if !is_persistent && flux_std_datetime_monotonic_elapsed(start_ns) >= dur_ns {
                break;
            }
            let ev = event_poll(win_id);
            if ev == -1 || (ev == 4 && event_key() == 27) {
                window_close(win_id);
                return 1;
            }
            window_flush(win_id);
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
    { posix_gfx::window_create(w, h, title) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_window_close(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_close(win_id) }
    #[cfg(not(windows))]
    { posix_gfx::window_close(win_id) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_window_flush(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_flush(win_id) }
    #[cfg(not(windows))]
    { posix_gfx::window_flush(win_id) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_clear(win_id: i64, r: i64, g: i64, b: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::clear(win_id, r, g, b) }
    #[cfg(not(windows))]
    { posix_gfx::draw_op(win_id, |cv| cv.clear(r, g, b)) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_fill_rect(
    win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::fill_rect(win_id, x, y, rw, rh, r, g, b) }
    #[cfg(not(windows))]
    { posix_gfx::draw_op(win_id, |cv| cv.fill_rect(x, y, rw, rh, r, g, b)) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_rect(
    win_id: i64, x: i64, y: i64, rw: i64, rh: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_rect(win_id, x, y, rw, rh, r, g, b) }
    #[cfg(not(windows))]
    { posix_gfx::draw_op(win_id, |cv| cv.draw_rect(x, y, rw, rh, r, g, b)) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_line(
    win_id: i64, x1: i64, y1: i64, x2: i64, y2: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_line(win_id, x1, y1, x2, y2, r, g, b) }
    #[cfg(not(windows))]
    { posix_gfx::draw_op(win_id, |cv| cv.draw_line(x1, y1, x2, y2, r, g, b)) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_circle(
    win_id: i64, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_circle(win_id, cx, cy, radius, r, g, b) }
    #[cfg(not(windows))]
    { posix_gfx::draw_op(win_id, |cv| cv.draw_circle(cx, cy, radius, r, g, b)) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_fill_circle(
    win_id: i64, cx: i64, cy: i64, radius: i64, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::fill_circle(win_id, cx, cy, radius, r, g, b) }
    #[cfg(not(windows))]
    { posix_gfx::draw_op(win_id, |cv| cv.fill_circle(cx, cy, radius, r, g, b)) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_draw_text(
    win_id: i64, x: i64, y: i64, text: *const c_char, r: i64, g: i64, b: i64,
) -> i64 {
    #[cfg(windows)]
    { win_gfx::draw_text(win_id, x, y, text, r, g, b) }
    #[cfg(not(windows))]
    {
        let s = if text.is_null() {
            String::new()
        } else {
            String::from_utf8_lossy(crate::ffi_alloc::c_bytes_unchecked(text)).into_owned()
        };
        posix_gfx::draw_op(win_id, |cv| cv.draw_text(x, y, &s, r, g, b))
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_event_poll(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::event_poll(win_id) }
    #[cfg(not(windows))]
    { posix_gfx::event_poll(win_id) }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_event_x() -> i64 {
    #[cfg(windows)]
    { win_gfx::event_x() }
    #[cfg(not(windows))]
    { posix_gfx::event_x() }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_event_y() -> i64 {
    #[cfg(windows)]
    { win_gfx::event_y() }
    #[cfg(not(windows))]
    { posix_gfx::event_y() }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_event_key() -> i64 {
    #[cfg(windows)]
    { win_gfx::event_key() }
    #[cfg(not(windows))]
    { posix_gfx::event_key() }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_window_closed(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_closed(win_id) }
    #[cfg(not(windows))]
    { posix_gfx::window_closed(win_id) }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_window_width(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_width(win_id) }
    #[cfg(not(windows))]
    { posix_gfx::window_width(win_id) }
}

#[no_mangle]
pub extern "C" fn flux_std_gfx_window_height(win_id: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_height(win_id) }
    #[cfg(not(windows))]
    { posix_gfx::window_height(win_id) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_window_wait(win_id: i64, ms: i64) -> i64 {
    #[cfg(windows)]
    { win_gfx::window_wait(win_id, ms) }
    #[cfg(not(windows))]
    { posix_gfx::window_wait(win_id, ms) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_gfx_export_html(win_id: i64, path: *const c_char) -> i64 {
    if win_id <= 0 || win_id as usize >= MAX_GFX_WINDOWS || path.is_null() {
        return 0;
    }
    let out_path = String::from_utf8_lossy(crate::ffi_alloc::c_bytes_unchecked(path)).into_owned();
    let tbl = shadow_canvases().lock().unwrap();
    if let Some(cv) = tbl[win_id as usize].as_ref() {
        if cv.export_html(&out_path) { 1 } else { 0 }
    } else {
        0
    }
}
