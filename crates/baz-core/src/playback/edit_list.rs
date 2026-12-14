//! The MP4 **edit list**, read by baz because Symphonia 0.5 parses it and
//! never applies it (ADR-0047).
//!
//! An AAC encoder primes its decoder with silence the listener was never
//! meant to hear, and pads the last frame to a whole packet. MP4 says where
//! the music actually is in one place: the track's edit list (`elst`), whose
//! single entry reads *"start `media_time` units into the media, and play
//! `segment_duration` of it"*. A player that ignores it plays the priming at
//! the head of every track and the padding at its tail — a gap at every
//! joint of an album that was encoded to have none.
//!
//! # What this module is, and what it is not
//!
//! It is a reader of **four numbers per track** — the movie timescale (`mvhd`),
//! the media timescale and duration (`mdhd`), and one edit — and nothing
//! else. It is deliberately not the validator ADR-0046 §1 declines to write:
//!
//! - **It never refuses a file.** Every failure, malformation, oversize or
//!   doubt answers `None`, and `None` means *play the file exactly as baz did
//!   before this module existed*. The worst a lying edit list can do is be
//!   ignored.
//! - **It must agree with Symphonia or it is not used.** [`MovieEdits::trim`]
//!   takes the media timescale and duration Symphonia read for the same track
//!   and declines unless this walk read the same two numbers. A disagreement
//!   about where a box ends — the drift ADR-0046 warns of — therefore costs
//!   the trim, never the file.
//! - **It reads only what it needs.** Top-level boxes are skipped by seeking
//!   past them, so `mdat` is never read; only `moov` is held in memory, and only
//!   when it is at most [`MAX_MOOV_BYTES`]. Box counts are bounded, nothing is
//!   recursive, every offset is checked, and no allocation is sized by a
//!   number from the file: `moov` is read through `Read::take`, so a length
//!   field larger than the file allocates only what the file holds.
//!
//! # Which edit lists are used
//!
//! Exactly one entry, a non-negative `media_time`, a non-zero
//! `segment_duration` and a playback rate of exactly 1 — the shape every
//! encoder writes to declare delay and padding. Anything else (an empty edit
//! inserting silence, a multi-segment edit, a rate change) is a real MP4
//! feature this player does not implement, and is treated as absent.
//! A fragmented movie (`mvex`) is treated the same way: its media duration is
//! not in `mdhd`.

use std::io::{self, Read, Seek, SeekFrom};

/// The largest `moov` this module will read, in bytes. A 24-hour AAC
/// audiobook's sample tables come to about 20 MB; anything larger is not a
/// file whose edit list is worth the memory, and it plays untrimmed.
pub const MAX_MOOV_BYTES: u64 = 64 * 1024 * 1024;

/// Top-level boxes walked before giving up on finding `moov`. A real file has
/// a handful (`ftyp`, `free`, `mdat`, `moov`, perhaps `uuid` or `wide`).
const MAX_TOP_LEVEL_BOXES: usize = 256;

/// Tracks recorded from one `moov`. A track past this index has no recorded
/// timing and so plays untrimmed.
const MAX_TRACKS: usize = 64;

/// Children examined inside any one box before the rest are ignored.
const MAX_CHILDREN: usize = 1024;

/// What a movie's header says about the timing of each of its tracks, in
/// `moov` order — the order Symphonia numbers its tracks in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovieEdits {
    /// `mvhd` timescale: the units of every edit's `segment_duration`.
    movie_timescale: u32,
    /// One entry per `trak`, `None` where the track's `mdhd` could not be
    /// read.
    tracks: Vec<Option<TrackTiming>>,
}

/// One track's media header and, when it has a usable one, its edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TrackTiming {
    /// `mdhd` timescale: the units of `media_duration` and `media_time`.
    media_timescale: u32,
    /// `mdhd` duration: the whole decoded length, priming and padding
    /// included, in media units.
    media_duration: u64,
    /// The single usable edit, if the track has one.
    edit: Option<Edit>,
}

/// A single-entry edit: play `segment_duration` (movie units) of the media
/// starting `media_time` (media units) into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Edit {
    segment_duration: u64,
    media_time: u64,
}

