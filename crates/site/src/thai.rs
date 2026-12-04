//! Thai text helpers: Thai numerals to Arabic, and road-name keys for matching the same road
//! recorded under two names.

/// Replace Thai digits (U+0E50 to U+0E59) with ASCII digits. Everything else is kept.
pub fn arabic_numerals(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{0E50}'..='\u{0E59}' => char::from(b'0' + (c as u32 - 0x0E50) as u8),
            _ => c,
        })
        .collect()
}

/// Names a road goes by. `"ถนนทองหล่อ (สุขุมวิท 55)"` gives `["ทองหล่อ", "สุขุมวิท 55"]`:
/// the part outside brackets and each bracketed part, with the generic prefixes "ถนน" (road) and
/// "ซอย" (soi) removed, digits made Arabic and spaces collapsed. Used to join BMA features that
/// are one road split under two names.
pub fn name_keys(name: &str) -> Vec<String> {
    let name = arabic_numerals(name);
    let mut parts = vec![];
    let mut outside = String::new();
    let mut inside = String::new();
    let mut depth = 0;
    for c in name.chars() {
        match c {
            '(' => {
                depth += 1;
                if depth > 1 {
                    inside.push(c);
                }
            }
            ')' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    parts.push(std::mem::take(&mut inside));
                } else {
                    inside.push(c);
                }
            }
            _ if depth > 0 => inside.push(c),
            _ => outside.push(c),
        }
    }
    if !inside.is_empty() {
        parts.push(inside);
    }
    parts.insert(0, outside);
    let mut keys: Vec<String> = parts.iter().map(|p| clean(p)).filter(|k| !k.is_empty()).collect();
    keys.dedup();
    keys
}

fn clean(s: &str) -> String {
    let mut t: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    loop {
        let before = t.len();
        for p in ["ถนน", "ซอย"] {
            if let Some(rest) = t.strip_prefix(p) {
                t = rest.trim_start().to_string();
            }
        }
        if t.len() == before {
            break;
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thai_digits_become_arabic() {
        assert_eq!(arabic_numerals("ย.๑๐"), "ย.10");
        assert_eq!(arabic_numerals("ย.๙-๒๓"), "ย.9-23");
        assert_eq!(arabic_numerals("๐๑๒๓๔๕๖๗๘๙"), "0123456789");
        assert_eq!(arabic_numerals("ย.7-16"), "ย.7-16");
        assert_eq!(arabic_numerals(""), "");
    }

    #[test]
    fn name_keys_split_aliases_and_drop_prefixes() {
        assert_eq!(name_keys("ถนนทองหล่อ (สุขุมวิท 55)"), vec!["ทองหล่อ", "สุขุมวิท 55"]);
        assert_eq!(name_keys("ถนนสุขุมวิท 55 (ซอยทองหล่อ)"), vec!["สุขุมวิท 55", "ทองหล่อ"]);
        assert_eq!(name_keys("ซอยทองหล่อ 11"), vec!["ทองหล่อ 11"]);
        assert_eq!(name_keys("ทองหล่อ  ๑๑"), vec!["ทองหล่อ 11"]);
        assert_eq!(name_keys("ถนนสุขุมวิท 63 (เอกมัย)"), vec!["สุขุมวิท 63", "เอกมัย"]);
        assert!(name_keys("").is_empty());
        assert!(name_keys("  ").is_empty());
    }

    #[test]
    fn same_road_two_names_share_a_key() {
        let a = name_keys("ถนนทองหล่อ (สุขุมวิท 55)");
        let b = name_keys("ถนนสุขุมวิท 55 (ซอยทองหล่อ)");
        assert!(a.iter().any(|k| b.contains(k)));
        let c = name_keys("ซอยทองหล่อ 11");
        assert!(!a.iter().any(|k| c.contains(k)));
    }
}
