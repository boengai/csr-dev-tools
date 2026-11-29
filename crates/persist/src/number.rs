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

/// `String(Number(text))`, which is what React's layout migration makes of a
/// slot's position.
pub(crate) fn as_js_number(text: &str) -> String {
    let text = text.trim_matches(is_js_space);
    if text.is_empty() {
        return "0".to_owned();
    }
    let number = match prefixed(text) {
        Some((bits, digits)) => power_of_two_radix(digits, bits),
        None => decimal(text),
    };
    match number {
        Some(number) if number.is_finite() => to_js_text(number),
        Some(number) if number.is_sign_positive() => "Infinity".to_owned(),
        Some(_) => "-Infinity".to_owned(),
        None => "NaN".to_owned(),
    }
}

/// What JavaScript trims: Rust's whitespace, with the byte order mark and
/// without U+0085.
fn is_js_space(c: char) -> bool {
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}

/// A `0x`, `0o` or `0b` text: how many bits one of its digits holds, and the
/// digits. It takes no sign.
fn prefixed(text: &str) -> Option<(u32, &str)> {
    let mut rest = text.strip_prefix('0')?.chars();
    let bits = match rest.next()? {
        'x' | 'X' => 4,
        'o' | 'O' => 3,
        'b' | 'B' => 1,
        _ => return None,
    };
    Some((bits, rest.as_str()))
}

/// The number `digits` write at `bits` bits each, rounded once to the nearest
/// double, ties to even. `None` when there is no digit, or one is not theirs.
fn power_of_two_radix(digits: &str, bits: u32) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    // The first 64 significant bits, and how many more follow them.
    let mut head: u64 = 0;
    let mut dropped: i32 = 0;
    let mut sticky = false;
    for digit in digits.chars() {
        let digit = digit.to_digit(1 << bits)?;
        for place in (0..bits).rev() {
            let bit = (digit >> place) & 1;
            if head < 1 << 63 {
                head = head * 2 + u64::from(bit);
            } else {
                dropped = dropped.saturating_add(1);
                sticky |= bit == 1;
            }
        }
    }
    // A double keeps 53 bits, so the last of the 64 only says whether the rest
    // is more than a tie: it can stand for the dropped ones too.
    if sticky {
        head |= 1;
    }
    // Each half is exact, so their sum is the one rounding.
    let [h0, h1, h2, h3, l0, l1, l2, l3] = head.to_be_bytes();
    let high = f64::from(u32::from_be_bytes([h0, h1, h2, h3]));
    let low = f64::from(u32::from_be_bytes([l0, l1, l2, l3]));
    Some((high * 4_294_967_296.0 + low) * 2f64.powi(dropped))
}

/// A decimal number or `Infinity`, with or without a sign.
fn decimal(text: &str) -> Option<f64> {
    // Rust also reads `inf`, `infinity` and `nan` in any case.
    let javascript = matches!(text, "Infinity" | "+Infinity" | "-Infinity")
        || text
            .bytes()
            .all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
    text.parse().ok().filter(|_| javascript)
}
