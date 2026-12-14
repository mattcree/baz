# ADR-0047: AAC plays by its edit list — baz reads four numbers Symphonia leaves on the floor

**Status**: accepted (2026-12-14) · the owner's call, 2026-12-14, choosing the
real fix over re-measuring the tests (`docs/briefs/116-ci-green-and-aac-gapless.md`)
· amends the AAC row of [ADR-0003](0003-stack.md)'s Symphonia decode layer ·
reads untrusted bytes, so it is held to [ADR-0046](0046-a-hostile-file.md) ·
code in `crates/baz-core/src/playback/edit_list.rs`, applied in
`playback/source.rs`

## Context

### What broke

CI went red on macOS and Windows on 2026-09-14 in four AAC tests. Each saw
**1368** frames of excess over a 441,000-frame source where it pinned **1024**.
Linux stayed green. The fixtures are encoded at test time by each runner's own
ffmpeg, and the runners had moved: Ubuntu's apt ships 8.0.1, while Homebrew
and Chocolatey ship 9.1.

The two muxers write the same AAC stream into different headers:

| | ffmpeg ≤ 8 | ffmpeg 9 |
|---|---|---|
| `mvhd` timescale | 1000 | 44100 |
| `elst` | segment 10000 (ms), media time 1024 | segment 441000, media time 1024 |
| `stts` | 431 × 1024, then 1 × 680 | 432 × 1024 |
| `mdhd` duration | 442,024 (priming + music) | 442,368 (priming + music + padding) |

Both edit lists say the same thing exactly: *skip 1024 frames of priming, then
play 441,000.* The `mdhd` duration differs. ffmpeg up to 8 cut the 344 frames
of padding out of the last packet's duration, so the media header ended where
the music did. ffmpeg 9 lets every packet last a whole frame and leaves the
end to the edit list, which is the field whose job that is.

### Why that was a playback bug and not a test bug

baz played AAC by `mdhd`. Symphonia 0.5's ISO-MP4 reader parses `elst` into
`EdtsAtom` and never consults it. It sets `n_frames` from `mdhd` and ignores
`enable_gapless`. The priming at the head had always played as audio. That
was recorded as a known limitation (*"AAC has no gapless trim"*: README,
`FEATURES.md`, `BACKLOG.md`, `playback/mod.rs`), and the docs promised the
rest: *"trailing padding is bounded by the container's declared media duration
and, on the fixture, disappears entirely."* ffmpeg 9 made that sentence false,
so every AAC file from a current encoder also played its padding.
The tests were right to fail. Re-pinning 1024 as 1368, or reading the number
out of the file, would have made them agree with a player that ignored what
the file declared.

The owner's decision (2026-12-14): fix it in this change. Read the edit list,
trim both ends, keep seek, `total_frames` and duration on the trimmed
timeline, and leave a file with no usable edit list exactly as it plays today.

## Decision

### 1. baz reads the edit list itself, before Symphonia's probe

`edit_list::read` runs on the media source before it is wrapped for the probe,
then seeks back to where it started. If the stream opens with `ftyp`, it walks
the top-level boxes by seeking past them, so `mdat` is never read. It reads
`moov`, records the movie timescale (`mvhd`) and, for each `trak` in order,
the media timescale and duration (`mdhd`) and its edit. Anything else is `None`
after one 8-byte read: not an MP4, unseekable, or a `moov` it declines.

Only one shape of edit list is used: exactly one entry, a non-negative
`media_time`, a non-zero `segment_duration`, and rate 1. That is the shape
every encoder writes to declare delay and padding. Empty edits, multi-segment
edits, rate changes and fragmented movies (`mvex`) are real MP4 features this
player does not implement, so they are treated as absent.

### 2. The trim is used only where the walk and Symphonia agree

`AudioSource` applies an edit only when all of these hold:

- the walk read the same `mdhd` timescale and duration for that track index
  as Symphonia did;
- the timescale is the stream's sample rate, so media units are frames;
- the decoder runs at the container's rate.

The first condition answers ADR-0046 §1's real objection to a second parser,
which was *drift*: two parsers disagreeing about where a box ends, and the
guard then refusing a file that plays. Here a disagreement costs the trim and
nothing else.

The third condition excludes HE-AAC. Its decoder runs at half the container's
rate, and its seek path already mixes the two units. HE-AAC stays untrimmed,
as before, and the gap is recorded in `BACKLOG.md`.

### 3. The edit's end is the music's end, to within what the file can say

The segment is in the movie timescale. ffmpeg up to 8 wrote that in
milliseconds and floored it: a 220,487-frame half becomes 4999 ms, or 220,456
frames. So a segment of *n* ticks says only that the music lasts somewhere in
[*n*, *n* + 1) ticks. Of the two ways to be wrong by less than a tick, playing
a few frames of padding is better than cutting a few frames of music, so every
rounding goes toward the music:

- **The segment runs to the last media frame its tick can hold.** That is
  `ceil((n + 1) × media / movie) − 1` frames: 4999 ms is taken as 220,499
  frames, and 10000 ms as 441,044. With equal timescales (ffmpeg 9) this is
  exactly *n* and moves nothing. A floor, or even a ceiling of
  `n × media / movie`, would end a 441,017-frame track written as 10000 ms
  17 frames inside its music (`a_millisecond_segment_never_ends_inside_the_music`).
