/// Parses `SS`, `MM:SS`, or `HH:MM:SS` (with optional fractional seconds) into seconds.
pub fn parse_timestamp(raw: &str) -> Result<f64, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Timestamp cannot be empty.".to_string());
    }
    let parts: Vec<&str> = s.split(':').collect();
    let secs = match parts.len() {
        1 => parts[0]
            .parse::<f64>()
            .map_err(|_| format!("Invalid seconds '{s}'"))?,
        2 => {
            let m: f64 = parts[0].parse().map_err(|_| format!("Invalid minutes '{s}'"))?;
            let sec: f64 = parts[1].parse().map_err(|_| format!("Invalid seconds '{s}'"))?;
            m * 60.0 + sec
        }
        3 => {
            let h: f64 = parts[0].parse().map_err(|_| format!("Invalid hours '{s}'"))?;
            let m: f64 = parts[1].parse().map_err(|_| format!("Invalid minutes '{s}'"))?;
            let sec: f64 = parts[2].parse().map_err(|_| format!("Invalid seconds '{s}'"))?;
            h * 3600.0 + m * 60.0 + sec
        }
        _ => return Err(format!("Invalid timestamp format '{s}'")),
    };
    if !secs.is_finite() || secs < 0.0 {
        return Err(format!("Timestamp '{s}' must be non-negative."));
    }
    Ok(secs)
}

/// Parses target size strings like `25`, `25MB`, or `1.5GB` into megabytes (MiB/MB).
pub fn parse_target_mb(raw: &str) -> Result<f64, String> {
    let s = raw.trim().to_ascii_uppercase();
    if s.is_empty() {
        return Err("Target size cannot be empty.".to_string());
    }
    let (num_str, mult) = if let Some(n) = s.strip_suffix("GB") {
        (n.trim(), 1024.0)
    } else if let Some(n) = s.strip_suffix("MB") {
        (n.trim(), 1.0)
    } else if let Some(n) = s.strip_suffix('M') {
        (n.trim(), 1.0)
    } else {
        (s.as_str(), 1.0)
    };
    let val: f64 = num_str
        .parse()
        .map_err(|_| format!("Invalid target size '{raw}'"))?;
    if !val.is_finite() || val <= 0.0 {
        return Err("Target size must be > 0.".to_string());
    }
    Ok(val * mult)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_timestamps_and_sizes() {
        assert!((parse_timestamp("90").unwrap() - 90.0).abs() < 1e-6);
        assert!((parse_timestamp("01:30").unwrap() - 90.0).abs() < 1e-6);
        assert!((parse_timestamp("01:02:03.5").unwrap() - 3723.5).abs() < 1e-6);
        assert!((parse_target_mb("25MB").unwrap() - 25.0).abs() < 1e-6);
        assert!((parse_target_mb("1GB").unwrap() - 1024.0).abs() < 1e-6);
    }
}
