use marksi_core::i18n::{tr, Language};

/// Formats a snapshot byte size matching `main:src/lib/history.ts`.
pub fn format_snapshot_size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    if bytes < 1024 * 1024 {
        return format!("{:.1} KB", bytes as f64 / 1024.0);
    }
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

/// Formats an epoch millisecond timestamp for display in History / DraftRecovery.
pub fn format_snapshot_time(saved_at_ms: u64, language: Language) -> String {
    if saved_at_ms == 0 {
        return tr(language, "Unknown time");
    }
    let secs = (saved_at_ms / 1000) as i64;
    let days = secs.div_euclid(86_400);
    let secs_of_day = secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let (year, month, day) = civil_from_days(days);
    match language {
        Language::ZhHans | Language::ZhHant => {
            format!("{year}年{month}月{day}日 {hour:02}:{minute:02}")
        }
        Language::En => {
            let mon = english_month_short(month);
            format!("{mon} {day}, {year}, {hour:02}:{minute:02}")
        }
    }
}

/// Formats an ISO-8601 publication timestamp (e.g. `2026-12-26T12:00:00Z`) as a localized date.
pub fn format_iso_date(iso: &str, language: Language) -> Option<String> {
    let date_part = iso.split('T').next()?.trim();
    let mut parts = date_part.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(match language {
        Language::ZhHans | Language::ZhHant => format!("{year}/{month}/{day}"),
        Language::En => format!("{month}/{day}/{year}"),
    })
}

/// Converts days since 1970-01-01 into `(year, month, day)` using Howard Hinnant's algorithm.
fn civil_from_days(days_since_epoch: i64) -> (i32, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)) as i32;
    (year, m as u32, d as u32)
}

fn english_month_short(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "Jan",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes_and_dates() {
        assert_eq!(format_snapshot_size(0), "0 B");
        assert_eq!(format_snapshot_size(512), "512 B");
        assert_eq!(format_snapshot_size(1536), "1.5 KB");
        assert_eq!(format_snapshot_size(2 * 1024 * 1024), "2.0 MB");
        assert_eq!(
            format_iso_date("2026-12-26T00:00:00Z", Language::En).as_deref(),
            Some("12/26/2026")
        );
        assert_eq!(
            format_iso_date("2026-12-26T00:00:00Z", Language::ZhHans).as_deref(),
            Some("2026/12/26")
        );
    }
}
