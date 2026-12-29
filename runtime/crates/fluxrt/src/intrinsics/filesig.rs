//! FileSignatureStdLib runtime: CRC-32 IEEE, MD5, SHA-1, SHA-256, HMAC-MD5, HMAC-SHA256,
//! magic bytes & file type detection (9 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str};
use std::ffi::c_char;
use std::fs::File;
use std::io::Read;

unsafe fn open_sig_candidate(path: *const c_char) -> Option<File> {
    if path.is_null() || *path == 0 {
        return None;
    }
    let p = String::from_utf8_lossy(c_bytes_unchecked(path)).into_owned();
    if let Ok(f) = File::open(&p) {
        return Some(f);
    }
    let base = p.rsplit(['/', '\\']).next().unwrap_or(&p);
    File::open(format!("flux/{}", base)).ok()
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_crc32(path: *const c_char) -> i64 {
    let Some(mut f) = open_sig_candidate(path) else {
        return 0;
    };
    let mut tab = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if (c & 1) != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        tab[i as usize] = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    let mut buf = [0u8; 65536];
    while let Ok(n) = f.read(&mut buf) {
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            crc = tab[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
        }
    }
    (crc ^ 0xFFFF_FFFF) as i64
}

// --- MD5 RFC 1321 ---
struct Md5Ctx {
    state: [u32; 4],
    count: u64,
    buf: [u8; 64],
}

impl Md5Ctx {
    fn new() -> Self {
        Self {
            state: [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476],
            count: 0,
            buf: [0; 64],
        }
    }

    fn transform(state: &mut [u32; 4], block: &[u8; 64]) {
        let mut x = [0u32; 16];
        for i in 0..16 {
            x[i] = u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        let (mut a, mut b, mut c, mut d) = (state[0], state[1], state[2], state[3]);

        macro_rules! ff {
            ($a:expr, $b:expr, $c:expr, $d:expr, $x:expr, $s:expr, $ac:expr) => {
                $a = $a.wrapping_add(($b & $c) | ((!$b) & $d)).wrapping_add($x).wrapping_add($ac);
                $a = $a.rotate_left($s).wrapping_add($b);
            };
        }
        macro_rules! gg {
            ($a:expr, $b:expr, $c:expr, $d:expr, $x:expr, $s:expr, $ac:expr) => {
                $a = $a.wrapping_add(($b & $d) | ($c & (!$d))).wrapping_add($x).wrapping_add($ac);
                $a = $a.rotate_left($s).wrapping_add($b);
            };
        }
        macro_rules! hh {
            ($a:expr, $b:expr, $c:expr, $d:expr, $x:expr, $s:expr, $ac:expr) => {
                $a = $a.wrapping_add($b ^ $c ^ $d).wrapping_add($x).wrapping_add($ac);
                $a = $a.rotate_left($s).wrapping_add($b);
            };
        }
        macro_rules! ii {
            ($a:expr, $b:expr, $c:expr, $d:expr, $x:expr, $s:expr, $ac:expr) => {
                $a = $a.wrapping_add($c ^ ($b | (!$d))).wrapping_add($x).wrapping_add($ac);
                $a = $a.rotate_left($s).wrapping_add($b);
            };
        }

        ff!(a, b, c, d, x[ 0],  7, 0xd76aa478); ff!(d, a, b, c, x[ 1], 12, 0xe8c7b756);
        ff!(c, d, a, b, x[ 2], 17, 0x242070db); ff!(b, c, d, a, x[ 3], 22, 0xc1bdceee);
        ff!(a, b, c, d, x[ 4],  7, 0xf57c0faf); ff!(d, a, b, c, x[ 5], 12, 0x4787c62a);
        ff!(c, d, a, b, x[ 6], 17, 0xa8304613); ff!(b, c, d, a, x[ 7], 22, 0xfd469501);
        ff!(a, b, c, d, x[ 8],  7, 0x698098d8); ff!(d, a, b, c, x[ 9], 12, 0x8b44f7af);
        ff!(c, d, a, b, x[10], 17, 0xffff5bb1); ff!(b, c, d, a, x[11], 22, 0x895cd7be);
        ff!(a, b, c, d, x[12],  7, 0x6b901122); ff!(d, a, b, c, x[13], 12, 0xfd987193);
        ff!(c, d, a, b, x[14], 17, 0xa679438e); ff!(b, c, d, a, x[15], 22, 0x49b40821);

        gg!(a, b, c, d, x[ 1],  5, 0xf61e2562); gg!(d, a, b, c, x[ 6],  9, 0xc040b340);
        gg!(c, d, a, b, x[11], 14, 0x265e5a51); gg!(b, c, d, a, x[ 0], 20, 0xe9b6c7aa);
        gg!(a, b, c, d, x[ 5],  5, 0xd62f105d); gg!(d, a, b, c, x[10],  9, 0x02441453);
        gg!(c, d, a, b, x[15], 14, 0xd8a1e681); gg!(b, c, d, a, x[ 4], 20, 0xe7d3fbc8);
        gg!(a, b, c, d, x[ 9],  5, 0x21e1cde6); gg!(d, a, b, c, x[14],  9, 0xc33707d6);
        gg!(c, d, a, b, x[ 3], 14, 0xf4d50d87); gg!(b, c, d, a, x[ 8], 20, 0x455a14ed);
        gg!(a, b, c, d, x[13],  5, 0xa9e3e905); gg!(d, a, b, c, x[ 2],  9, 0xfcefa3f8);
        gg!(c, d, a, b, x[ 7], 14, 0x676f02d9); gg!(b, c, d, a, x[12], 20, 0x8d2a4c8a);

        hh!(a, b, c, d, x[ 5],  4, 0xfffa3942); hh!(d, a, b, c, x[ 8], 11, 0x8771f681);
        hh!(c, d, a, b, x[11], 16, 0x6d9d6122); hh!(b, c, d, a, x[14], 23, 0xfde5380c);
        hh!(a, b, c, d, x[ 1],  4, 0xa4beea44); hh!(d, a, b, c, x[ 4], 11, 0x4bdecfa9);
        hh!(c, d, a, b, x[ 7], 16, 0xf6bb4b60); hh!(b, c, d, a, x[10], 23, 0xbebfbc70);
        hh!(a, b, c, d, x[13],  4, 0x289b7ec6); hh!(d, a, b, c, x[ 0], 11, 0xeaa127fa);
        hh!(c, d, a, b, x[ 3], 16, 0xd4ef3085); hh!(b, c, d, a, x[ 6], 23, 0x04881d05);
        hh!(a, b, c, d, x[ 9],  4, 0xd9d4d039); hh!(d, a, b, c, x[12], 11, 0xe6db99e5);
        hh!(c, d, a, b, x[15], 16, 0x1fa27cf8); hh!(b, c, d, a, x[ 2], 23, 0xc4ac5665);

        ii!(a, b, c, d, x[ 0],  6, 0xf4292244); ii!(d, a, b, c, x[ 7], 10, 0x432aff97);
        ii!(c, d, a, b, x[14], 15, 0xab9423a7); ii!(b, c, d, a, x[ 5], 21, 0xfc93a039);
        ii!(a, b, c, d, x[12],  6, 0x655b59c3); ii!(d, a, b, c, x[ 3], 10, 0x8f0ccc92);
        ii!(c, d, a, b, x[10], 15, 0xffeff47d); ii!(b, c, d, a, x[ 1], 21, 0x85845dd1);
        ii!(a, b, c, d, x[ 8],  6, 0x6fa87e4f); ii!(d, a, b, c, x[15], 10, 0xfe2ce6e0);
        ii!(c, d, a, b, x[ 6], 15, 0xa3014314); ii!(b, c, d, a, x[13], 21, 0x4e0811a1);
        ii!(a, b, c, d, x[ 4],  6, 0xf7537e82); ii!(d, a, b, c, x[11], 10, 0xbd3af235);
        ii!(c, d, a, b, x[ 2], 15, 0x2ad7d2bb); ii!(b, c, d, a, x[ 9], 21, 0xeb86d391);

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
    }

    fn update(&mut self, data: &[u8]) {
        let mut idx = ((self.count >> 3) & 0x3F) as usize;
        self.count = self.count.wrapping_add((data.len() as u64) << 3);
        let mut i = 0;
        let part = 64 - idx;
        if data.len() >= part {
            self.buf[idx..64].copy_from_slice(&data[..part]);
            let block = self.buf;
            Self::transform(&mut self.state, &block);
            i = part;
            while i + 64 <= data.len() {
                let b: [u8; 64] = data[i..i + 64].try_into().unwrap();
                Self::transform(&mut self.state, &b);
                i += 64;
            }
            idx = 0;
        }
        let rem = data.len() - i;
        self.buf[idx..idx + rem].copy_from_slice(&data[i..]);
    }

    fn finalize(mut self) -> [u8; 16] {
        let bits = self.count.to_le_bytes();
        let idx = ((self.count >> 3) & 0x3F) as usize;
        let pad_len = if idx < 56 { 56 - idx } else { 120 - idx };
        let mut pad = [0u8; 64];
        pad[0] = 0x80;
        self.update(&pad[..pad_len]);
        self.update(&bits);
        let mut out = [0u8; 16];
        for i in 0..4 {
            out[i * 4..i * 4 + 4].copy_from_slice(&self.state[i].to_le_bytes());
        }
        out
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_md5(path: *const c_char) -> *mut c_char {
    let Some(mut f) = open_sig_candidate(path) else {
        return c_malloc_str("");
    };
    let mut ctx = Md5Ctx::new();
    let mut buf = [0u8; 65536];
    while let Ok(n) = f.read(&mut buf) {
        if n == 0 { break; }
        ctx.update(&buf[..n]);
    }
    c_malloc_str(&bytes_to_hex(&ctx.finalize()))
}

// --- SHA-1 FIPS 180-1 ---
struct Sha1Ctx {
    state: [u32; 5],
    count: u64,
    buf: [u8; 64],
}

impl Sha1Ctx {
    fn new() -> Self {
        Self {
            state: [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476, 0xc3d2_e1f0],
            count: 0,
            buf: [0; 64],
        }
    }

    fn transform(state: &mut [u32; 5], block: &[u8; 64]) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (state[0], state[1], state[2], state[3], state[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5a82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ed9_eba1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1b_bcdcu32),
                _ => (b ^ c ^ d, 0xca62_c1d6u32),
            };
            let temp = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
    }

    fn update(&mut self, data: &[u8]) {
        let mut idx = ((self.count / 8) % 64) as usize;
        self.count = self.count.wrapping_add((data.len() as u64) * 8);
        let mut i = 0;
        let part = 64 - idx;
        if data.len() >= part {
            self.buf[idx..64].copy_from_slice(&data[..part]);
            let block = self.buf;
            Self::transform(&mut self.state, &block);
            i = part;
            while i + 64 <= data.len() {
                let b: [u8; 64] = data[i..i + 64].try_into().unwrap();
                Self::transform(&mut self.state, &b);
                i += 64;
            }
            idx = 0;
        }
        let rem = data.len() - i;
        self.buf[idx..idx + rem].copy_from_slice(&data[i..]);
    }

    fn finalize(mut self) -> [u8; 20] {
        let bits = self.count.to_be_bytes();
        let idx = ((self.count / 8) % 64) as usize;
        let pad_len = if idx < 56 { 56 - idx } else { 120 - idx };
        let mut pad = [0u8; 64];
        pad[0] = 0x80;
        self.update(&pad[..pad_len]);
        self.update(&bits);
        let mut out = [0u8; 20];
        for i in 0..5 {
            out[i * 4..i * 4 + 4].copy_from_slice(&self.state[i].to_be_bytes());
        }
        out
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_sha1(path: *const c_char) -> *mut c_char {
    let Some(mut f) = open_sig_candidate(path) else {
        return c_malloc_str("");
    };
    let mut ctx = Sha1Ctx::new();
    let mut buf = [0u8; 65536];
    while let Ok(n) = f.read(&mut buf) {
        if n == 0 { break; }
        ctx.update(&buf[..n]);
    }
    c_malloc_str(&bytes_to_hex(&ctx.finalize()))
}

// --- SHA-256 FIPS 180-4 ---
struct Sha256Ctx {
    state: [u32; 8],
    count: u64,
    buf: [u8; 64],
}

const K256: [u32; 64] = [
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
];

impl Sha256Ctx {
    fn new() -> Self {
        Self {
            state: [
                0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0xa54f_f53a,
                0x510e_527f, 0x9b05_688c, 0x1f83_d9ab, 0x5be0_cd19,
            ],
            count: 0,
            buf: [0; 64],
        }
    }

    fn transform(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut m = [0u32; 64];
        for i in 0..16 {
            m[i] = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = m[i - 15].rotate_right(7) ^ m[i - 15].rotate_right(18) ^ (m[i - 15] >> 3);
            let s1 = m[i - 2].rotate_right(17) ^ m[i - 2].rotate_right(19) ^ (m[i - 2] >> 10);
            m[i] = s1.wrapping_add(m[i - 7]).wrapping_add(s0).wrapping_add(m[i - 16]);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..64 {
            let ep1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h.wrapping_add(ep1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(m[i]);
            let ep0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = ep0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    fn update(&mut self, data: &[u8]) {
        let mut idx = ((self.count / 8) % 64) as usize;
        self.count = self.count.wrapping_add((data.len() as u64) * 8);
        let mut i = 0;
        let part = 64 - idx;
        if data.len() >= part {
            self.buf[idx..64].copy_from_slice(&data[..part]);
            let block = self.buf;
            Self::transform(&mut self.state, &block);
            i = part;
            while i + 64 <= data.len() {
                let b: [u8; 64] = data[i..i + 64].try_into().unwrap();
                Self::transform(&mut self.state, &b);
                i += 64;
            }
            idx = 0;
        }
        let rem = data.len() - i;
        self.buf[idx..idx + rem].copy_from_slice(&data[i..]);
    }

    fn finalize(mut self) -> [u8; 32] {
        let bits = self.count.to_be_bytes();
        let idx = ((self.count / 8) % 64) as usize;
        let pad_len = if idx < 56 { 56 - idx } else { 120 - idx };
        let mut pad = [0u8; 64];
        pad[0] = 0x80;
        self.update(&pad[..pad_len]);
        self.update(&bits);
        let mut out = [0u8; 32];
        for i in 0..8 {
            out[i * 4..i * 4 + 4].copy_from_slice(&self.state[i].to_be_bytes());
        }
        out
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_sha256(path: *const c_char) -> *mut c_char {
    let Some(mut f) = open_sig_candidate(path) else {
        return c_malloc_str("");
    };
    let mut ctx = Sha256Ctx::new();
    let mut buf = [0u8; 65536];
    while let Ok(n) = f.read(&mut buf) {
        if n == 0 { break; }
        ctx.update(&buf[..n]);
    }
    c_malloc_str(&bytes_to_hex(&ctx.finalize()))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_hmac_sha256(
    path: *const c_char,
    key: *const c_char,
) -> *mut c_char {
    let kb = if key.is_null() { &[][..] } else { c_bytes_unchecked(key) };
    let mut k0 = [0u8; 64];
    if kb.len() > 64 {
        let mut kctx = Sha256Ctx::new();
        kctx.update(kb);
        k0[..32].copy_from_slice(&kctx.finalize());
    } else {
        k0[..kb.len()].copy_from_slice(kb);
    }
    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    for i in 0..64 {
        ipad[i] = k0[i] ^ 0x36;
        opad[i] = k0[i] ^ 0x5c;
    }
    let Some(mut f) = open_sig_candidate(path) else {
        return c_malloc_str("");
    };
    let mut inner = Sha256Ctx::new();
    inner.update(&ipad);
    let mut buf = [0u8; 65536];
    while let Ok(n) = f.read(&mut buf) {
        if n == 0 { break; }
        inner.update(&buf[..n]);
    }
    let ih = inner.finalize();
    let mut outer = Sha256Ctx::new();
    outer.update(&opad);
    outer.update(&ih);
    c_malloc_str(&bytes_to_hex(&outer.finalize()))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_hmac_md5(
    path: *const c_char,
    key: *const c_char,
) -> *mut c_char {
    let kb = if key.is_null() { &[][..] } else { c_bytes_unchecked(key) };
    let mut k0 = [0u8; 64];
    if kb.len() > 64 {
        let mut kctx = Md5Ctx::new();
        kctx.update(kb);
        k0[..16].copy_from_slice(&kctx.finalize());
    } else {
        k0[..kb.len()].copy_from_slice(kb);
    }
    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    for i in 0..64 {
        ipad[i] = k0[i] ^ 0x36;
        opad[i] = k0[i] ^ 0x5c;
    }
    let Some(mut f) = open_sig_candidate(path) else {
        return c_malloc_str("");
    };
    let mut inner = Md5Ctx::new();
    inner.update(&ipad);
    let mut buf = [0u8; 65536];
    while let Ok(n) = f.read(&mut buf) {
        if n == 0 { break; }
        inner.update(&buf[..n]);
    }
    let ih = inner.finalize();
    let mut outer = Md5Ctx::new();
    outer.update(&opad);
    outer.update(&ih);
    c_malloc_str(&bytes_to_hex(&outer.finalize()))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_magic_bytes(
    path: *const c_char,
    num_bytes: i64,
) -> *mut c_char {
    if num_bytes <= 0 {
        return c_malloc_str("");
    }
    let Some(mut f) = open_sig_candidate(path) else {
        return c_malloc_str("");
    };
    let mut buf = vec![0u8; num_bytes as usize];
    let n = f.read(&mut buf).unwrap_or(0);
    c_malloc_str(&bytes_to_hex(&buf[..n]))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_detect_type(path: *const c_char) -> *mut c_char {
    let Some(mut f) = open_sig_candidate(path) else {
        return c_malloc_str("unknown");
    };
    let mut head = [0u8; 512];
    let n = f.read(&mut head).unwrap_or(0);
    let h = &head[..n];
    let kind = if n == 0 {
        "empty"
    } else if h.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if h.starts_with(b"%PDF") {
        "pdf"
    } else if h.starts_with(b"\x00asm") {
        "wasm"
    } else if h.starts_with(b"PK\x03\x04") || h.starts_with(b"PK\x05\x06") {
        "zip"
    } else if h.starts_with(b"\xff\xd8\xff") {
        "jpeg"
    } else if h.starts_with(b"GIF87a") || h.starts_with(b"GIF89a") {
        "gif"
    } else if h.starts_with(b"\x7fELF") {
        "elf"
    } else if h.starts_with(b"MZ") {
        "exe"
    } else if h.starts_with(b"\x1f\x8b") {
        "gzip"
    } else if h.contains(&0) {
        "binary"
    } else {
        "text"
    };
    c_malloc_str(kind)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_file_is_binary(path: *const c_char) -> i64 {
    let Some(mut f) = open_sig_candidate(path) else {
        return 0;
    };
    let mut head = [0u8; 1024];
    let n = f.read(&mut head).unwrap_or(0);
    if head[..n].contains(&0) { 1 } else { 0 }
}
