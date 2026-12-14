# Seed corpus

One real input per shape each target parses, so a fuzz run starts from
something rather than from nothing. Read by CI's `fuzz` job as a second
corpus directory (`cargo fuzz run <target> <working corpus> fuzz/seeds/<target>`)
and never written to; the working corpus lives in `fuzz/corpus/`, which is
ignored.

Audio seeds are a 50 ms 440 Hz sine at 8 kHz mono, one file per codec baz
decodes, named without extensions because `.flac` and `.wav` are ignored
repository-wide. Regenerate them from `sine-wav` with ffmpeg; the text seeds
are the documented line formats, copied from the tests that pin them.

`mp4_edit_list` reads only an MP4's header, so its seeds are the same sine
in the shapes an edit list arrives in: AAC as ffmpeg up to 8 muxes it
(millisecond movie timescale, padding cut from the last packet), AAC as
ffmpeg 9 muxes it (sample-rate movie timescale, padding left to the edit),
and ALAC (an edit with no priming). `sine-aac-m4a-ffmpeg8` is
`playback_decode/sine-aac-m4a`; `sine-aac-m4a-ffmpeg9` was encoded from
`sine-wav` by ffmpeg 9.1 (ADR-0047).
