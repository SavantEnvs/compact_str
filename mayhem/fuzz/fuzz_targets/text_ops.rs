#![no_main]
//! Text operations on arbitrary valid UTF-8, each checked against std String.
use compact_str::{CompactString, ToCompactString};
use libfuzzer_sys::{fuzz_target, Corpus};

fuzz_target!(|data: &[u8]| -> Corpus {
    // Precondition from the API contract: CompactString/String hold valid UTF-8 only.
    let Ok(s) = std::str::from_utf8(data) else {
        return Corpus::Reject;
    };
    let c = CompactString::new(s);
    assert_eq!(c.to_lowercase().as_str(), s.to_lowercase());
    assert_eq!(c.to_uppercase().as_str(), s.to_uppercase());
    assert_eq!(c.to_ascii_lowercase().as_str(), s.to_ascii_lowercase());
    assert_eq!(c.to_ascii_uppercase().as_str(), s.to_ascii_uppercase());
    assert_eq!(c.trim(), s.trim());
    assert_eq!(c.repeat(3).as_str(), s.repeat(3));
    let pat = s.chars().next().map(|ch| ch.to_string()).unwrap_or_default();
    if !pat.is_empty() {
        assert_eq!(c.replace(&pat, "xyz").as_str(), s.replace(&pat, "xyz"));
        assert_eq!(c.replacen(&pat, "", 2).as_str(), s.replacen(&pat, "", 2));
    }
    assert_eq!(s.parse::<CompactString>().unwrap(), c);
    assert_eq!(s.to_compact_string(), c);
    assert_eq!(format!("{c}"), s);
    if let Some(ch) = s.chars().next() {
        assert_eq!(ch.to_compact_string().as_str(), ch.to_string());
    }
    if let Ok(n) = s.trim().parse::<i64>() {
        assert_eq!(n.to_compact_string().as_str(), n.to_string());
    }
    Corpus::Keep
});
