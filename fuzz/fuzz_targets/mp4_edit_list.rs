//! Fuzz baz's own MP4 edit-list reader (`baz_core::playback::edit_list`,
//! ADR-0047): arbitrary bytes must produce an answer — `Some` or `None` —
//! never a panic, must leave the reader where it found it, and every trim the
//! reader offers must keep its documented invariant, `lead < end <= media
//! duration`, which is what lets the decoder skip and cap by it without a
//! check of its own.
//!
//! `playback_decode` reaches this reader too, through `AudioSource::open_bytes`,
//! but behind Symphonia's whole probe: an input has to be an MP4 Symphonia
//! accepts before a mutation of its edit list is ever tried, and that target
//! is reported rather than gated (ADR-0046 §4). This one is the reader alone,
//! baz's own code, and gating.
#![no_main]

use std::io::Cursor;

use baz_core::playback::edit_list;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut cursor = Cursor::new(data);
    let found = edit_list::read(&mut cursor).expect("a cursor can always seek back");
    assert_eq!(cursor.position(), 0, "the reader must be left where it was");
    let Some(edits) = found else {
        return;
    };
    for index in 0..edits.track_count() {
        let Some((timescale, duration)) = edits.media_timing(index) else {
            continue;
        };
        if let Some(trim) = edits.trim(index, timescale, duration) {
            assert!(
                trim.lead < trim.end && trim.end <= duration,
                "{trim:?} breaks lead < end <= {duration}"
            );
        }
    }
});
