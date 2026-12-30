//! NetStdLib runtime implementation & struct field extractor (`flux_std_net_*`, `flux_extract_struct_field`, 28 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_bytes, c_malloc_str, parse_c_i64};
use std::ffi::{c_char, c_void};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::Duration;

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
    if s.parse::<Ipv4Addr>().is_ok() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_v6(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    if s.parse::<Ipv6Addr>().is_ok() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_valid(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    if s.parse::<IpAddr>().is_ok() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_loopback(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    match s.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => if v4.is_loopback() { 1 } else { 0 },
        Ok(IpAddr::V6(v6)) => {
            let is_lb = v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback());
            if is_lb { 1 } else { 0 }
        }
        Err(_) => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ip_is_private(ip: *const c_char) -> i64 {
    let s = to_str(ip);
    match s.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => {
            if v4.is_private() || v4.is_link_local() { 1 } else { 0 }
        }
        Ok(IpAddr::V6(v6)) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return if v4.is_private() || v4.is_link_local() { 1 } else { 0 };
            }
            let seg0 = v6.segments()[0];
            if (seg0 & 0xfe00) == 0xfc00 || (seg0 & 0xffc0) == 0xfe80 { 1 } else { 0 }
        }
        Err(_) => 0,
    }
}

fn resolve_host_addr(host: &str) -> Option<IpAddr> {
    let trimmed = host.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(ip) = trimmed.parse::<IpAddr>() {
        return Some(ip);
    }
    let iter = (trimmed, 0u16).to_socket_addrs().ok()?;
    let mut first_v6: Option<IpAddr> = None;
    for sa in iter {
        match sa.ip() {
            IpAddr::V4(v4) => return Some(IpAddr::V4(v4)),
            IpAddr::V6(v6) if first_v6.is_none() => first_v6 = Some(IpAddr::V6(v6)),
            _ => {}
        }
    }
    first_v6
}

#[cfg(windows)]
fn os_reverse_dns(ip: IpAddr) -> String {
    #[repr(C)]
    struct WSAData {
        _buf: [u8; 408],
    }
    #[repr(C)]
    struct SockAddrIn {
        sin_family: u16,
        sin_port: u16,
        sin_addr: [u8; 4],
        sin_zero: [u8; 8],
    }
    #[repr(C)]
    struct SockAddrIn6 {
        sin6_family: u16,
        sin6_port: u16,
        sin6_flowinfo: u32,
        sin6_addr: [u8; 16],
        sin6_scope_id: u32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(hmod: *mut c_void, proc_name: *const c_char) -> *mut c_void;
    }
    static WSA_INIT: std::sync::Once = std::sync::Once::new();
    unsafe {
        let ws2 = LoadLibraryA(b"ws2_32.dll\0".as_ptr() as *const c_char);
        if ws2.is_null() {
            return String::new();
        }
        WSA_INIT.call_once(|| {
            let startup_ptr = GetProcAddress(ws2, b"WSAStartup\0".as_ptr() as *const c_char);
            if !startup_ptr.is_null() {
                let startup: extern "system" fn(u16, *mut WSAData) -> i32 = std::mem::transmute(startup_ptr);
                let mut data = WSAData { _buf: [0u8; 408] };
                let _ = startup(0x0202, &mut data);
            }
        });
        let gni_ptr = GetProcAddress(ws2, b"getnameinfo\0".as_ptr() as *const c_char);
        if gni_ptr.is_null() {
            return String::new();
        }
        let getnameinfo: extern "system" fn(*const c_void, i32, *mut c_char, u32, *mut c_char, u32, i32) -> i32 =
            std::mem::transmute(gni_ptr);
        let mut host_buf = [0u8; 256];
        let rc = match ip {
            IpAddr::V4(v4) => {
                let sa = SockAddrIn {
                    sin_family: 2,
                    sin_port: 0,
                    sin_addr: v4.octets(),
                    sin_zero: [0u8; 8],
                };
                getnameinfo(
                    (&sa as *const SockAddrIn) as *const c_void,
                    std::mem::size_of::<SockAddrIn>() as i32,
                    host_buf.as_mut_ptr() as *mut c_char,
                    host_buf.len() as u32,
                    std::ptr::null_mut(),
                    0,
                    0,
                )
            }
            IpAddr::V6(v6) => {
                let sa6 = SockAddrIn6 {
                    sin6_family: 23,
                    sin6_port: 0,
                    sin6_flowinfo: 0,
                    sin6_addr: v6.octets(),
                    sin6_scope_id: 0,
                };
                getnameinfo(
                    (&sa6 as *const SockAddrIn6) as *const c_void,
                    std::mem::size_of::<SockAddrIn6>() as i32,
                    host_buf.as_mut_ptr() as *mut c_char,
                    host_buf.len() as u32,
                    std::ptr::null_mut(),
                    0,
                    0,
                )
            }
        };
        if rc == 0 {
            let nul = host_buf.iter().position(|&b| b == 0).unwrap_or(host_buf.len());
            String::from_utf8_lossy(&host_buf[..nul]).into_owned()
        } else {
            String::new()
        }
    }
}

