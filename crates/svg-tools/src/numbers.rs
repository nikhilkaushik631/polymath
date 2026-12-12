use crate::{Error, Result};

// Base-ten rounding operates on the original token, never a binary-float approximation.
pub fn decimal(token: &str, places: u8) -> Result<String> {
    if token.len() > 128 {
        return Err(Error::new(
            "geometry-limit",
            "A numeric token exceeds 128 bytes.",
        ));
    }
    let neg = token.starts_with('-');
    let unsigned = token
        .strip_prefix('-')
        .or_else(|| token.strip_prefix('+'))
        .unwrap_or(token);
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(i) => (
            &unsigned[..i],
            unsigned[i + 1..]
                .parse::<i32>()
                .map_err(|_| Error::geometry())?,
        ),
        None => (unsigned, 0),
    };
    if !(-300..=300).contains(&exponent) {
        return Err(Error::geometry());
    }
    let before = mantissa.find('.').unwrap_or(mantissa.len()) as i32;
    let digits: Vec<u8> = mantissa.bytes().filter(|b| *b != b'.').collect();
    if digits.is_empty() || digits.iter().any(|b| !b.is_ascii_digit()) {
        return Err(Error::geometry());
    }
    let keep = before + exponent + i32::from(places);
    let mut scaled = if keep <= 0 {
        Vec::new()
    } else {
        let n = keep as usize;
        let mut v = digits[..digits.len().min(n)].to_vec();
        v.resize(n, b'0');
        v
    };
    let up = keep >= 0 && digits.get(keep as usize).is_some_and(|b| *b >= b'5');
    if up {
        let mut carry = true;
        for b in scaled.iter_mut().rev() {
            if *b == b'9' {
                *b = b'0';
            } else {
                *b += 1;
                carry = false;
                break;
            }
        }
        if carry {
            scaled.insert(0, b'1');
        }
    }
    if scaled.is_empty() {
        scaled.push(b'0');
    }
    while scaled.len() <= places as usize {
        scaled.insert(0, b'0');
    }
    let split = scaled.len() - places as usize;
    let mut value = String::from_utf8(scaled).map_err(|_| Error::geometry())?;
    if places > 0 {
        value.insert(split, '.');
        while value.ends_with('0') {
            value.pop();
        }
        if value.ends_with('.') {
            value.pop();
        }
    }
    let zero_prefix = value.bytes().take_while(|b| *b == b'0').count();
    if zero_prefix > 0 {
        let remove = if value.as_bytes().get(zero_prefix) == Some(&b'.') {
            zero_prefix - 1
        } else {
            zero_prefix.min(value.len().saturating_sub(1))
        };
        value.drain(..remove);
    }
    if neg && value != "0" {
        value.insert(0, '-');
    }
    Ok(value)
}
fn token_end(bytes: &[u8], start: usize) -> Result<usize> {
    let mut p = start;
    if bytes.get(p).is_some_and(|b| matches!(b, b'+' | b'-')) {
        p += 1;
    }
    let mut digits = 0;
    while bytes.get(p).is_some_and(u8::is_ascii_digit) {
        p += 1;
        digits += 1;
    }
    if bytes.get(p) == Some(&b'.') {
        p += 1;
        while bytes.get(p).is_some_and(u8::is_ascii_digit) {
            p += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return Err(Error::geometry());
    }
    if bytes.get(p).is_some_and(|b| matches!(b, b'e' | b'E'))
        && bytes
            .get(p + 1)
            .is_some_and(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-'))
    {
        p += 1;
        if bytes.get(p).is_some_and(|b| matches!(b, b'+' | b'-')) {
            p += 1;
        }
        let first = p;
        while bytes.get(p).is_some_and(u8::is_ascii_digit) {
            p += 1;
        }
        if p == first {
            return Err(Error::geometry());
        }
    }
    Ok(p)
}
pub fn path(value: &str, precision: Option<u8>, operations: &mut usize) -> Result<String> {
    for segment in svgtypes::PathParser::from(value) {
        segment.map_err(|_| Error::geometry())?;
        *operations += 1;
        if *operations > crate::MAX_PATH_OPERATIONS {
            return Err(Error::new(
                "geometry-limit",
                "SVG path operations exceed the supported budget.",
            ));
        }
    }
    let original_precision = precision;
    let precision = precision.unwrap_or(5);
    let b = value.as_bytes();
    let mut p = 0;
    let mut command = b'M';
    let mut arg = 0usize;
    let mut result = String::new();
    while p < b.len() {
        if b[p].is_ascii_whitespace() || b[p] == b',' {
            p += 1;
            continue;
        }
        if b[p].is_ascii_alphabetic() {
            command = b[p].to_ascii_uppercase();
            arg = 0;
            result.push(b[p] as char);
            p += 1;
            continue;
        }
        let flag = command == b'A' && matches!(arg % 7, 3 | 4);
        let end = if flag {
            if !matches!(b[p], b'0' | b'1') {
                return Err(Error::geometry());
            }
            p + 1
        } else {
            token_end(b, p)?
        };
        if result
            .as_bytes()
            .last()
            .is_some_and(|b| !b.is_ascii_alphabetic())
        {
            result.push(' ');
        }
        if flag {
            result.push(b[p] as char);
        } else {
            validate_number(&value[p..end])?;
            result.push_str(&decimal(&value[p..end], precision)?);
        }
        arg += 1;
        p = end;
    }
    Ok(if original_precision.is_none() {
        value.to_owned()
    } else {
        result
    })
}
fn validate_number(value: &str) -> Result<()> {
    let n = value.parse::<f64>().map_err(|_| Error::geometry())?;
    if !n.is_finite() || n.abs() > 1_000_000_000. {
        return Err(Error::geometry());
    }
    // This also bounds exponent spelling when the binary value underflows to zero.
    decimal(value, 5)?;
    Ok(())
}
pub fn attribute(
    name: &str,
    value: &str,
    precision: Option<u8>,
    operations: &mut usize,
) -> Result<Option<String>> {
    if name == "d" {
        return path(value, precision, operations).map(Some);
    }
    let valid = match name {
        "transform" | "gradientTransform" | "patternTransform" => {
            svgtypes::TransformListParser::from(value).all(|v| v.is_ok())
        }
        "viewBox" => value.parse::<svgtypes::ViewBox>().is_ok(),
        "points" => {
            let values: std::result::Result<Vec<_>, _> =
                svgtypes::NumberListParser::from(value).collect();
            values.is_ok_and(|v| v.len() % 2 == 0)
        }
        "width" | "height" | "x" | "y" | "x1" | "x2" | "y1" | "y2" | "cx" | "cy" | "r" | "rx"
        | "ry" | "dx" | "dy" => svgtypes::LengthListParser::from(value).all(|v| v.is_ok()),
        _ => return Ok(None),
    };
    if !valid {
        return Err(Error::geometry());
    }
    let original_precision = precision;
    let precision = precision.unwrap_or(5);
    let b = value.as_bytes();
    let mut p = 0;
    let mut out = String::new();
    while p < b.len() {
        if b[p].is_ascii_digit() || matches!(b[p], b'+' | b'-' | b'.') {
            let end = token_end(b, p)?;
            validate_number(&value[p..end])?;
            out.push_str(&decimal(&value[p..end], precision)?);
            p = end;
            // Rounding must not join adjacent numbers such as "1.1.2" or "1-2".
            if b.get(p).is_some_and(|b| matches!(b, b'+' | b'-' | b'.')) {
                out.push(' ');
            }
        } else {
            let ch = value[p..].chars().next().ok_or_else(Error::geometry)?;
            out.push(ch);
            p += ch.len_utf8();
        }
    }
    Ok(Some(if original_precision.is_none() {
        value.to_owned()
    } else {
        out
    }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_decimal_ties_and_exponents() {
        for (a, b) in [
            ("1.005", "1.01"),
            ("-1.005", "-1.01"),
            ("9.995", "10"),
            ("-0.0049", "0"),
            ("2e-4", "0"),
            ("+01.2300", "1.23"),
        ] {
            assert_eq!(decimal(a, 2).unwrap(), b);
        }
        assert_eq!(decimal("2e-4", 5).unwrap(), "0.0002");
    }
    #[test]
    fn minimum_signed_exponent_rejects_without_overflow() {
        assert!(decimal("1e-2147483648", 2).is_err());
    }
    #[test]
    fn compact_arc_flags_are_separate_from_coordinates() {
        assert_eq!(
            path("M0 0A1.005 2.005 0 013.005 4.005", Some(2), &mut 0).unwrap(),
            "M0 0A1.01 2.01 0 0 1 3.01 4.01"
        );
    }
}
