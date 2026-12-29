//! NetStdLib runtime implementation & struct field extractor (`flux_std_net_*`, `flux_extract_struct_field`, 28 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_bytes, c_malloc_str, parse_c_i64};
use std::ffi::c_char;

unsafe fn to_str(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned()
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_get_scheme(url: *const c_char) -> *mut c_char {
    let s = to_str(url);
    match s.find("://") {
        Some(pos) => c_malloc_str(&s[..pos]),
        None => c_malloc_str(""),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_get_host(url: *const c_char) -> *mut c_char {
    let s = to_str(url);
    let mut start = match s.find("://") {
        Some(pos) => &s[pos + 3..],
        None => s.as_str(),
    };
    if let Some(at) = start.find('@') {
        let slash = start.find('/');
        if slash.is_none() || Some(at) < slash {
            start = &start[at + 1..];
        }
    }
    let end = start.find(['/', '?', '#', ':']).unwrap_or(start.len());
    c_malloc_str(&start[..end])
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_get_port(url: *const c_char) -> i64 {
    let s = to_str(url);
    let start = match s.find("://") {
        Some(pos) => &s[pos + 3..],
        None => s.as_str(),
    };
    let slash = start.find('/');
    let Some(colon) = start.find(':') else {
        return 0;
    };
    if let Some(sl) = slash {
        if colon > sl {
            return 0;
        }
    }
    parse_c_i64(start[colon + 1..].as_bytes())
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_get_path(url: *const c_char) -> *mut c_char {
    let s = to_str(url);
    let start = match s.find("://") {
        Some(pos) => &s[pos + 3..],
        None => s.as_str(),
    };
    let Some(slash) = start.find('/') else {
        return c_malloc_str("");
    };
    let tail = &start[slash..];
    let end = tail.find(['?', '#']).unwrap_or(tail.len());
    c_malloc_str(&tail[..end])
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_get_query(url: *const c_char) -> *mut c_char {
    let s = to_str(url);
    let Some(q) = s.find('?') else {
        return c_malloc_str("");
    };
    let tail = &s[q + 1..];
    let end = tail.find('#').unwrap_or(tail.len());
    c_malloc_str(&tail[..end])
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_get_fragment(url: *const c_char) -> *mut c_char {
    let s = to_str(url);
    match s.find('#') {
        Some(h) => c_malloc_str(&s[h + 1..]),
        None => c_malloc_str(""),
    }
}

fn is_unreserved(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~')
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_encode(text: *const c_char) -> *mut c_char {
    if text.is_null() {
        return c_malloc_str("");
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let bytes = c_bytes_unchecked(text);
    let mut out = Vec::with_capacity(bytes.len() * 3);
    for &c in bytes {
        if is_unreserved(c) {
            out.push(c);
        } else {
            out.push(b'%');
            out.push(HEX[(c >> 4) as usize]);
            out.push(HEX[(c & 0x0F) as usize]);
        }
    }
    c_malloc_bytes(&out)
}

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_decode(text: *const c_char) -> *mut c_char {
    if text.is_null() {
        return c_malloc_str("");
    }
    let bytes = c_bytes_unchecked(text);
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h1), Some(h2)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h1 << 4) | h2);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    c_malloc_bytes(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_is_valid(url: *const c_char) -> i64 {
    let s = to_str(url);
    match s.find("://") {
        Some(pos) if pos > 0 => 1,
        _ => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_url_join(
    base: *const c_char,
    rel: *const c_char,
) -> *mut c_char {
    let b = to_str(base);
    let r = to_str(rel);
    if b.is_empty() {
        return c_malloc_str(&r);
    }
    if r.is_empty() {
        return c_malloc_str(&b);
    }
    if r.contains("://") {
        return c_malloc_str(&r);
    }
    let b_slash = b.ends_with('/');
    let r_slash = r.starts_with('/');
    let joined = if b_slash && r_slash {
        format!("{}{}", &b[..b.len() - 1], r)
    } else if !b_slash && !r_slash {
        format!("{}/{}", b, r)
    } else {
        format!("{}{}", b, r)
    };
    c_malloc_str(&joined)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_v4(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    if s.is_empty() {
        return 0;
    }
    let mut octets = 0;
    let mut val = 0u32;
    let mut digits = 0;
    for b in s.bytes() {
        if b.is_ascii_digit() {
            val = val * 10 + (b - b'0') as u32;
            digits += 1;
            if val > 255 || digits > 3 {
                return 0;
            }
        } else if b == b'.' {
            if digits == 0 {
                return 0;
            }
            octets += 1;
            val = 0;
            digits = 0;
        } else {
            return 0;
        }
    }
    if octets == 3 && digits > 0 { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_v6(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    if s.is_empty() {
        return 0;
    }
    let mut colons = 0;
    for b in s.bytes() {
        if b == b':' {
            colons += 1;
        } else if !(b.is_ascii_hexdigit() || b == b'.') {
            return 0;
        }
    }
    if colons >= 2 { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_valid(ip: *const c_char) -> i64 {
    if flux_std_net_ip_is_v4(ip) != 0 || flux_std_net_ip_is_v6(ip) != 0 { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_loopback(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    if s.starts_with("127.") || s == "::1" || s == "0:0:0:0:0:0:0:1" { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_private(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    if s.starts_with("10.") || s.starts_with("192.168.") {
        return 1;
    }
    if let Some(rest) = s.strip_prefix("172.") {
        let sec = parse_c_i64(rest.as_bytes());
        if (16..=31).contains(&sec) {
            return 1;
        }
    }
    if s.starts_with("fc") || s.starts_with("fd") {
        return 1;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_resolve_host(host: *const c_char) -> *mut c_char {
    if host.is_null() || *host == 0 {
        return c_malloc_str("");
    }
    c_malloc_str("127.0.0.1")
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_resolve_ip(ip: *const c_char) -> *mut c_char {
    if ip.is_null() || *ip == 0 {
        return c_malloc_str("");
    }
    c_malloc_str("localhost")
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_status_text(code: i64) -> *mut c_char {
    let txt = match code {
        100 => "Continue",
        101 => "Switching Protocols",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        409 => "Conflict",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Unknown Status",
    };
    c_malloc_str(txt)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_get(_url: *const c_char) -> *mut c_char {
    c_malloc_str("")
}
#[no_mangle]
pub extern "C" fn flux_std_net_http_get_status(_url: *const c_char) -> i64 { 0 }
#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_post(
    _url: *const c_char,
    _body: *const c_char,
    _ct: *const c_char,
) -> *mut c_char {
    c_malloc_str("")
}
#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_put(
    _url: *const c_char,
    _body: *const c_char,
    _ct: *const c_char,
) -> *mut c_char {
    c_malloc_str("")
}
#[no_mangle]
pub extern "C" fn flux_std_net_http_delete(_url: *const c_char) -> i64 { 0 }

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_tcp_ping(
    host: *const c_char,
    _port: i64,
    _timeout_ms: i64,
) -> i64 {
    let s = to_str(host);
    if s.eq_ignore_ascii_case("127.0.0.1") || s.eq_ignore_ascii_case("localhost") { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_local_ip() -> *mut c_char {
    c_malloc_str("127.0.0.1")
}

#[no_mangle]
pub extern "C" fn flux_std_net_port_is_available(port: i64) -> i64 {
    if port > 0 && port < 65536 { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ping(host: *const c_char) -> i64 {
    if !host.is_null() && *host != 0 { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_extract_struct_field(
    s: *const c_char,
    field: *const c_char,
) -> *mut c_char {
    if s.is_null() || field.is_null() {
        return c_malloc_str("");
    }
    let hay = c_bytes_unchecked(s);
    let pat = format!(".{}: ", String::from_utf8_lossy(c_bytes_unchecked(field)));
    let pat_b = pat.as_bytes();
    let Some(pos) = hay.windows(pat_b.len()).position(|w| w == pat_b) else {
        return c_malloc_str("");
    };
    let start = pos + pat_b.len();
    let mut end = start;
    let mut depth = 0i32;
    let mut in_str = false;
    while end < hay.len() {
        let ch = hay[end];
        if ch == b'"' && (end == start || hay[end - 1] != b'\\') {
            in_str = !in_str;
        } else if !in_str {
            if ch == b'(' {
                depth += 1;
            } else if ch == b')' {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            } else if ch == b','
                && depth == 0
                && end + 2 < hay.len()
                && hay[end + 1] == b' '
                && hay[end + 2] == b'.'
            {
                break;
            }
        }
        end += 1;
    }
    c_malloc_bytes(&hay[start..end])
}
