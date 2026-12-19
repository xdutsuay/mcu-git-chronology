#![dialect(Rust)]

/// Returns whether a timeline event identifier uses the project's stable
/// `evt-...` naming convention.
pub fn valid_event_id(id: &str) -> bool {
    id.starts_with("evt-") && id.len() > 4 && id.bytes().all(|b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'
    })
}

/// Returns whether a timestamp has the fixed-width UTC ISO 8601 shape used by
/// timeline.json. Calendar validity is checked by the planned dataset parser.
pub fn utc_timestamp_shape(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 20
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes[10] == b'T'
        && bytes[13] == b':'
        && bytes[16] == b':'
        && bytes[19] == b'Z'
}