/// The part of a track's decoded media to play, in media units: discard the
/// first `lead`, stop at `end`. `lead < end <= media duration` always holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trim {
    /// Units of encoder priming to discard from the head.
    pub lead: u64,
    /// Absolute media position the music ends at; anything after it is
    /// padding.
    pub end: u64,
}

impl Trim {
    /// The playing length, `end - lead`.
    #[must_use]
    pub fn frames(self) -> u64 {
        self.end - self.lead
    }
}

impl MovieEdits {
    /// Number of tracks recorded, in `moov` order.
    #[must_use]
    pub fn track_count(&self) -> usize {
        self.tracks.len()
    }

    /// The media timescale and duration this walk read for track `index`,
    /// for a caller with no other source of them (the fuzz target).
    #[must_use]
    pub fn media_timing(&self, index: usize) -> Option<(u32, u64)> {
        let track = self.tracks.get(index).copied().flatten()?;
        Some((track.media_timescale, track.media_duration))
    }

    /// The trim for track `index`, if it has a usable edit **and** this walk
    /// read the same `mdhd` as the caller's demuxer did (`media_timescale`,
    /// `media_duration`).
    ///
    /// `segment_duration` is in the movie timescale, which is often coarser
    /// than the media's — ffmpeg before 9 wrote it in milliseconds — so the
    /// segment's end is only known to within one movie tick: 10000 ms says the
    /// music lasts somewhere in [10000, 10001) ms. Of the two ways to be wrong
    /// by less than a tick, playing a few frames of padding is better than
    /// cutting a few frames of music, so every rounding goes toward the
    /// music: the segment is taken to run to the *last* media frame its tick
    /// can hold, and an end that lands within one tick of the media's own end
    /// is taken to *be* the media's end. An end past the media's is clamped
    /// to it. Where the two timescales are equal (ffmpeg 9) the segment is
    /// exact and none of this moves it.
    #[must_use]
    pub fn trim(&self, index: usize, media_timescale: u32, media_duration: u64) -> Option<Trim> {
        let track = self.tracks.get(index).copied().flatten()?;
        if track.media_timescale != media_timescale || track.media_duration != media_duration {
            return None;
        }
        let edit = track.edit?;
        if self.movie_timescale == 0 || media_timescale == 0 {
            return None;
        }
        let lead = edit.media_time;
        if lead >= media_duration {
            return None;
        }
        let movie = u128::from(self.movie_timescale);
        let media = u128::from(media_timescale);
        // The largest frame count `f` with `f * movie / media < segment + 1`.
        let segment = ((u128::from(edit.segment_duration) + 1) * media).div_ceil(movie) - 1;
        let tick = media.div_ceil(movie);
        let duration = u128::from(media_duration);
        let end = u128::from(lead) + segment;
        let end = if end >= duration || duration - end < tick {
            media_duration
        } else {
            // `end < duration`, which is a u64.
            u64::try_from(end).ok()?
        };
        (end > lead).then_some(Trim { lead, end })
    }
}

/// Read the edit lists of the MP4 at `reader`'s current position, then put
/// the position back where it was.
///
/// `Ok(None)` for anything that is not an MP4 beginning with `ftyp`, and for
/// every MP4 this module declines to read (see the module docs). The only
/// error is failing to restore the position, after which the reader is not
/// fit to hand to a demuxer.
///
/// # Errors
///
/// The `io::Error` from the final seek back to the starting position.
pub fn read<R: Read + Seek + ?Sized>(reader: &mut R) -> io::Result<Option<MovieEdits>> {
    let Ok(start) = reader.stream_position() else {
        return Ok(None);
    };
    let found = walk_top_level(reader, start);
    reader.seek(SeekFrom::Start(start))?;
    Ok(found)
}

/// A box header read from a stream: its type and the absolute positions of
/// its body and its end (`None` for a box that runs to the end of the file).
struct StreamBox {
    kind: [u8; 4],
    body: u64,
    end: Option<u64>,
}

