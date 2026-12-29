use js_sys::Date;
use wasm_bindgen::JsValue;

pub const MONTH_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub const MONTH_FULL: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub const WEEKDAY_SHORT: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

pub fn now_ms() -> i64 {
    Date::now().round() as i64
}

pub fn format_date_key(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

/// Converts epoch ms to local timezone YYYY-MM-DD key.
pub fn to_date_key(ms: i64) -> String {
    let d = Date::new(&JsValue::from_f64(ms as f64));
    let y = d.get_full_year() as i32;
    let m = d.get_month() + 1;
    let day = d.get_date();
    format_date_key(y, m, day)
}

pub fn is_valid_date_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if let Some((y, m, d)) = parse_date_key(key) {
        return (1970..=9999).contains(&y)
            && (1..=12).contains(&m)
            && (1..=days_in_month(y, m)).contains(&d);
    }
    false
}

pub fn parse_date_key(key: &str) -> Option<(i32, u32, u32)> {
    let mut parts = key.split('-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some((y, m, d))
}

/// Local midday epoch ms for a YYYY-MM-DD key (avoids DST midnight shifts).
pub fn date_key_to_noon_ms(key: &str) -> i64 {
    let (y, m, d) = parse_date_key(key).unwrap_or_else(|| {
        let now = to_date_key(now_ms());
        parse_date_key(&now).unwrap_or((2026, 1, 1))
    });
    let date = Date::new_with_year_month_day_hr_min_sec(y as u32, m as i32 - 1, d as i32, 12, 0, 0);
    date.get_time().round() as i64
}

/// Howard Hinnant's civil-to-days algorithm (1970-01-01 == 0).
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = year as i64 - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = month as i64;
    let mp = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Howard Hinnant's days-to-civil algorithm (0 == 1970-01-01).
pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    if m <= 2 {
        y += 1;
    }
    (y as i32, m as u32, d as u32)
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

/// Monday=0 ... Sunday=6.
pub fn iso_weekday_index(year: i32, month: u32, day: u32) -> u32 {
    // 1970-01-01 (days = 0) was Thursday (index 3)
    (days_from_civil(year, month, day) + 3).rem_euclid(7) as u32
}

pub fn add_days_to_date_key(key: &str, delta_days: i64) -> String {
    let Some((y, m, d)) = parse_date_key(key) else {
        return key.to_string();
    };
    let next = days_from_civil(y, m, d) + delta_days;
    let (ny, nm, nd) = civil_from_days(next);
    format_date_key(ny, nm, nd)
}

pub fn date_diff_days(a_key: &str, b_key: &str) -> i64 {
    let a = parse_date_key(a_key)
        .map(|(y, m, d)| days_from_civil(y, m, d))
        .unwrap_or(0);
    let b = parse_date_key(b_key)
        .map(|(y, m, d)| days_from_civil(y, m, d))
        .unwrap_or(0);
    a - b
}

pub fn get_monday_week_key(date_key: &str) -> String {
    let Some((y, m, d)) = parse_date_key(date_key) else {
        return date_key.to_string();
    };
    let offset = iso_weekday_index(y, m, d) as i64;
    add_days_to_date_key(date_key, -offset)
}

pub fn get_monday_week_key_from_ms(ms: i64) -> String {
    get_monday_week_key(&to_date_key(ms))
}

pub fn get_next_week_key(week_key: &str) -> String {
    add_days_to_date_key(week_key, 7)
}

pub fn get_friday_date_key(week_key: &str) -> String {
    add_days_to_date_key(week_key, 4)
}

pub fn shift_year_month(year: i32, month: u32, delta_months: i32) -> (i32, u32) {
    let total = year * 12 + (month as i32 - 1) + delta_months;
    let ny = total.div_euclid(12);
    let nm = total.rem_euclid(12) as u32 + 1;
    (ny, nm)
}

pub fn format_short_date(key: &str) -> String {
    let Some((_, m, d)) = parse_date_key(key) else {
        return key.to_string();
    };
    format!("{} {}", MONTH_SHORT[(m - 1) as usize], d)
}

pub fn format_month_year(year: i32, month: u32) -> String {
    let name = MONTH_FULL
        .get((month.saturating_sub(1)) as usize)
        .copied()
        .unwrap_or("Month");
    format!("{name} {year}")
}

pub fn format_week_label(week_key: &str) -> String {
    let end_key = add_days_to_date_key(week_key, 6);
    let (Some((_, sm, sd)), Some((_, em, ed))) = (parse_date_key(week_key), parse_date_key(&end_key))
    else {
        return week_key.to_string();
    };
    let s_month = MONTH_SHORT[(sm - 1) as usize];
    if sm == em {
        format!("{s_month} {sd} – {ed}")
    } else {
        let e_month = MONTH_SHORT[(em - 1) as usize];
        format!("{s_month} {sd} – {e_month} {ed}")
    }
}

pub fn format_relative_time(timestamp_ms: Option<i64>, current_ms: i64) -> String {
    let Some(ts) = timestamp_ms.filter(|&v| v > 0) else {
        return "No shifts yet".to_string();
    };
    let diff_ms = (current_ms - ts).max(0);
    let diff_sec = diff_ms / 1000;
    if diff_sec < 60 {
        return "Just now".to_string();
    }
    let diff_min = diff_sec / 60;
    if diff_min < 60 {
        return format!("{diff_min} min ago");
    }
    let diff_hrs = diff_min / 60;
    if diff_hrs < 24 {
        return format!("{diff_hrs}h ago");
    }
    let diff_days = diff_hrs / 24;
    if diff_days < 7 {
        return format!("{diff_days}d ago");
    }

    let d = Date::new(&JsValue::from_f64(ts as f64));
    let now = Date::new(&JsValue::from_f64(current_ms as f64));
    let label = format!(
        "{} {}",
        MONTH_SHORT[d.get_month() as usize],
        d.get_date()
    );
    if d.get_full_year() == now.get_full_year() {
        label
    } else {
        format!("{label}, {}", d.get_full_year())
    }
}

pub fn format_elapsed_clock(ms: i64) -> String {
    let total_sec = ms.max(0) / 1000;
    let hrs = total_sec / 3600;
    let mins = (total_sec % 3600) / 60;
    let secs = total_sec % 60;
    format!("{hrs:02}:{mins:02}:{secs:02}")
}

pub fn format_duration_short(ms: i64) -> String {
    let total_min = ((ms.max(0) as f64) / 60_000.0).round() as i64;
    let hrs = total_min / 60;
    let mins = total_min % 60;
    if hrs == 0 {
        format!("{mins}m")
    } else if mins == 0 {
        format!("{hrs}h")
    } else {
        format!("{hrs}h {mins}m")
    }
}

pub fn format_hours_number(ms: i64) -> String {
    let hours = (ms.max(0) as f64) / 3_600_000.0;
    if hours >= 100.0 {
        format!("{:.0}", hours.round())
    } else {
        format!("{hours:.1}")
    }
}

pub fn format_number_compact(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let negative = value < 0.0;
    let abs = value.abs();
    let is_int = (abs - abs.round()).abs() < 1e-9;
    let formatted = if is_int {
        add_commas(&format!("{:.0}", abs.round()))
    } else {
        let s = format!("{abs:.2}");
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if let Some((int_part, frac)) = trimmed.split_once('.') {
            format!("{}.{}", add_commas(int_part), frac)
        } else {
            add_commas(trimmed)
        }
    };
    if negative && formatted != "0" {
        format!("-{formatted}")
    } else {
        formatted
    }
}

fn add_commas(digits: &str) -> String {
    let len = digits.len();
    if len <= 3 {
        return digits.to_string();
    }
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn get_friday_due_label(
    week_key: &str,
    shipped: bool,
    shipped_at: Option<i64>,
    current_ms: i64,
) -> String {
    if shipped {
        return match shipped_at {
            Some(ts) => format!("Shipped · {}", format_short_date(&to_date_key(ts))),
            None => "Shipped".to_string(),
        };
    }
    let friday_key = get_friday_date_key(week_key);
    let today_key = to_date_key(current_ms);
    if today_key == friday_key {
        "Due today".to_string()
    } else if today_key > friday_key {
        format!("Past Friday · {}", format_short_date(&friday_key))
    } else if date_diff_days(&friday_key, &today_key) == 1 {
        "Due tomorrow".to_string()
    } else {
        "Due Friday".to_string()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HeatmapCell {
    pub date_key: Option<String>,
    pub is_future: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HeatmapMonth {
    pub year: i32,
    pub month: u32,
    pub label: &'static str,
    pub cells: Vec<HeatmapCell>,
}

pub fn get_rolling_3_months(current_ms: i64) -> Vec<HeatmapMonth> {
    let today_key = to_date_key(current_ms);
    let (cy, cm, _) = parse_date_key(&today_key).unwrap_or((2026, 1, 1));
    let mut months = Vec::with_capacity(3);

    for offset in [-2, -1, 0] {
        let (year, month) = shift_year_month(cy, cm, offset);
        let leading = iso_weekday_index(year, month, 1);
        let count = days_in_month(year, month);
        let mut cells = Vec::with_capacity((leading + count) as usize);

        for _ in 0..leading {
            cells.push(HeatmapCell {
                date_key: None,
                is_future: false,
            });
        }
        for day in 1..=count {
            let key = format_date_key(year, month, day);
            let is_future = key > today_key;
            cells.push(HeatmapCell {
                date_key: Some(key),
                is_future,
            });
        }

        months.push(HeatmapMonth {
            year,
            month,
            label: MONTH_SHORT[(month - 1) as usize],
            cells,
        });
    }

    months
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalendarCell {
    pub date_key: String,
    pub day: u32,
    pub in_current_month: bool,
    pub is_today: bool,
}

pub fn get_month_calendar_cells(year: i32, month: u32, today_key: &str) -> Vec<CalendarCell> {
    let leading = iso_weekday_index(year, month, 1) as i64;
    let count = days_in_month(year, month) as i64;
    let total_slots = ((leading + count + 6) / 7) * 7;
    let first_days = days_from_civil(year, month, 1);

    let mut cells = Vec::with_capacity(total_slots as usize);
    for i in 0..total_slots {
        let (cy, cm, cd) = civil_from_days(first_days - leading + i);
        let key = format_date_key(cy, cm, cd);
        cells.push(CalendarCell {
            is_today: key == today_key,
            date_key: key,
            day: cd,
            in_current_month: cy == year && cm == month,
        });
    }
    cells
}
