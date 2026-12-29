//! DateTimeStdLib runtime implementation (`flux_std_datetime_*`, 58 ABI symbols).

use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, strlen};
use std::ffi::c_char;
use std::time::{SystemTime, UNIX_EPOCH};

const NS_PER_SEC: i64 = 1_000_000_000;
const NS_PER_DAY: i64 = 86_400_000_000_000;

#[inline]
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m, d)
}

#[inline]
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m_prime = if month <= 2 { month + 9 } else { month - 3 };
    let doy = (153 * m_prime + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[inline]
fn is_leap_year(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

#[inline]
fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(y) { 29 } else { 28 },
        _ => 30,
    }
}

#[inline]
fn split_nanos(nanos: i64) -> (i64, i64, i64, i64, i64, i64, i64) {
    let mut sec = nanos / NS_PER_SEC;
    let mut frac = nanos % NS_PER_SEC;
    if frac < 0 {
        frac += NS_PER_SEC;
        sec -= 1;
    }
    let mut days = sec / 86400;
    let mut rem_sec = sec % 86400;
    if rem_sec < 0 {
        rem_sec += 86400;
        days -= 1;
    }
    let h = rem_sec / 3600;
    let mi = (rem_sec % 3600) / 60;
    let s = rem_sec % 60;
    let (y, m, d) = civil_from_days(days);
    (y, m, d, h, mi, s, frac)
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_now() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => (d.as_secs() as i64)
            .wrapping_mul(NS_PER_SEC)
            .wrapping_add(d.subsec_nanos() as i64),
        Err(e) => {
            let d = e.duration();
            -((d.as_secs() as i64)
                .wrapping_mul(NS_PER_SEC)
                .wrapping_add(d.subsec_nanos() as i64))
        }
    }
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_monotonic_now() -> i64 {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn QueryPerformanceCounter(lp_performance_count: *mut i64) -> i32;
            fn QueryPerformanceFrequency(lp_frequency: *mut i64) -> i32;
        }
        unsafe {
            let mut count: i64 = 0;
            let mut freq: i64 = 0;
            if QueryPerformanceCounter(&mut count) != 0
                && QueryPerformanceFrequency(&mut freq) != 0
                && freq > 0
                && count >= 0
            {
                let c = count as u128;
                let f = freq as u128;
                let sec = c / f;
                let rem = c % f;
                let ns = sec * 1_000_000_000u128 + (rem * 1_000_000_000u128) / f;
                let clamped = ns.min(i64::MAX as u128) as i64;
                return if clamped > 0 { clamped } else { 1 };
            }
            1
        }
    }
    #[cfg(not(windows))]
    {
        #[repr(C)]
        struct Timespec {
            tv_sec: i64,
            tv_nsec: i64,
        }
        extern "C" {
            fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
        }
        const CLOCK_MONOTONIC: i32 = 1;
        unsafe {
            let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
            if clock_gettime(CLOCK_MONOTONIC, &mut ts) == 0 {
                let ns = ts
                    .tv_sec
                    .saturating_mul(NS_PER_SEC)
                    .saturating_add(ts.tv_nsec);
                return if ns > 0 { ns } else { 1 };
            }
        }
        1
    }
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_monotonic_elapsed(start_ns: i64) -> i64 {
    flux_std_datetime_monotonic_now() - start_ns
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_today() -> i64 {
    let (y, m, d, _, _, _, _) = split_nanos(flux_std_datetime_now());
    days_from_civil(y, m, d) * NS_PER_DAY
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_time() -> i64 {
    let now = flux_std_datetime_now();
    let sec = now / NS_PER_SEC;
    let frac = now % NS_PER_SEC;
    (sec % 86400) * NS_PER_SEC + frac
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_create_date(y: i64, m: i64, d: i64) -> i64 {
    days_from_civil(y, m, d) * NS_PER_DAY
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_create_time(h: i64, m: i64, s: i64) -> i64 {
    (h * 3600 + m * 60 + s) * NS_PER_SEC
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_create_time_full(
    h: i64,
    m: i64,
    s: i64,
    ms: i64,
    us: i64,
    ns: i64,
) -> i64 {
    (h * 3600 + m * 60 + s) * NS_PER_SEC + ms * 1_000_000 + us * 1_000 + ns
}

fn read_i64_at(b: &[u8], pos: &mut usize) -> i64 {
    while *pos < b.len() && b[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
    let mut neg = false;
    if *pos < b.len() && (b[*pos] == b'-' || b[*pos] == b'+') {
        neg = b[*pos] == b'-';
        *pos += 1;
    }
    let mut v: i64 = 0;
    while *pos < b.len() && b[*pos].is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((b[*pos] - b'0') as i64);
        *pos += 1;
    }
    if neg { -v } else { v }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_parse_iso(text: *const c_char) -> i64 {
    if text.is_null() || *text == 0 {
        return 0;
    }
    let b = c_bytes_unchecked(text);
    let mut pos = 0usize;
    let y = read_i64_at(b, &mut pos);
    if pos < b.len() && b[pos] == b'-' {
        pos += 1;
    }
    let mo = read_i64_at(b, &mut pos);
    if pos < b.len() && b[pos] == b'-' {
        pos += 1;
    }
    let d = read_i64_at(b, &mut pos);
    if pos < b.len() && (b[pos] == b'T' || b[pos] == b' ') {
        pos += 1;
    }
    let h = read_i64_at(b, &mut pos);
    if pos < b.len() && b[pos] == b':' {
        pos += 1;
    }
    let mi = read_i64_at(b, &mut pos);
    if pos < b.len() && b[pos] == b':' {
        pos += 1;
    }
    let s = read_i64_at(b, &mut pos);
    let mut frac: i64 = 0;
    if pos < b.len() && b[pos] == b'.' {
        pos += 1;
        let mut fbuf = [b'0'; 9];
        let mut fi = 0;
        while pos < b.len() && b[pos].is_ascii_digit() {
            if fi < 9 {
                fbuf[fi] = b[pos];
                fi += 1;
            }
            pos += 1;
        }
        let mut fp = 0;
        frac = read_i64_at(&fbuf, &mut fp);
    }
    let mut off_sec: i64 = 0;
    if pos < b.len() && (b[pos] == b'+' || b[pos] == b'-') {
        let sign: i64 = if b[pos] == b'+' { 1 } else { -1 };
        pos += 1;
        let rem = &b[pos..];
        let (oh, om) = if rem.len() >= 4 && !rem.contains(&b':') {
            let mut p1 = 0;
            let mut p2 = 0;
            (read_i64_at(&rem[..2], &mut p1), read_i64_at(&rem[2..4], &mut p2))
        } else {
            let oh = read_i64_at(b, &mut pos);
            let om = if pos < b.len() && b[pos] == b':' {
                pos += 1;
                read_i64_at(b, &mut pos)
            } else {
                0
            };
            (oh, om)
        };
        off_sec = sign * (oh * 3600 + om * 60);
    }
    let days = days_from_civil(y, mo, d);
    let total_sec = days * 86400 + h * 3600 + mi * 60 + s - off_sec;
    total_sec * NS_PER_SEC + frac
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_to_iso(nanos: i64) -> *mut c_char {
    let (y, mo, d, h, mi, s, frac) = split_nanos(nanos);
    c_malloc_str(&format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:09}Z",
        y, mo, d, h, mi, s, frac
    ))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_normalize(s: *const c_char) -> *mut c_char {
    if s.is_null() || strlen(s) < 19 {
        return s as *mut c_char;
    }
    let b = c_bytes_unchecked(s);
    if b[4] != b'-'
        || b[7] != b'-'
        || (b[10] != b'T' && b[10] != b' ')
        || b[13] != b':'
        || b[16] != b':'
    {
        return s as *mut c_char;
    }
    let ns = flux_std_datetime_parse_iso(s);
    flux_std_datetime_to_iso(ns)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_get_current_time_ns_string() -> *mut c_char {
    flux_std_datetime_to_iso(flux_std_datetime_now())
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_format(
    nanos: i64,
    pattern: *const c_char,
) -> *mut c_char {
    let pat = if pattern.is_null() {
        "%Y-%m-%d %H:%M:%S".to_string()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(pattern)).into_owned()
    };
    let (y, mo, d, h, mi, s, _) = split_nanos(nanos);
    let wday_iso = flux_std_datetime_weekday(nanos); // 1=Mon..7=Sun
    let wday_sun = if wday_iso == 7 { 0 } else { wday_iso };
    let doy = flux_std_datetime_day_of_year(nanos);
    const WD_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const WD_LONG: [&str; 7] = [
        "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
    ];
    const MO_SHORT: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const MO_LONG: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July", "August", "September",
        "October", "November", "December",
    ];

    let mut out = String::with_capacity(pat.len() + 32);
    let mut chars = pat.chars();
    while let Some(c) = chars.next() {
        if c == '%' {
            match chars.next() {
                Some('Y') => out.push_str(&format!("{:04}", y)),
                Some('y') => out.push_str(&format!("{:02}", y.rem_euclid(100))),
                Some('m') => out.push_str(&format!("{:02}", mo)),
                Some('d') => out.push_str(&format!("{:02}", d)),
                Some('H') => out.push_str(&format!("{:02}", h)),
                Some('I') => {
                    let h12 = match h % 12 {
                        0 => 12,
                        v => v,
                    };
                    out.push_str(&format!("{:02}", h12));
                }
                Some('M') => out.push_str(&format!("{:02}", mi)),
                Some('S') => out.push_str(&format!("{:02}", s)),
                Some('p') => out.push_str(if h < 12 { "AM" } else { "PM" }),
                Some('j') => out.push_str(&format!("{:03}", doy)),
                Some('w') => out.push_str(&format!("{}", wday_sun)),
                Some('u') => out.push_str(&format!("{}", wday_iso)),
                Some('a') => out.push_str(WD_SHORT[wday_sun as usize]),
                Some('A') => out.push_str(WD_LONG[wday_sun as usize]),
                Some('b') | Some('h') => {
                    out.push_str(MO_SHORT[((mo - 1).clamp(0, 11)) as usize]);
                }
                Some('B') => out.push_str(MO_LONG[((mo - 1).clamp(0, 11)) as usize]),
                Some('F') => out.push_str(&format!("{:04}-{:02}-{:02}", y, mo, d)),
                Some('T') => out.push_str(&format!("{:02}:{:02}:{:02}", h, mi, s)),
                Some('Z') => out.push_str("UTC"),
                Some('%') => out.push('%'),
                Some(other) => {
                    out.push('%');
                    out.push(other);
                }
                None => out.push('%'),
            }
        } else {
            out.push(c);
        }
    }
    c_malloc_str(&out)
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_year(nanos: i64) -> i64 {
    split_nanos(nanos).0
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_month(nanos: i64) -> i64 {
    split_nanos(nanos).1
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_day(nanos: i64) -> i64 {
    split_nanos(nanos).2
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_hour(nanos: i64) -> i64 {
    split_nanos(nanos).3
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_minute(nanos: i64) -> i64 {
    split_nanos(nanos).4
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_second(nanos: i64) -> i64 {
    split_nanos(nanos).5
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_millisecond(nanos: i64) -> i64 {
    split_nanos(nanos).6 / 1_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_microsecond(nanos: i64) -> i64 {
    (split_nanos(nanos).6 / 1_000) % 1_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_nanosecond(nanos: i64) -> i64 {
    split_nanos(nanos).6
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_weekday(nanos: i64) -> i64 {
    let mut sec = nanos / NS_PER_SEC;
    if nanos % NS_PER_SEC < 0 {
        sec -= 1;
    }
    let mut days = sec / 86400;
    if sec % 86400 < 0 {
        days -= 1;
    }
    ((days + 3).rem_euclid(7)) + 1
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_day_of_year(nanos: i64) -> i64 {
    let (y, m, d, _, _, _, _) = split_nanos(nanos);
    const PRIOR: [i64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = if m > 2 && is_leap_year(y) { 1 } else { 0 };
    PRIOR[((m - 1).clamp(0, 11)) as usize] + d + leap
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_days_in_month(nanos: i64) -> i64 {
    let (y, m, _, _, _, _, _) = split_nanos(nanos);
    days_in_month(y, m)
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_quarter(nanos: i64) -> i64 {
    (split_nanos(nanos).1 - 1) / 3 + 1
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_is_leap_year(nanos: i64) -> i64 {
    if is_leap_year(split_nanos(nanos).0) { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_is_weekend(nanos: i64) -> i64 {
    let w = flux_std_datetime_weekday(nanos);
    if w == 6 || w == 7 { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_add_days(nanos: i64, amount: i64) -> i64 {
    nanos + amount * NS_PER_DAY
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_add_hours(nanos: i64, amount: i64) -> i64 {
    nanos + amount * 3_600_000_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_add_minutes(nanos: i64, amount: i64) -> i64 {
    nanos + amount * 60_000_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_add_seconds(nanos: i64, amount: i64) -> i64 {
    nanos + amount * NS_PER_SEC
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_add_milliseconds(nanos: i64, amount: i64) -> i64 {
    nanos + amount * 1_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_add_microseconds(nanos: i64, amount: i64) -> i64 {
    nanos + amount * 1_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_add_nanoseconds(nanos: i64, amount: i64) -> i64 {
    nanos + amount
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_add_months(nanos: i64, amount: i64) -> i64 {
    let (y, m, d, h, mi, s, frac) = split_nanos(nanos);
    let total_m = (y * 12 + (m - 1)) + amount;
    let new_y = total_m.div_euclid(12);
    let new_m = total_m.rem_euclid(12) + 1;
    let max_d = days_in_month(new_y, new_m);
    let new_d = d.min(max_d);
    let days = days_from_civil(new_y, new_m, new_d);
    days * NS_PER_DAY + (h * 3600 + mi * 60 + s) * NS_PER_SEC + frac
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_add_years(nanos: i64, amount: i64) -> i64 {
    flux_std_datetime_add_months(nanos, amount * 12)
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_is_before(left: i64, right: i64) -> i64 {
    if left < right { 1 } else { 0 }
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_is_after(left: i64, right: i64) -> i64 {
    if left > right { 1 } else { 0 }
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_compare(left: i64, right: i64) -> i64 {
    if left < right {
        -1
    } else if left > right {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_days_between(left: i64, right: i64) -> i64 {
    (right - left) / NS_PER_DAY
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_hours_between(left: i64, right: i64) -> i64 {
    (right - left) / 3_600_000_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_minutes_between(left: i64, right: i64) -> i64 {
    (right - left) / 60_000_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_seconds_between(left: i64, right: i64) -> i64 {
    (right - left) / NS_PER_SEC
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_milliseconds_between(left: i64, right: i64) -> i64 {
    (right - left) / 1_000_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_microseconds_between(left: i64, right: i64) -> i64 {
    (right - left) / 1_000
}
#[no_mangle]
pub extern "C" fn flux_std_datetime_nanoseconds_between(left: i64, right: i64) -> i64 {
    right - left
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_months_between(left: i64, right: i64) -> i64 {
    let (y1, m1, d1, _, _, _, _) = split_nanos(left);
    let (y2, m2, d2, _, _, _, _) = split_nanos(right);
    let mut dm = (y2 - y1) * 12 + (m2 - m1);
    if dm > 0 && d2 < d1 {
        dm -= 1;
    } else if dm < 0 && d2 > d1 {
        dm += 1;
    }
    dm
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_years_between(left: i64, right: i64) -> i64 {
    let (y1, m1, d1, _, _, _, _) = split_nanos(left);
    let (y2, m2, d2, _, _, _, _) = split_nanos(right);
    let mut dy = y2 - y1;
    if dy > 0 && (m2 < m1 || (m2 == m1 && d2 < d1)) {
        dy -= 1;
    } else if dy < 0 && (m2 > m1 || (m2 == m1 && d2 > d1)) {
        dy += 1;
    }
    dy
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_utc_offset(_nanos: i64, tz: *const c_char) -> f64 {
    if tz.is_null() {
        return 0.0;
    }
    let s = c_bytes_unchecked(tz);
    if s == b"UTC" || s == b"Z" {
        return 0.0;
    }
    if s == b"America/Sao_Paulo" || s == b"BRT" {
        return -3.0;
    }
    0.0
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_to_timezone(
    nanos: i64,
    tz: *const c_char,
) -> *mut c_char {
    let off = flux_std_datetime_utc_offset(nanos, tz);
    let off_sec = (off * 3600.0) as i64;
    let local_nanos = nanos + off_sec * NS_PER_SEC;
    let (y, mo, d, h, mi, s, frac) = split_nanos(local_nanos);
    let off_str = if off_sec == 0 {
        "Z".to_string()
    } else {
        let sign = if off_sec >= 0 { '+' } else { '-' };
        let abs_s = off_sec.abs();
        format!("{}{:02}:{:02}", sign, abs_s / 3600, (abs_s % 3600) / 60)
    };
    c_malloc_str(&format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:09}{}",
        y, mo, d, h, mi, s, frac, off_str
    ))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_to_local(nanos: i64) -> *mut c_char {
    flux_std_datetime_to_timezone(nanos, b"America/Sao_Paulo\0".as_ptr() as *const c_char)
}

#[no_mangle]
pub extern "C" fn flux_std_datetime_to_utc(nanos: i64) -> i64 {
    nanos
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_local_timezone() -> *mut c_char {
    c_malloc_str("America/Sao_Paulo")
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_is_daylight_saving_time(
    _nanos: i64,
    _tz: *const c_char,
) -> i64 {
    0
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_dst_offset(_nanos: i64, _tz: *const c_char) -> f64 {
    0.0
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_format_duration_ns(ns: i64) -> *mut c_char {
    if ns == 0 {
        return c_malloc_str("0s");
    }
    let prefix = if ns < 0 { "-" } else { "" };
    let u = ns.unsigned_abs();
    let s = u / 1_000_000_000;
    let rem_ns = u % 1_000_000_000;
    let formatted = if s == 0 {
        if rem_ns % 1_000_000 == 0 {
            format!("{}{}ms", prefix, rem_ns / 1_000_000)
        } else if rem_ns % 1_000 == 0 {
            format!("{}{}us", prefix, rem_ns / 1_000)
        } else {
            format!("{}{}ns", prefix, rem_ns)
        }
    } else if s < 60 {
        let ms = rem_ns / 1_000_000;
        if ms > 0 {
            format!("{}{}.{:03}s", prefix, s, ms)
        } else {
            format!("{}{}s", prefix, s)
        }
    } else {
        let m = s / 60;
        let rs = s % 60;
        if m < 60 {
            format!("{}{}m {}s", prefix, m, rs)
        } else {
            let h = m / 60;
            let rm = m % 60;
            if h < 24 {
                format!("{}{}h {}m {}s", prefix, h, rm, rs)
            } else {
                let d = h / 24;
                let rh = h % 24;
                format!("{}{}d {}h {}m {}s", prefix, d, rh, rm, rs)
            }
        }
    };
    c_malloc_str(&formatted)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_datetime_to_iso8601(epoch_sec: i64) -> *mut c_char {
    let (y, mo, d, h, mi, s, _) = split_nanos(epoch_sec.saturating_mul(NS_PER_SEC));
    c_malloc_str(&format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y, mo, d, h, mi, s
    ))
}
