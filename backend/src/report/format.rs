//! German number, duration, money and date formatting for the PDF report.

/// `12345` → `12.345`
pub fn int(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    if value < 0 { format!("−{out}") } else { out }
}

/// Minutes as `47 min`, `1 h 19 min`, or for long totals `123 h`.
pub fn minutes(value: f64) -> String {
    let m = value.round() as i64;
    match m {
        m if m < 60 => format!("{m} min"),
        m if m < 100 * 60 => {
            if m % 60 == 0 { format!("{} h", m / 60) } else { format!("{} h {} min", m / 60, m % 60) }
        }
        m => format!("{} h", int(m / 60)),
    }
}

pub fn opt_minutes(value: Option<f64>) -> String {
    value.map(minutes).unwrap_or_else(|| "–".into())
}

/// `-1234` cents → `−12,34 €`
pub fn money(cents: i64) -> String {
    let sign = if cents < 0 { "−" } else { "" };
    let abs = cents.unsigned_abs();
    format!("{sign}{},{:02} €", int((abs / 100) as i64), abs % 100)
}

/// Share `part / whole` as `12 %`.
pub fn percent(part: i64, whole: i64) -> String {
    if whole <= 0 {
        return "–".into();
    }
    format!("{} %", ((part as f64 / whole as f64) * 100.0).round() as i64)
}

const MONTHS: [&str; 12] =
    ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];

/// `2026-12` → `Dezember 2026`
pub fn month(ym: &str) -> String {
    let m: usize = ym.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(1);
    format!("{} {}", MONTHS[(m.clamp(1, 12)) - 1], &ym[..4])
}

/// `2026-12` → `Dez 26`
pub fn month_short(ym: &str) -> String {
    let m: usize = ym.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(1);
    let name = MONTHS[(m.clamp(1, 12)) - 1];
    let short: String = name.chars().take(3).collect();
    format!("{short}\u{a0}{}", &ym[2..4])
}

/// `2026-12-11` → `11.12.2026`
pub fn date(ymd: &str) -> String {
    match (ymd.get(..4), ymd.get(5..7), ymd.get(8..10)) {
        (Some(y), Some(m), Some(d)) => format!("{d}.{m}.{y}"),
        _ => ymd.to_owned(),
    }
}

/// Cut text at a word boundary to at most `max` characters, adding `…` (P9).
pub fn shorten(text: &str, max: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= max {
        return flat;
    }
    let cut: String = flat.chars().take(max).collect();
    let cut = match cut.rfind(' ') {
        Some(pos) if pos > max / 2 => &cut[..pos],
        _ => cut.as_str(),
    };
    format!("{}…", cut.trim_end_matches([',', '.', ';', ':', '-', ' ']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(int(1234567), "1.234.567");
        assert_eq!(int(999), "999");
        assert_eq!(minutes(47.4), "47 min");
        assert_eq!(minutes(79.0), "1 h 19 min");
        assert_eq!(minutes(120.0), "2 h");
        assert_eq!(minutes(7400.0), "123 h");
        assert_eq!(money(123456), "1.234,56 €");
        assert_eq!(money(-450), "−4,50 €");
        assert_eq!(percent(1, 3), "33 %");
        assert_eq!(percent(1, 0), "–");
        assert_eq!(month("2026-03"), "März 2026");
        assert_eq!(month_short("2026-12"), "Dez\u{a0}26");
        assert_eq!(date("2026-12-01"), "01.12.2026");
        assert_eq!(shorten("kurz", 180), "kurz");
        let long = "Der Zug fiel aus, und dann kam lange nichts. ".repeat(10);
        let s = shorten(&long, 60);
        assert!(s.chars().count() <= 61 && s.ends_with('…'), "{s}");
    }
}