fn read_stream_box<R: Read + ?Sized>(reader: &mut R, at: u64) -> Option<StreamBox> {
    let mut header = [0u8; 8];
    reader.read_exact(&mut header).ok()?;
    let [s0, s1, s2, s3, k0, k1, k2, k3] = header;
    let kind = [k0, k1, k2, k3];
    let (size, header_len) = match u32::from_be_bytes([s0, s1, s2, s3]) {
        0 => {
            return Some(StreamBox {
                kind,
                body: at.checked_add(8)?,
                end: None,
            });
        }
        1 => {
            let mut large = [0u8; 8];
            reader.read_exact(&mut large).ok()?;
            (u64::from_be_bytes(large), 16)
        }
        small => (u64::from(small), 8),
    };
    if size < header_len {
        return None;
    }
    Some(StreamBox {
        kind,
        body: at.checked_add(header_len)?,
        end: Some(at.checked_add(size)?),
    })
}

fn walk_top_level<R: Read + Seek + ?Sized>(reader: &mut R, start: u64) -> Option<MovieEdits> {
    let mut at = start;
    for index in 0..MAX_TOP_LEVEL_BOXES {
        reader.seek(SeekFrom::Start(at)).ok()?;
        let found = read_stream_box(reader, at)?;
        // The probe's own marker: a stream that does not open with `ftyp`
        // is either not an MP4 or one this module leaves alone.
        if index == 0 && &found.kind != b"ftyp" {
            return None;
        }
        if &found.kind == b"moov" {
            let limit = match found.end {
                Some(end) => end - found.body,
                None => MAX_MOOV_BYTES + 1,
            };
            if found.end.is_some() && limit > MAX_MOOV_BYTES {
                return None;
            }
            let mut moov = Vec::new();
            Read::take(&mut *reader, limit.min(MAX_MOOV_BYTES + 1))
                .read_to_end(&mut moov)
                .ok()?;
            let complete = match found.end {
                Some(_) => moov.len() as u64 == limit,
                None => moov.len() as u64 <= MAX_MOOV_BYTES,
            };
            return complete.then(|| parse_moov(&moov)).flatten();
        }
        at = found.end?;
    }
    None
}

/// A box inside an in-memory buffer: its type and its body.
struct SliceBox<'a> {
    kind: [u8; 4],
    body: &'a [u8],
}

/// Iterate the boxes laid end to end in `buf`, stopping at the first one
/// whose header does not fit or whose declared size does not, and after
/// [`MAX_CHILDREN`].
fn children(buf: &[u8]) -> impl Iterator<Item = SliceBox<'_>> {
    let mut rest = buf;
    std::iter::from_fn(move || {
        let (size, header_len) = match be_u32(rest, 0)? {
            0 => (rest.len() as u64, 8),
            1 => (be_u64(rest, 8)?, 16),
            small => (u64::from(small), 8),
        };
        let kind: [u8; 4] = rest.get(4..8)?.try_into().ok()?;
        let size = usize::try_from(size).ok()?;
        let body = rest.get(header_len..size)?;
        rest = rest.get(size..)?;
        Some(SliceBox { kind, body })
    })
    .take(MAX_CHILDREN)
}

fn child<'a>(buf: &'a [u8], kind: &[u8]) -> Option<&'a [u8]> {
    children(buf).find(|b| b.kind == kind).map(|b| b.body)
}

fn be_u32(buf: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        buf.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn be_u64(buf: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_be_bytes(
        buf.get(at..at.checked_add(8)?)?.try_into().ok()?,
    ))
}

fn parse_moov(moov: &[u8]) -> Option<MovieEdits> {
    let mut movie_timescale = None;
    let mut tracks = Vec::new();
    for found in children(moov) {
        match &found.kind {
            b"mvhd" => movie_timescale = movie_timescale.or_else(|| parse_mvhd(found.body)),
            // Fragmented: the media duration is in the fragments, not `mdhd`.
            b"mvex" => return None,
            b"trak" if tracks.len() < MAX_TRACKS => tracks.push(parse_trak(found.body)),
            _ => {}
        }
    }
    Some(MovieEdits {
        movie_timescale: movie_timescale?,
        tracks,
    })
}

/// `mvhd`'s timescale. Version 0 carries 32-bit times, version 1 64-bit.
fn parse_mvhd(body: &[u8]) -> Option<u32> {
    match body.first()? {
        0 => be_u32(body, 12),
        1 => be_u32(body, 20),
        _ => None,
    }
}

/// `mdhd`'s timescale and duration.
fn parse_mdhd(body: &[u8]) -> Option<(u32, u64)> {
    match body.first()? {
        0 => Some((be_u32(body, 12)?, u64::from(be_u32(body, 16)?))),
        1 => Some((be_u32(body, 20)?, be_u64(body, 24)?)),
        _ => None,
    }
}

