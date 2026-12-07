//! Human formatting helpers (decimal GB like Finder, binary GiB like `du`).

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1000.0 && i < UNITS.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    if v >= 100.0 { format!("{v:.0} {}", UNITS[i]) } else { format!("{v:.1} {}", UNITS[i]) }
}

pub fn format_bytes_binary(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < UNITS.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if v >= 100.0 { format!("{v:.0} {}", UNITS[i]) } else { format!("{v:.1} {}", UNITS[i]) }
}

/// "3 hari", "2 bulan", "1 tahun" (Bahasa Indonesia).
pub fn format_age(secs: i64) -> String {
    let secs = secs.max(0);
    let days = secs / 86_400;
    if days < 1 {
        let hours = secs / 3600;
        return if hours < 1 { "kurang dari 1 jam".into() } else { format!("{hours} jam") };
    }
    if days < 31 {
        return format!("{days} hari");
    }
    if days < 365 {
        return format!("{} bulan", days / 30);
    }
    format!("{} tahun", days / 365)
}

/// "5 hari 3 jam"
pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3600;
    match (days, hours) {
        (0, h) => format!("{h} jam"),
        (d, 0) => format!("{d} hari"),
        (d, h) => format!("{d} hari {h} jam"),
    }
}

/// Parse sizes printed by Docker / sysctl: `1.23GB`, `512kB`, `0B`, `17408.00M`, `2GiB`.
pub fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim();
    let split = s.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
    let (num, unit) = s.split_at(split);
    let v: f64 = num.parse().ok()?;
    let mult: f64 = match unit.trim().to_ascii_lowercase().as_str() {
        "b" => 1.0,
        "kb" => 1e3,
        "mb" => 1e6,
        "gb" => 1e9,
        "tb" => 1e12,
        "k" | "kib" => 1024.0,
        "m" | "mib" => 1024.0 * 1024.0,
        "g" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tib" => 1024f64.powi(4),
        _ => return None,
    };
    Some((v * mult).round() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_decimal_and_binary() {
        assert_eq!(format_bytes(999), "999 B");
        assert_eq!(format_bytes(1_500_000), "1.5 MB");
        assert_eq!(format_bytes(30_000_000_000), "30.0 GB");
        assert_eq!(format_bytes(250_000_000_000), "250 GB");
        assert_eq!(format_bytes_binary(1024 * 1024 * 1024), "1.0 GiB");
    }

    #[test]
    fn parses_docker_sizes() {
        assert_eq!(parse_size("0B"), Some(0));
        assert_eq!(parse_size("1.5GB"), Some(1_500_000_000));
        assert_eq!(parse_size("512kB"), Some(512_000));
        assert_eq!(parse_size("17408.00M"), Some(17408 * 1024 * 1024));
        assert_eq!(parse_size("abc"), None);
    }

    #[test]
    fn formats_age() {
        assert_eq!(format_age(3 * 86_400), "3 hari");
        assert_eq!(format_age(100 * 86_400), "3 bulan");
        assert_eq!(format_age(800 * 86_400), "2 tahun");
        assert_eq!(format_uptime(5 * 86_400 + 3 * 3600), "5 hari 3 jam");
    }
}