#[cfg(not(windows))]
fn os_reverse_dns(ip: IpAddr) -> String {
    let mut host_buf = [0u8; 256];
    unsafe {
        let rc = match ip {
            IpAddr::V4(v4) => {
                let sa = libc::sockaddr_in {
                    sin_family: libc::AF_INET as u16,
                    sin_port: 0,
                    sin_addr: libc::in_addr { s_addr: u32::from_ne_bytes(v4.octets()) },
                    sin_zero: [0; 8],
                };
                libc::getnameinfo(
                    (&sa as *const libc::sockaddr_in) as *const libc::sockaddr,
                    std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
                    host_buf.as_mut_ptr() as *mut c_char,
                    host_buf.len() as libc::socklen_t,
                    std::ptr::null_mut(),
                    0,
                    0,
                )
            }
            IpAddr::V6(v6) => {
                let mut sa6: libc::sockaddr_in6 = std::mem::zeroed();
                sa6.sin6_family = libc::AF_INET6 as u16;
                sa6.sin6_addr = libc::in6_addr { s6_addr: v6.octets() };
                libc::getnameinfo(
                    (&sa6 as *const libc::sockaddr_in6) as *const libc::sockaddr,
                    std::mem::size_of::<libc::sockaddr_in6>() as libc::socklen_t,
                    host_buf.as_mut_ptr() as *mut c_char,
                    host_buf.len() as libc::socklen_t,
                    std::ptr::null_mut(),
                    0,
                    0,
                )
            }
        };
        if rc == 0 {
            let nul = host_buf.iter().position(|&b| b == 0).unwrap_or(host_buf.len());
            String::from_utf8_lossy(&host_buf[..nul]).into_owned()
        } else {
            String::new()
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_resolve_host(host: *const c_char) -> *mut c_char {
    if host.is_null() || *host == 0 {
        return c_malloc_str("");
    }
    let s = to_str(host);
    match resolve_host_addr(&s) {
        Some(ip) => c_malloc_str(&ip.to_string()),
        None => c_malloc_str(""),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_resolve_ip(ip: *const c_char) -> *mut c_char {
    if ip.is_null() || *ip == 0 {
        return c_malloc_str("");
    }
    let s = to_str(ip);
    let Ok(addr) = s.trim().parse::<IpAddr>() else {
        return c_malloc_str("");
    };
    c_malloc_str(&os_reverse_dns(addr))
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

fn parse_http_url(url: &str) -> Option<(String, u16, String, String)> {
    let u = url.trim();
    let rest = if let Some(r) = u.strip_prefix("http://").or_else(|| u.strip_prefix("HTTP://")) {
        r
    } else {
        return None;
    };
    let (auth, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => match rest.find('?') {
            Some(q) => (&rest[..q], &rest[q..]),
            None => (rest, "/"),
        },
    };
    let path_clean = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{}", path)
    };
    let (host, port) = if auth.starts_with('[') {
        if let Some(end_br) = auth.find(']') {
            let h = &auth[1..end_br];
            let p = if auth.len() > end_br + 1 && auth.as_bytes()[end_br + 1] == b':' {
                auth[end_br + 2..].parse::<u16>().ok()?
            } else {
                80
            };
            (h.to_string(), p)
        } else {
            return None;
        }
    } else if let Some(colon) = auth.rfind(':') {
        let p = auth[colon + 1..].parse::<u16>().ok()?;
        (auth[..colon].to_string(), p)
    } else {
        (auth.to_string(), 80)
    };
    if host.is_empty() {
        return None;
    }
    Some((host, port, path_clean, auth.to_string()))
}

fn decode_chunked_body(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < raw.len() {
        let Some(rel_nl) = raw[pos..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let line = String::from_utf8_lossy(&raw[pos..pos + rel_nl]);
        let hex_part = line.split(';').next().unwrap_or("").trim();
        let Ok(chunk_len) = usize::from_str_radix(hex_part, 16) else {
            break;
        };
        pos += rel_nl + 2;
        if chunk_len == 0 {
            break;
        }
        if pos + chunk_len > raw.len() {
            out.extend_from_slice(&raw[pos..]);
            break;
        }
        out.extend_from_slice(&raw[pos..pos + chunk_len]);
        pos += chunk_len;
        if raw.get(pos..pos + 2) == Some(b"\r\n") {
            pos += 2;
        }
    }
    out
}

fn http_request_real(method: &str, url: &str, body: Option<(&str, &str)>, redirects: u8) -> (i64, String) {
    let Some((host, port, path, host_hdr)) = parse_http_url(url) else {
        return (0, String::new());
    };
    let timeout = Duration::from_millis(2500);
    let Ok(addrs) = (host.as_str(), port).to_socket_addrs() else {
        return (0, String::new());
    };
    let mut stream_opt: Option<TcpStream> = None;
    for sa in addrs {
        if let Ok(st) = TcpStream::connect_timeout(&sa, timeout) {
            stream_opt = Some(st);
            break;
        }
    }
    let Some(mut stream) = stream_opt else {
        return (0, String::new());
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    let req = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: TheFlux/1.2\r\nAccept: */*\r\nConnection: close\r\n",
        method, path, host_hdr
    );
    let mut req_bytes = req.into_bytes();
    if let Some((payload, ct)) = body {
        let ct_hdr = if ct.trim().is_empty() { "application/octet-stream" } else { ct.trim() };
        let hdr_tail = format!("Content-Type: {}\r\nContent-Length: {}\r\n\r\n", ct_hdr, payload.len());
        req_bytes.extend_from_slice(hdr_tail.as_bytes());
        req_bytes.extend_from_slice(payload.as_bytes());
    } else {
        req_bytes.extend_from_slice(b"\r\n");
    }
    if stream.write_all(&req_bytes).is_err() {
        return (0, String::new());
    }

    let mut raw = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut total = 0usize;
    const MAX_RESP_BYTES: usize = 16 * 1024 * 1024;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                let take = n.min(MAX_RESP_BYTES.saturating_sub(total));
                raw.extend_from_slice(&chunk[..take]);
                total += take;
                if total >= MAX_RESP_BYTES {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let Some(hdr_end) = raw.windows(4).position(|w| w == b"\r\n\r\n") else {
        return (0, String::new());
    };
    let hdr_str = String::from_utf8_lossy(&raw[..hdr_end]);
    let mut lines = hdr_str.lines();
    let status_line = lines.next().unwrap_or("");
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0);
    let mut is_chunked = false;
    let mut content_length: Option<usize> = None;
    let mut location: Option<String> = None;
    for ln in lines {
        if let Some((k, v)) = ln.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let vt = v.trim();
            if kl == "transfer-encoding" && vt.to_ascii_lowercase().contains("chunked") {
                is_chunked = true;
            } else if kl == "content-length" {
                content_length = vt.parse::<usize>().ok();
            } else if kl == "location" {
                location = Some(vt.to_string());
            }
        }
    }
    if method == "GET" && redirects > 0 && matches!(status, 301 | 302 | 303 | 307 | 308) {
        if let Some(loc) = location {
            let next_url = if loc.starts_with("http://") {
                loc
            } else if loc.starts_with('/') {
                format!("http://{}{}", host_hdr, loc)
            } else {
                format!("http://{}/{}", host_hdr, loc)
            };
            return http_request_real("GET", &next_url, None, redirects - 1);
        }
    }
    let body_raw = &raw[hdr_end + 4..];
    let body_bytes = if is_chunked {
        decode_chunked_body(body_raw)
    } else if let Some(clen) = content_length {
        body_raw[..clen.min(body_raw.len())].to_vec()
    } else {
        body_raw.to_vec()
    };
    (status, String::from_utf8_lossy(&body_bytes).into_owned())
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_get(url: *const c_char) -> *mut c_char {
    let u = to_str(url);
    let (_, body) = http_request_real("GET", &u, None, 3);
    c_malloc_str(&body)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_get_status(url: *const c_char) -> i64 {
    let u = to_str(url);
    let (status, _) = http_request_real("GET", &u, None, 3);
    status
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_post(
    url: *const c_char,
    body: *const c_char,
    ct: *const c_char,
) -> *mut c_char {
    let u = to_str(url);
    let b = to_str(body);
    let c = to_str(ct);
    let (_, resp) = http_request_real("POST", &u, Some((&b, &c)), 0);
    c_malloc_str(&resp)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_put(
    url: *const c_char,
    body: *const c_char,
    ct: *const c_char,
) -> *mut c_char {
    let u = to_str(url);
    let b = to_str(body);
    let c = to_str(ct);
    let (_, resp) = http_request_real("PUT", &u, Some((&b, &c)), 0);
    c_malloc_str(&resp)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_http_delete(url: *const c_char) -> i64 {
    let u = to_str(url);
    let (status, _) = http_request_real("DELETE", &u, None, 0);
    status
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_tcp_ping(
    host: *const c_char,
    port: i64,
    timeout_ms: i64,
) -> i64 {
    let h = to_str(host);
    if h.trim().is_empty() || !(1..=65535).contains(&port) {
        return 0;
    }
    let dur = Duration::from_millis(timeout_ms.clamp(10, 10_000) as u64);
    let Ok(addrs) = (h.trim(), port as u16).to_socket_addrs() else {
        return 0;
    };
    for sa in addrs {
        if TcpStream::connect_timeout(&sa, dur).is_ok() {
            return 1;
        }
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_local_ip() -> *mut c_char {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(SocketAddr::V4(addr)) = sock.local_addr() {
                if !addr.ip().is_unspecified() {
                    return c_malloc_str(&addr.ip().to_string());
                }
            }
        }
    }
    if let Ok(sock6) = UdpSocket::bind("[::]:0") {
        if sock6.connect("[2001:4860:4860::8888]:80").is_ok() {
            if let Ok(SocketAddr::V6(addr)) = sock6.local_addr() {
                if !addr.ip().is_unspecified() {
                    return c_malloc_str(&addr.ip().to_string());
                }
            }
        }
    }
    if let Some(ip) = resolve_host_addr("localhost") {
        return c_malloc_str(&ip.to_string());
    }
    c_malloc_str("127.0.0.1")
}

#[no_mangle]
pub extern "C" fn flux_std_net_port_is_available(port: i64) -> i64 {
    if !(1..=65535).contains(&port) {
        return 0;
    }
    if TcpListener::bind(("127.0.0.1", port as u16)).is_ok() { 1 } else { 0 }
}

#[cfg(windows)]
enum IcmpProbe {
    Ok,
    DeniedOrUnavailable,
    Unreachable,
}

#[cfg(windows)]
fn os_icmp_ping(v4: Ipv4Addr, timeout_ms: u32) -> IcmpProbe {
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(hmod: *mut c_void, proc_name: *const c_char) -> *mut c_void;
    }
    unsafe {
        let h_ip = LoadLibraryA(b"iphlpapi.dll\0".as_ptr() as *const c_char);
        if h_ip.is_null() {
            return IcmpProbe::DeniedOrUnavailable;
        }
        let f_create = GetProcAddress(h_ip, b"IcmpCreateFile\0".as_ptr() as *const c_char);
        let f_send = GetProcAddress(h_ip, b"IcmpSendEcho\0".as_ptr() as *const c_char);
        let f_close = GetProcAddress(h_ip, b"IcmpCloseHandle\0".as_ptr() as *const c_char);
        if f_create.is_null() || f_send.is_null() || f_close.is_null() {
            return IcmpProbe::DeniedOrUnavailable;
        }
        let icmp_create: extern "system" fn() -> *mut c_void = std::mem::transmute(f_create);
        let icmp_send: extern "system" fn(
            *mut c_void,
            u32,
            *const c_void,
            u16,
            *const c_void,
            *mut c_void,
            u32,
            u32,
        ) -> u32 = std::mem::transmute(f_send);
        let icmp_close: extern "system" fn(*mut c_void) -> i32 = std::mem::transmute(f_close);
        let handle = icmp_create();
        if handle.is_null() || handle == usize::MAX as *mut c_void {
            return IcmpProbe::DeniedOrUnavailable;
        }
        let payload = b"fluxping";
        let mut reply_buf = [0u8; 128];
        let dest_addr = u32::from_ne_bytes(v4.octets());
        let cnt = icmp_send(
            handle,
            dest_addr,
            payload.as_ptr() as *const c_void,
            payload.len() as u16,
            std::ptr::null(),
            reply_buf.as_mut_ptr() as *mut c_void,
            reply_buf.len() as u32,
            timeout_ms,
        );
        let _ = icmp_close(handle);
        if cnt > 0 {
            let status = u32::from_ne_bytes([reply_buf[4], reply_buf[5], reply_buf[6], reply_buf[7]]);
            if status == 0 {
                return IcmpProbe::Ok;
            }
        }
        IcmpProbe::Unreachable
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_net_ping(host: *const c_char) -> i64 {
    if host.is_null() || *host == 0 {
        return 0;
    }
    let s = to_str(host);
    let Some(ip) = resolve_host_addr(&s) else {
        return 0;
    };
    #[cfg(windows)]
    {
        if let IpAddr::V4(v4) = ip {
            match os_icmp_ping(v4, 300) {
                IcmpProbe::Ok => return 1,
                IcmpProbe::Unreachable => {}
                IcmpProbe::DeniedOrUnavailable => {}
            }
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(out) = std::process::Command::new("ping")
            .args(["-c", "1", "-W", "1", &ip.to_string()])
            .output()
        {
            if out.status.success() {
                return 1;
            }
        }
    }
    for port in [80u16, 443u16] {
        match TcpStream::connect_timeout(&SocketAddr::new(ip, port), Duration::from_millis(120)) {
            Ok(_) => return 1,
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => return 1,
            Err(_) => {}
        }
    }
    0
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
