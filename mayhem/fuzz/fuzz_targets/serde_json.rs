#![no_main]
//! serde Deserialize impl for CompactString via serde_json, compared with String.
use compact_str::CompactString;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    match (
        serde_json::from_slice::<CompactString>(data),
        serde_json::from_slice::<String>(data),
    ) {
        (Ok(c), Ok(s)) => {
            assert_eq!(c.as_str(), s);
            // round trip
            let enc = serde_json::to_vec(&c).unwrap();
            assert_eq!(serde_json::from_slice::<CompactString>(&enc).unwrap(), c);
        }
        (Err(_), Err(_)) => {}
        _ => panic!("CompactString and String deserialization disagree"),
    }
    if let (Ok(a), Ok(b)) = (
        serde_json::from_slice::<Vec<CompactString>>(data),
        serde_json::from_slice::<Vec<String>>(data),
    ) {
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(b.iter()) {
            assert_eq!(x.as_str(), y.as_str());
        }
    }
});
