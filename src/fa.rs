#![allow(dead_code)]
//! Persian digits and text-direction helpers.

/// 12 → "۱۲"
pub fn num(n: usize) -> String {
    digits(&n.to_string())
}

/// Replaces ASCII digits with Persian ones.
pub fn digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32('۰' as u32 + (c as u32 - '0' as u32)).unwrap(),
            _ => c,
        })
        .collect()
}

/// Value of an ASCII, Persian or Arabic-Indic digit.
pub fn digit_value(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        '۰'..='۹' => Some(c as u32 - '۰' as u32),
        '٠'..='٩' => Some(c as u32 - '٠' as u32),
        _ => None,
    }
}

/// True when the first strong character is Latin (the text then reads left-to-right).
pub fn starts_latin(s: &str) -> bool {
    for c in s.chars() {
        let u = c as u32;
        if (0x0590..=0x08FF).contains(&u) || (0xFB1D..=0xFEFC).contains(&u) {
            return false;
        }
        if c.is_alphabetic() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persian_digits() {
        assert_eq!(num(1250), "۱۲۵۰");
        assert_eq!(digits("v1.2"), "v۱.۲");
        assert_eq!(digit_value('۷'), Some(7));
        assert_eq!(digit_value('a'), None);
    }

    #[test]
    fn direction() {
        assert!(starts_latin(".NET Desktop Runtime (8, 9, 10)"));
        assert!(starts_latin("Microsoft Visual C++ (پکیج کامل)"));
        assert!(!starts_latin("درایور کارت گرافیک (NVIDIA)"));
        assert!(!starts_latin("۱۲ بسته از winget"));
    }
}
