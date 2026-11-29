//! Numbers as JavaScript writes them.

/// A finite number as JavaScript's `String(number)`, and so `JSON.stringify`,
/// writes it: `40`, not `40.0`, and an exponent only from `1e+21` up and
/// below `1e-6`.
pub(crate) fn to_js_text(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let (mut digits, point) = shortest(value.abs());
    if !(-5..=21).contains(&point) {
        let exponent = point - 1;
        if digits.len() > 1 {
            digits.insert(1, '.');
        }
        return format!("{sign}{digits}e{exponent:+}");
    }
    match usize::try_from(point) {
        Ok(point) if point >= digits.len() => {
            digits.push_str(&"0".repeat(point - digits.len()));
        }
        Ok(point) if point > 0 => digits.insert(point, '.'),
        _ => {
            let zeros = "0".repeat(point.unsigned_abs() as usize);
            digits = format!("0.{zeros}{digits}");
        }
    }
    format!("{sign}{digits}")
}

/// The fewest digits that read back as a positive, finite `value`, and where
/// the decimal point falls, counted from the first one. They are
/// `serde_json`'s, laid out its own way: it breaks a tie to the even digit, as
/// JavaScript does, where Rust's `{}` rounds it up.
fn shortest(value: f64) -> (String, i32) {
    let text = serde_json::Number::from_f64(value).map_or_else(String::new, |n| n.to_string());
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{whole}{fraction}");
    let significant = all.trim_start_matches('0');
    // A text is never long enough for these lengths to saturate.
    let length = |text: &str| i32::try_from(text.len()).unwrap_or(i32::MAX);
    let leading = length(&all) - length(significant);
    let point = length(whole) - leading + exponent.parse::<i32>().unwrap_or(0);
    (significant.trim_end_matches('0').to_owned(), point)
}

/// `String(Number(text))` for a decimal number or `Infinity`, which is what
/// React's layout migration makes of a slot's position. Anything else is
/// `NaN`, a `0x` number included, though JavaScript reads that one.
pub(crate) fn as_js_number(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        return "0".to_owned();
    }
    // Rust also reads `inf`, `infinity` and `nan` in any case.
    let javascript = matches!(text, "Infinity" | "+Infinity" | "-Infinity")
        || text
            .bytes()
            .all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
    match text.parse::<f64>() {
        Ok(number) if javascript && number.is_finite() => to_js_text(number),
        Ok(number) if javascript && number.is_sign_positive() => "Infinity".to_owned(),
        Ok(_) if javascript => "-Infinity".to_owned(),
        _ => "NaN".to_owned(),
    }
}