fn parse_trak(trak: &[u8]) -> Option<TrackTiming> {
    let (media_timescale, media_duration) = parse_mdhd(child(child(trak, b"mdia")?, b"mdhd")?)?;
    let edit = child(trak, b"edts")
        .and_then(|edts| child(edts, b"elst"))
        .and_then(parse_elst);
    Some(TrackTiming {
        media_timescale,
        media_duration,
        edit,
    })
}

/// The edit, if the list is the single-entry, rate-1, non-empty shape the
/// module docs describe.
fn parse_elst(body: &[u8]) -> Option<Edit> {
    if be_u32(body, 4)? != 1 {
        return None;
    }
    let (segment_duration, media_time, rate) = match body.first()? {
        0 => (
            u64::from(be_u32(body, 8)?),
            i64::from(be_u32(body, 12)?.cast_signed()),
            be_u32(body, 16)?,
        ),
        1 => (
            be_u64(body, 8)?,
            be_u64(body, 16)?.cast_signed(),
            be_u32(body, 24)?,
        ),
        _ => return None,
    };
    // Rate 1.0 is the 16.16 fixed-point integer 1, fraction 0.
    if rate != 0x0001_0000 || segment_duration == 0 {
        return None;
    }
    Some(Edit {
        segment_duration,
        media_time: u64::try_from(media_time).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// One box: big-endian size, type, body.
    fn boxed(kind: &[u8], body: &[u8]) -> Vec<u8> {
        assert_eq!(kind.len(), 4, "a box type is four bytes");
        let size = u32::try_from(body.len() + 8).expect("test box fits u32");
        let mut out = size.to_be_bytes().to_vec();
        out.extend_from_slice(kind);
        out.extend_from_slice(body);
        out
    }

    fn mvhd_v0(timescale: u32) -> Vec<u8> {
        let mut body = vec![0u8; 100];
        body[12..16].copy_from_slice(&timescale.to_be_bytes());
        boxed(b"mvhd", &body)
    }

    fn mdhd_v0(timescale: u32, duration: u32) -> Vec<u8> {
        let mut body = vec![0u8; 24];
        body[12..16].copy_from_slice(&timescale.to_be_bytes());
        body[16..20].copy_from_slice(&duration.to_be_bytes());
        boxed(b"mdhd", &body)
    }

    fn elst_v0(entries: &[(u32, i32, u32)]) -> Vec<u8> {
        let mut body = vec![0u8; 4];
        let count = u32::try_from(entries.len()).expect("few entries");
        body.extend_from_slice(&count.to_be_bytes());
        for &(segment, media_time, rate) in entries {
            body.extend_from_slice(&segment.to_be_bytes());
            body.extend_from_slice(&media_time.to_be_bytes());
            body.extend_from_slice(&rate.to_be_bytes());
        }
        boxed(b"elst", &body)
    }

    fn trak(elst: Option<Vec<u8>>, mdhd: &[u8]) -> Vec<u8> {
        let mut body = boxed(b"tkhd", &[0u8; 84]);
        if let Some(elst) = elst {
            body.extend(boxed(b"edts", &elst));
        }
        body.extend(boxed(b"mdia", mdhd));
        boxed(b"trak", &body)
    }

    /// `ftyp`, an `mdat` of `mdat_len` zero bytes, then `moov` — the layout
    /// ffmpeg writes without `+faststart`.
    fn file(moov_body: &[u8], mdat_len: usize) -> Vec<u8> {
        let mut out = boxed(b"ftyp", b"M4A \0\0\x02\0isomiso2");
        out.extend(boxed(b"mdat", &vec![0u8; mdat_len]));
        out.extend(boxed(b"moov", moov_body));
        out
    }

    /// The shape ffmpeg 9 writes: movie timescale = media timescale, the
    /// segment exact, the padding inside `mdhd`.
    fn ffmpeg9_aac() -> Vec<u8> {
        let mut moov = mvhd_v0(44_100);
        moov.extend(trak(
            Some(elst_v0(&[(441_000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 442_368),
        ));
        file(&moov, 64)
    }

    fn read_bytes(bytes: &[u8]) -> Option<MovieEdits> {
        let mut cursor = Cursor::new(bytes);
        let found = read(&mut cursor).expect("a cursor can always seek back");
        assert_eq!(cursor.position(), 0, "the reader must be left where it was");
        found
    }

    #[test]
    fn the_ffmpeg_9_shape_trims_priming_and_padding() {
        let edits = read_bytes(&ffmpeg9_aac()).expect("edits");
        assert_eq!(edits.track_count(), 1);
        assert_eq!(
            edits.trim(0, 44_100, 442_368),
            Some(Trim {
                lead: 1024,
                end: 442_024
            })
        );
        assert_eq!(
            edits.trim(0, 44_100, 442_368).map(Trim::frames),
            Some(441_000)
        );
    }

    /// ffmpeg before 9 writes the segment in milliseconds and the padding
    /// nowhere: 220,513 frames is 5000.29 ms, written as 5000, and the media
    /// ends exactly where the music does. Within one movie tick of the media
    /// end, the end is the media end — the 13 frames are music.
    #[test]
    fn a_millisecond_segment_snaps_to_the_media_end_within_one_tick() {
        let mut moov = mvhd_v0(1000);
        moov.extend(trak(
            Some(elst_v0(&[(5000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 221_537),
        ));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        let trim = edits.trim(0, 44_100, 221_537).expect("trim");
        assert_eq!(
            trim,
            Trim {
                lead: 1024,
                end: 221_537
            }
        );
        assert_eq!(trim.frames(), 220_513);
    }

    /// A millisecond segment never ends inside the music (the review's case).
    /// 441,017 frames of music is 10000.39 ms, written as 10000, with the
    /// padding left in the media (442,368). Converted as a floor — or as a
    /// ceiling, since 10000 x 44.1 is exact — the end is 441,000 frames in,
    /// 17 short of the music, and too far from the media's end for the
    /// one-tick snap to rescue. Taken to the last frame 10000 ms can hold
    /// (441,044), it plays all the music and at most one tick of padding.
    #[test]
    fn a_millisecond_segment_never_ends_inside_the_music() {
        let mut moov = mvhd_v0(1000);
        moov.extend(trak(
            Some(elst_v0(&[(10_000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 442_368),
        ));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        let trim = edits.trim(0, 44_100, 442_368).expect("trim");
        assert_eq!(trim.lead, 1024);
        assert!(trim.frames() >= 441_017, "cuts music: {trim:?}");
        assert!(
            trim.frames() < 441_017 + 45,
            "more than a tick of padding: {trim:?}"
        );
        assert_eq!(trim.frames(), 441_044);
    }

    /// Where the movie and media timescales agree, the segment is exact and
    /// the tick rounding moves nothing: ffmpeg 9's 344 frames of padding are
    /// cut to the frame.
    #[test]
    fn an_exact_segment_is_not_widened() {
        let edits = read_bytes(&ffmpeg9_aac()).expect("edits");
        assert_eq!(
            edits.trim(0, 44_100, 442_368).map(Trim::frames),
            Some(441_000)
        );
    }

    /// A segment rounded *up* past the media's end is clamped to it.
    #[test]
    fn a_segment_past_the_media_end_is_clamped() {
        let mut moov = mvhd_v0(1000);
        moov.extend(trak(
            Some(elst_v0(&[(5001, 0, 0x0001_0000)])),
            &mdhd_v0(44_100, 220_513),
        ));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        assert_eq!(
            edits.trim(0, 44_100, 220_513),
            Some(Trim {
                lead: 0,
                end: 220_513
            })
        );
    }

    /// The walk must read the same `mdhd` the demuxer did, or its edit is
    /// not used: a disagreement costs the trim, never the file.
    #[test]
    fn an_edit_is_used_only_when_the_demuxer_read_the_same_media_header() {
        let edits = read_bytes(&ffmpeg9_aac()).expect("edits");
        assert_eq!(edits.trim(0, 48_000, 442_368), None);
        assert_eq!(edits.trim(0, 44_100, 442_367), None);
        assert_eq!(edits.trim(1, 44_100, 442_368), None, "no such track");
    }

    #[test]
    fn edit_lists_this_player_does_not_implement_are_treated_as_absent() {
        let unusable: [&[(u32, i32, u32)]; 6] = [
            &[],
            // An empty edit (silence) ahead of the media.
            &[(1000, -1, 0x0001_0000), (441_000, 1024, 0x0001_0000)],
            &[(441_000, -1, 0x0001_0000)],
            // Half speed.
            &[(441_000, 1024, 0x0000_8000)],
            &[(0, 1024, 0x0001_0000)],
            &[(441_000, 1024, 0x0001_0000), (441_000, 1024, 0x0001_0000)],
        ];
        for entries in unusable {
            let mut moov = mvhd_v0(44_100);
            moov.extend(trak(Some(elst_v0(entries)), &mdhd_v0(44_100, 442_368)));
            let edits = read_bytes(&file(&moov, 8)).expect("the movie is still read");
            assert_eq!(edits.trim(0, 44_100, 442_368), None, "{entries:?}");
        }
    }

    #[test]
    fn a_lead_at_or_past_the_media_end_is_not_a_trim() {
        for media_time in [442_368, 500_000, i32::MAX] {
            let mut moov = mvhd_v0(44_100);
            moov.extend(trak(
                Some(elst_v0(&[(441_000, media_time, 0x0001_0000)])),
                &mdhd_v0(44_100, 442_368),
            ));
            let edits = read_bytes(&file(&moov, 8)).expect("edits");
            assert_eq!(edits.trim(0, 44_100, 442_368), None, "{media_time}");
        }
    }

    #[test]
    fn a_track_with_no_edit_list_has_no_trim() {
        let mut moov = mvhd_v0(44_100);
        moov.extend(trak(None, &mdhd_v0(44_100, 442_368)));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        assert_eq!(edits.media_timing(0), Some((44_100, 442_368)));
        assert_eq!(edits.trim(0, 44_100, 442_368), None);
    }

    /// Tracks are counted in `moov` order, so a video track ahead of the
    /// audio keeps the audio at index 1, where Symphonia puts it.
    #[test]
    fn tracks_are_numbered_in_moov_order() {
        let mut moov = mvhd_v0(1000);
        moov.extend(trak(
            Some(elst_v0(&[(10_000, 0, 0x0001_0000)])),
            &mdhd_v0(12_800, 128_000),
        ));
        moov.extend(trak(
            Some(elst_v0(&[(10_000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 442_024),
        ));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        assert_eq!(edits.track_count(), 2);
        assert_eq!(
            edits.trim(1, 44_100, 442_024),
            Some(Trim {
                lead: 1024,
                end: 442_024
            })
        );
    }

    #[test]
    fn a_fragmented_movie_is_left_alone() {
        let mut moov = mvhd_v0(44_100);
        moov.extend(trak(
            Some(elst_v0(&[(441_000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 0),
        ));
        moov.extend(boxed(b"mvex", &[]));
        assert_eq!(read_bytes(&file(&moov, 8)), None);
    }

    #[test]
    fn only_a_stream_opening_with_ftyp_is_read() {
        let mut moov = mvhd_v0(44_100);
        moov.extend(trak(
            Some(elst_v0(&[(441_000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 442_368),
        ));
        assert_eq!(read_bytes(&boxed(b"moov", &moov)), None);
        assert_eq!(read_bytes(b"RIFF\0\0\0\0WAVEfmt "), None);
        assert_eq!(read_bytes(b""), None);
    }

    /// The reader is put back where it was found, wherever that is, so the
    /// demuxer that runs next sees exactly the stream it would have.
    #[test]
    fn the_position_is_restored_from_wherever_it_started() {
        let mut bytes = b"junk".to_vec();
        bytes.extend(ffmpeg9_aac());
        let mut cursor = Cursor::new(bytes);
        cursor.set_position(4);
        let edits = read(&mut cursor).expect("seek back").expect("edits");
        assert_eq!(cursor.position(), 4);
        assert!(edits.trim(0, 44_100, 442_368).is_some());
    }

    #[test]
    fn sixty_four_bit_boxes_and_version_1_headers_are_read() {
        let mut movie_header = vec![1u8, 0, 0, 0];
        movie_header.extend([0u8; 16]);
        movie_header.extend(44_100u32.to_be_bytes());
        movie_header.extend([0u8; 88]);
        let mut media_header = vec![1u8, 0, 0, 0];
        media_header.extend([0u8; 16]);
        media_header.extend(44_100u32.to_be_bytes());
        media_header.extend(442_368u64.to_be_bytes());
        media_header.extend([0u8; 4]);
        let mut elst = vec![1u8, 0, 0, 0];
        elst.extend(1u32.to_be_bytes());
        elst.extend(441_000u64.to_be_bytes());
        elst.extend(1024i64.to_be_bytes());
        elst.extend(0x0001_0000u32.to_be_bytes());
        let mut trak_body = boxed(b"edts", &boxed(b"elst", &elst));
        trak_body.extend(boxed(b"mdia", &boxed(b"mdhd", &media_header)));
        let mut moov = boxed(b"mvhd", &movie_header);
        moov.extend(boxed(b"trak", &trak_body));
        // A 64-bit `mdat` header ahead of it, as a file over 4 GB has.
        let mut bytes = boxed(b"ftyp", b"M4A \0\0\0\0");
        bytes.extend(1u32.to_be_bytes());
        bytes.extend(b"mdat");
        bytes.extend(24u64.to_be_bytes());
        bytes.extend([0u8; 8]);
        bytes.extend(boxed(b"moov", &moov));
        let edits = read_bytes(&bytes).expect("edits");
        assert_eq!(
            edits.trim(0, 44_100, 442_368),
            Some(Trim {
                lead: 1024,
                end: 442_024
            })
        );
    }

    /// A `moov` that runs to the end of the file (size 0) is read too.
    #[test]
    fn a_moov_that_runs_to_the_end_of_the_file_is_read() {
        let full = ffmpeg9_aac();
        let moov_at = full.windows(4).rposition(|w| w == b"moov").expect("a moov") - 4;
        let mut bytes = full.clone();
        bytes[moov_at..moov_at + 4].copy_from_slice(&0u32.to_be_bytes());
        assert_eq!(&bytes[moov_at + 4..moov_at + 8], b"moov");
        assert_eq!(read_bytes(&bytes), read_bytes(&full));
    }

    // -- Hostile input (ADR-0046): every answer is `None`, never a panic, and
    // -- no allocation is sized by the file.

    #[test]
    fn a_moov_larger_than_the_cap_is_not_read() {
        let mut bytes = boxed(b"ftyp", b"M4A \0\0\0\0");
        let size = u32::try_from(MAX_MOOV_BYTES + 9).expect("cap fits u32");
        bytes.extend(size.to_be_bytes());
        bytes.extend(b"moov");
        assert_eq!(read_bytes(&bytes), None);
    }

    /// A `moov` declaring 4 GB over a file that holds a few bytes allocates
    /// what the file holds, finds it short, and declines.
    #[test]
    fn a_moov_longer_than_the_file_is_not_read() {
        let mut bytes = boxed(b"ftyp", b"M4A \0\0\0\0");
        bytes.extend(1u32.to_be_bytes());
        bytes.extend(b"moov");
        bytes.extend(u64::MAX.to_be_bytes());
        bytes.extend(mvhd_v0(44_100));
        assert_eq!(read_bytes(&bytes), None);
        let mut bytes = boxed(b"ftyp", b"M4A \0\0\0\0");
        bytes.extend(4096u32.to_be_bytes());
        bytes.extend(b"moov");
        bytes.extend(mvhd_v0(44_100));
        assert_eq!(read_bytes(&bytes), None);
    }

    #[test]
    fn sizes_that_cannot_be_box_sizes_end_the_walk() {
        for size in [2u32, 7] {
            let mut bytes = boxed(b"ftyp", b"M4A \0\0\0\0");
            bytes.extend(size.to_be_bytes());
            bytes.extend(b"mdat");
            bytes.extend(ffmpeg9_aac());
            assert_eq!(read_bytes(&bytes), None, "size {size}");
        }
        // A 64-bit size too small for its own 16-byte header, and one that
        // overflows the position it is added to.
        for large in [15u64, u64::MAX] {
            let mut bytes = boxed(b"ftyp", b"M4A \0\0\0\0");
            bytes.extend(1u32.to_be_bytes());
            bytes.extend(b"mdat");
            bytes.extend(large.to_be_bytes());
            bytes.extend(ffmpeg9_aac());
            assert_eq!(read_bytes(&bytes), None, "large size {large}");
        }
    }

    #[test]
    fn a_walk_through_endless_tiny_boxes_gives_up() {
        let mut bytes = boxed(b"ftyp", b"M4A \0\0\0\0");
        for _ in 0..MAX_TOP_LEVEL_BOXES {
            bytes.extend(boxed(b"free", &[]));
        }
        bytes.extend(boxed(b"moov", &mvhd_v0(44_100)));
        assert_eq!(read_bytes(&bytes), None);
    }

    #[test]
    fn a_child_that_overruns_its_parent_is_not_read() {
        let mut moov = mvhd_v0(44_100);
        let mut bad_trak = trak(
            Some(elst_v0(&[(441_000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 442_368),
        );
        // The `trak` claims one byte more than `moov` has left.
        let claimed = u32::try_from(bad_trak.len() + 1).expect("fits");
        bad_trak[0..4].copy_from_slice(&claimed.to_be_bytes());
        moov.extend(bad_trak);
        let edits = read_bytes(&file(&moov, 8)).expect("the movie header is fine");
        assert_eq!(edits.track_count(), 0);
    }

    #[test]
    fn an_elst_claiming_more_entries_than_it_holds_is_not_read() {
        let mut elst = vec![0u8; 4];
        elst.extend(u32::MAX.to_be_bytes());
        let mut moov = mvhd_v0(44_100);
        moov.extend(trak(Some(boxed(b"elst", &elst)), &mdhd_v0(44_100, 442_368)));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        assert_eq!(edits.trim(0, 44_100, 442_368), None);
        // One entry declared, half of it present.
        let mut elst = vec![0u8; 4];
        elst.extend(1u32.to_be_bytes());
        elst.extend(441_000u32.to_be_bytes());
        let mut moov = mvhd_v0(44_100);
        moov.extend(trak(Some(boxed(b"elst", &elst)), &mdhd_v0(44_100, 442_368)));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        assert_eq!(edits.trim(0, 44_100, 442_368), None);
    }

    #[test]
    fn a_zero_timescale_is_no_trim_rather_than_a_division() {
        let mut moov = mvhd_v0(0);
        moov.extend(trak(
            Some(elst_v0(&[(441_000, 1024, 0x0001_0000)])),
            &mdhd_v0(44_100, 442_368),
        ));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        assert_eq!(edits.trim(0, 44_100, 442_368), None);
        let mut moov = mvhd_v0(44_100);
        moov.extend(trak(
            Some(elst_v0(&[(441_000, 1024, 0x0001_0000)])),
            &mdhd_v0(0, 442_368),
        ));
        let edits = read_bytes(&file(&moov, 8)).expect("edits");
        assert_eq!(edits.trim(0, 0, 442_368), None);
    }

    /// Extreme but well-formed numbers stay inside the arithmetic: the largest
    /// segment a version-1 `elst` can hold, at the coarsest timescale ratio.
    #[test]
    fn extreme_numbers_saturate_into_the_media_end() {
        let edits = MovieEdits {
            movie_timescale: 1,
            tracks: vec![Some(TrackTiming {
                media_timescale: u32::MAX,
                media_duration: u64::MAX,
                edit: Some(Edit {
                    segment_duration: u64::MAX,
                    media_time: u64::MAX - 1,
                }),
            })],
        };
        assert_eq!(
            edits.trim(0, u32::MAX, u64::MAX),
            Some(Trim {
                lead: u64::MAX - 1,
                end: u64::MAX
            })
        );
    }

    /// Every one-byte corruption of a real header, at every offset, comes
    /// back as an answer — `Some` or `None` — and every trim it yields keeps
    /// `lead < end <= media duration`. The deterministic sibling of the
    /// `mp4_edit_list` fuzz target.
    #[test]
    fn no_one_byte_corruption_panics_or_breaks_the_trim_invariant() {
        let clean = ffmpeg9_aac();
        for at in 0..clean.len() {
            for value in [0x00u8, 0x01, 0x7f, 0x80, 0xff] {
                let mut bytes = clean.clone();
                bytes[at] = value;
                let Some(edits) = read_bytes(&bytes) else {
                    continue;
                };
                for index in 0..edits.track_count() {
                    let Some((timescale, duration)) = edits.media_timing(index) else {
                        continue;
                    };
                    if let Some(trim) = edits.trim(index, timescale, duration) {
                        assert!(trim.lead < trim.end && trim.end <= duration, "{trim:?}");
                    }
                }
            }
        }
    }
}