- **An end within one movie tick of the media's own end is the media's end,**
  and an end past it is clamped.

At most one tick of padding (under a millisecond for ffmpeg) can therefore
play. ffmpeg 9's own decoder
makes the other choice on such a file and cuts 31 frames that the media header
says are music. `aac_m4a_decodes_to_what_ffmpeg_itself_decodes` records that
difference instead of hiding it.

### 4. A seek pre-rolls by the declared priming

An edited track seeks by timestamp in its own media timeline. The reader is
sent to the requested frame, which is `lead` frames *before* the music asked
for, and those frames are discarded through the same residue skip every seek
already uses. The priming is by definition the warm-up a cold decoder needs,
and after a seek the decoder is cold. AAC-LC carries nothing between frames
except the overlap that one decoded frame rebuilds. The result is that an AAC
seek is **sample-exact** against the unseeked decode, the bar ALAC and FLAC
are held to. A seek to 0 decodes exactly what an open does.

### 5. Hostile input: ADR-0046, applied to baz's own parser

- **It never refuses a file.** Every failure answers `None`, which means
  "play as before".
- **It allocates nothing sized by the file.** `moov` is read through
  `Read::take` with a 64 MiB cap, so a length field larger than the file only
  ever allocates what the file holds.
- **Its work is bounded.** It walks at most 256 top-level boxes, 64 tracks and
  1024 children per box. Nothing is recursive, and every offset is
  checked arithmetic on a slice.
- **The trim it returns always satisfies `lead < end <= media duration`.**
  That is the only invariant the decoder relies on.

This is tested at three levels:

- unit tests over constructed boxes, including every one-byte corruption of a
  real header at five values per offset;
- integration tests that corrupt the real fixture's `elst` and `mvhd` fields
  and require the file to play to the rule's length;
- a new gating fuzz target, `mp4_edit_list`, with seeds in both ffmpeg shapes:
  58 million runs in its first three minutes, no finding.

## Evidence

Measured on 2026-12-14 with ffmpeg 7.1.4 (Fedora) and ffmpeg 9.1 (BtbN static
build) as the fixture encoder. Every runner also rewrites its own encode into
*both* header shapes (`restyle_aac` in `tests/playback.rs`), so all three
operating systems prove the same claims whichever ffmpeg they ship:

- A 441,000-frame source decodes to **441,000** frames in both shapes;
  `total_frames` and `duration_ms` agree. Shifted by the priming, the content
  comparison reads 1.01 against the source sine, so priming that came back
  would be unmissable.
- baz's decode equals **ffmpeg's own decode** of the same file to within
  6.6e-7 to 1.3e-6 over every frame both emit.
- Two halves join to **exactly** the source length. The music matches the one
  continuous sine up to the joint and after the second file's onset, and the
  largest step across the joint is 1.3 to 1.6 times a continuous sine's. The
  onset itself is the encoder's: up to 0.85 with ffmpeg 7's encoder and 0.075
  with ffmpeg 9's. The unsplit file has it at its head too, and ffmpeg's
  decoder reproduces it identically.
- Seeks to 0, 1, 20, 5000, 9900, 9990 and 9999 ms are sample-exact and leave
  the exact remainder.
- A file with its edit list removed plays its whole media (441,000 + 1024),
  exactly as before.
- ALAC, whose edit declares no priming, stays bit-exact, and its seeks stay
  sample-exact.

## Consequences

- **AAC albums are gapless.** The known limitation is removed from the README,
  `FEATURES.md`, `BACKLOG.md` and the playback docs. An album encoded by
  ffmpeg, of any version, now joins without the ~23 ms gap (~31 ms from
  ffmpeg 9).
- **Durations shown for AAC tracks shrink by the priming,** and by the
  padding for ffmpeg 9 files. `AudioSource::duration_ms`, which the seek bar
  uses, reports the music's length, which is what the engine plays. The
  library records the same figure: lofty, which reads tags, takes an MP4's
  length from `mdhd`, so for AAC in MP4 the scanner asks `AudioSource` for its
  `duration_ms` instead (`library::played_duration`). That costs the scan one
  extra header read and one decoded packet per AAC file. **Rows already in a
  library keep lofty's longer figure until the file is next rescanned** (when
  it changes, or on a full rescan). There is no migration and no forced
  rescan, so for those rows the list and the seek bar can disagree by about
  23 to 31 ms until then. `the_library_and_the_seek_bar_agree_on_an_aac_tracks_length`
  pins the agreement for newly scanned files.
- **What is still untrimmed is named.** These play their whole media, exactly
  as before, and are recorded in `BACKLOG.md`:
  - HE-AAC (§2);
  - a file whose only delay declaration is iTunes' `iTunSMPB` tag;
  - fragmented MP4;
  - any edit-list shape that §1 does not use.
- **baz now owns a parser.** It is about 200 lines with a fuzz target, and it
  reads four numbers. If Symphonia ever applies `elst` itself (0.6's
  `isomp4` is the place to look), this module should be deleted. The
  agreement check would otherwise keep it harmless but redundant.
