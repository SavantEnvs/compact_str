#![no_main]
//! Raw bytes through every CompactString decoding constructor, compared with std.
use compact_str::CompactString;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    match (CompactString::from_utf8(data), std::str::from_utf8(data)) {
        (Ok(c), Ok(s)) => {
            assert_eq!(c.as_str(), s);
            assert_eq!(c.is_heap_allocated(), s.len() > 24);
        }
        (Err(a), Err(b)) => assert_eq!(a, b),
        _ => panic!("from_utf8 disagrees with std"),
    }
    assert_eq!(
        CompactString::from_utf8_lossy(data).as_str(),
        String::from_utf8_lossy(data).as_ref()
    );

    let units: Vec<u16> = data
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    match (CompactString::from_utf16(&units), String::from_utf16(&units)) {
        (Ok(c), Ok(s)) => assert_eq!(c.as_str(), s),
        (Err(_), Err(_)) => {}
        _ => panic!("from_utf16 disagrees with std"),
    }
    assert_eq!(
        CompactString::from_utf16_lossy(&units).as_str(),
        String::from_utf16_lossy(&units)
    );
    // Byte-oriented UTF-16 entry points must not panic on any input.
    let _ = CompactString::from_utf16le(data);
    let _ = CompactString::from_utf16be(data);
    let _ = CompactString::from_utf16le_lossy(data);
    let _ = CompactString::from_utf16be_lossy(data);
});
