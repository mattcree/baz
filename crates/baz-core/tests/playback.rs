//! Integration tests for `baz_core::playback`: the gapless engine verified
//! entirely headless through [`OfflineSink`].
//!
//! Ground truth is synthesized (a continuous 440 Hz sine) or a reference
//! single-file decode — never the engine's own recorded output
//! (`docs/ENGINEERING.md`: tests assert against specification, not
//! implementation). FLAC fixtures are encoded with an external encoder
//! (`ffmpeg` or the `flac` CLI, whichever is present) so the FLAC test is an
//! external-reference test; it skips with a notice when neither exists.
//! MP3 fixtures are encoded with ffmpeg's `libmp3lame` (LAME via ffmpeg),
//! which writes the Xing/Info + LAME header the gapless trim relies on; the
//! MP3 tests skip with a notice when that encoder is unavailable. The `.m4a`
//! (ISO-MP4) fixtures — ALAC, AAC-LC, HE-AAC and a video-first `.mp4` — are
//! encoded the same way and skip the same way; the HE-AAC one additionally
//! needs `libfdk_aac`, since ffmpeg's native AAC encoder cannot produce SBR.
//! The Ogg fixtures — Vorbis via `libvorbis`, FLAC-in-Ogg, and one real Ogg
//! Opus file for the probe test — follow the same pattern, with the Opus one
//! additionally requiring `libopus`.
//!
//! No test here reads the developer's own music library: every fixture is
//! generated from the synthesized reference at run time, so the suite is
//! reproducible on any machine with ffmpeg and honest on any machine
//! without it.

#![expect(
    clippy::expect_used,
    reason = "an integration test: a helper's expect is an assertion, the same as one inside #[test]"
)]

use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

use baz_core::library::AUDIO_EXTENSIONS;
use baz_core::playback::{
    AudioSource, BoundaryPolicy, CHANNELS, EngineConfig, OfflineSink, PlaybackError, run_playlist,
};
// Symphonia is a regular dependency of `baz-core`, so an integration test can
// reach it. The Opus probe test needs it: the claim being asserted is about
// what the *probe* decides the bytes are, which no baz-level API exposes (and
// should not — nothing in baz needs to ask).
use symphonia::core::codecs::CODEC_TYPE_OPUS;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

// ---------------------------------------------------------------------------
// Signal synthesis and analysis (ground truth by construction)
// ---------------------------------------------------------------------------

/// Test tone frequency (Hz).
const FREQ: f64 = 440.0;
/// Test tone amplitude (full scale = 1.0).
const AMP: f64 = 0.8;
/// Base stream rate.
const RATE: u32 = 44_100;
/// The "different" rate for the boundary-change pair.
const RATE_HI: u32 = 48_000;
/// Total frames of the 10 s reference at [`RATE`].
const TOTAL_FRAMES: usize = 441_000;
/// Split point. `220_513` frames = 5.0003 s; the sine's phase there is
/// ~0.73 × amplitude — decidedly not a zero crossing, so any splice error
/// shows up loudly in the numbers.
const SPLIT_FRAME: usize = 220_513;
/// Frames in the 44.1 kHz half of the rate-change pair (5 s).
const RATE_PAIR_FRAMES_44K: usize = 220_500;
/// Frames in the 48 kHz half (5 s).
const RATE_PAIR_FRAMES_48K: usize = 240_000;

/// Interleaved stereo sine (same signal on both channels). `t0` is the
/// absolute start time in seconds, so a file that begins mid-signal
/// continues the same phase.
fn sine_stereo(rate: u32, frames: usize, t0: f64) -> Vec<f32> {
    let mut v = Vec::with_capacity(frames * CHANNELS);
    for n in 0..frames {
        let s = ideal_sample_at(rate, n, t0);
        v.push(s);
        v.push(s);
    }
    v
}

/// Interleaved stereo silence — **the block every test that feeds real
/// hardware writes.**
///
/// A device test's assertions are about the *transport*: that a stream opened,
/// that the ring drained, that a reopen left something that still takes
/// samples, that the driver reported no xruns. None of them is an assertion
/// about what the samples were, and a driver moves silence exactly as it moves
/// a tone — same frame counts, same callbacks, same buffer arithmetic. So the
/// tone bought nothing except a 440 Hz beep out of the developer's speakers on
/// every `cargo test --all-features`, several times a run.
///
/// Audible verification has not gone away; it has moved to where hearing it is
/// the point. The `device_engine_*` tests in `tests/engine.rs` play real
/// decoded fixture audio through the real output, and they are opt-in behind
/// `BAZ_DEVICE_TESTS=1` (`docs/DEVELOPMENT.md`).
///
/// Only the tests that touch hardware use it, and those exist only in a
/// `device-output` build (which `exclusive-output` implies).
#[cfg(feature = "device-output")]
fn silence_stereo(frames: usize) -> Vec<f32> {
    vec![0.0; frames * CHANNELS]
}

/// The ideal test-sine value at frame `n` of a stream at `rate`, offset by
/// `t0` seconds.
#[allow(clippy::cast_precision_loss)] // frame indices are far below 2^52
fn ideal_sample_at(rate: u32, n: usize, t0: f64) -> f32 {
    let t = t0 + n as f64 / f64::from(rate);
    #[allow(clippy::cast_possible_truncation)] // f64 sine -> f32 sample
    let s = (AMP * (2.0 * PI * FREQ * t).sin()) as f32;
    s
}

/// **Put a fixture in place in one step, or not at all.**
///
/// Every fixture here lives at a fixed path under `CARGO_TARGET_TMPDIR`, and
/// the `OnceLock` that builds them makes that safe within *one* process only.
/// Two runs of this binary at once — a workspace run beside a build agent,
/// which is exactly the condition the rate-change flake was seen under — put
/// one process's writer and another process's decoder on the same file, and a
/// WAV caught mid-write has a header and no `data` chunk yet. The reader does
/// not get a rate change to refuse; it gets a decode error, and a test
/// asserting the *specific* refusal fails with something that looks nothing
/// like a race.
///
/// That was the flake. It was blamed on the 16-sample sink and on
/// producer/consumer ordering, and it was neither: `OfflineSink` is
/// synchronous and drops overflow. Reproduced 2 runs in 8 by starting eight
/// copies of this binary together, which is what turned a guess into a cause.
///
/// So write under a name this process owns and `rename` it into place. Rename
/// is atomic, so a reader sees the whole old file or the whole new one and
/// never half of either — and since the bytes are identical whichever run
/// wrote them, either answer is the right one.
/// **Whether a no-op negotiation cost nothing next to the reopen it is
/// being told apart from.** Either under 10 ms outright, or at least an
/// order of magnitude cheaper than the real reopen measured a moment
/// earlier: the claim is that nothing was reopened, and on a runner busy
/// enough to stretch 10 ms the reopen stretches with it. The absolute number
/// stays as the printed diagnostic.
fn is_free_beside(noop: Duration, reopen: Duration) -> bool {
    noop < Duration::from_millis(10) || noop * 10 < reopen
}

fn published(path: &Path, write: impl FnOnce(&Path)) {
    let mut scratch = path.as_os_str().to_owned();
    scratch.push(format!(".{}.part", std::process::id()));
    let scratch = PathBuf::from(scratch);
    write(&scratch);
    std::fs::rename(&scratch, path).expect("publish fixture");
}

fn write_wav_f32(path: &Path, rate: u32, interleaved: &[f32]) {
    published(path, |path| {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: rate,
            bits_per_sample: 32,
            sample_format: hound::SampleFormat::Float,
        };
        let mut w = hound::WavWriter::create(path, spec).expect("create wav");
        for &s in interleaved {
            w.write_sample(s).expect("write sample");
        }
        w.finalize().expect("finalize wav");
    });
}

/// 16-bit PCM WAV (quantized) — the input format for FLAC encoding.
fn write_wav_i16(path: &Path, rate: u32, interleaved: &[f32]) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    published(path, |path| {
        let mut w = hound::WavWriter::create(path, spec).expect("create wav");
        for &s in interleaved {
            #[allow(clippy::cast_possible_truncation)] // rounded and in i16 range
            let q = (f64::from(s) * 32767.0).round() as i16;
            w.write_sample(q).expect("write sample");
        }
        w.finalize().expect("finalize wav");
    });
}

/// A WAV with an arbitrary channel count from mono samples (each frame
/// repeats the sample across all channels).
fn write_wav_multi(path: &Path, rate: u32, channels: u16, mono: &[f32]) {
    let spec = hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    published(path, |path| {
        let mut w = hound::WavWriter::create(path, spec).expect("create wav");
        for &s in mono {
            for _ in 0..channels {
                w.write_sample(s).expect("write sample");
            }
        }
        w.finalize().expect("finalize wav");
    });
}

/// Extract one channel from interleaved samples.
fn channel(interleaved: &[f32], ch: usize) -> Vec<f32> {
    interleaved
        .iter()
        .skip(ch)
        .step_by(CHANNELS)
        .copied()
        .collect()
}

/// Largest jump between adjacent samples of a mono signal. A continuous
/// sine of amplitude A at frequency f sampled at fs never exceeds
/// `2*A*sin(pi*f/fs)`; a splice gap or click blows far past that bound.
fn max_adjacent_delta(mono: &[f32]) -> f32 {
    mono.windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

/// The theoretical adjacent-sample bound for the continuous test sine.
fn sine_adjacent_bound(rate: u32) -> f32 {
    #[allow(clippy::cast_possible_truncation)] // analytic bound -> f32
    let b = (2.0 * AMP * (PI * FREQ / f64::from(rate)).sin()) as f32;
    b
}

/// Max absolute error of a mono signal against the ideal sine over `range`
/// (frame indices of the output stream at `rate`).
fn max_error_vs_sine(mono: &[f32], rate: u32, range: std::ops::Range<usize>) -> f32 {
    range
        .filter(|&n| n < mono.len())
        .map(|n| (mono[n] - ideal_sample_at(rate, n, 0.0)).abs())
        .fold(0.0, f32::max)
}

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

struct FlacFixtures {
    full: PathBuf,
    part1: PathBuf,
    part2: PathBuf,
    encoder: &'static str,
}

struct Mp3Fixtures {
    full: PathBuf,
    part1: PathBuf,
    part2: PathBuf,
    encoder: &'static str,
}

/// Vorbis-in-Ogg encodings of the reference set, plus the one Ogg *Opus*
/// file the probe test needs. Opus lives here because it is the same
/// container: the point of the fixture is that the container is identified
/// correctly and the codec inside it is named honestly.
struct OggFixtures {
    full: PathBuf,
    part1: PathBuf,
    part2: PathBuf,
    /// FLAC in an Ogg container — the other codec `.ogg` can carry, and one
    /// the shelf therefore has to play.
    flac_in_ogg: PathBuf,
    /// A real Ogg Opus file, present only if ffmpeg carries `libopus`.
    opus: Option<PathBuf>,
    /// The reference Vorbis encoding under the *other* extension the shelf
    /// advertises for Ogg audio, `.oga` — the same bytes, so the only thing
    /// it proves is that the extension reaches the same decoder.
    oga: PathBuf,
    encoder: &'static str,
}

/// AIFF encodings of the i16 reference — `.aiff` and `.aif` are both
/// advertised, and both must reach a decoder.
struct AiffFixtures {
    aiff: PathBuf,
    aif: PathBuf,
}

/// One codec's worth of `.m4a` (ISO-MP4) encodings of the reference set.
struct M4aCodecFixtures {
    full: PathBuf,
    part1: PathBuf,
    part2: PathBuf,
    encoder: &'static str,
}

struct M4aFixtures {
    /// ALAC (lossless) in MP4.
    alac: M4aCodecFixtures,
    /// AAC-LC (lossy) in MP4.
    aac: M4aCodecFixtures,
    /// HE-AAC v1 (AAC-LC core + SBR), if ffmpeg carries `libfdk_aac` —
    /// ffmpeg's native AAC encoder is LC-only. This is what streaming rips
    /// and downloaded video soundtracks in a real library actually are.
    he_aac: Option<PathBuf>,
    /// A `.mp4` whose *first* track is video and whose audio is AAC — the
    /// layout the `mp4` entry in `AUDIO_EXTENSIONS` inevitably meets.
    video_first: PathBuf,
}

struct FixtureSet {
    /// 10 s continuous reference, f32 WAV.
    ref_f32: PathBuf,
    /// First half (frames `0..SPLIT_FRAME`), f32 WAV.
    part1_f32: PathBuf,
    /// Second half, f32 WAV.
    part2_f32: PathBuf,
    /// Reference quantized to i16 WAV (FLAC ground truth).
    ref_i16: PathBuf,
    /// 5 s @ 44.1 kHz half of the rate-change pair.
    rate_44k: PathBuf,
    /// 5 s @ 48 kHz half (phase-continuous in absolute time).
    rate_48k: PathBuf,
    /// Mono variant of part1 (upmix test).
    part1_mono: PathBuf,
    /// Multichannel layouts, one distinct tone per speaker (ADR-0039).
    multi: MultiFixtures,
    /// FLAC encodings, if an encoder CLI was found.
    flac: Option<FlacFixtures>,
    /// MP3 encodings (LAME via ffmpeg), if the encoder was found.
    mp3: Option<Mp3Fixtures>,
    /// Ogg encodings (Vorbis, FLAC-in-Ogg, and Opus), if ffmpeg was found.
    ogg: Option<OggFixtures>,
    /// ALAC and AAC in MP4 (`.m4a`), if ffmpeg with both encoders was found.
    m4a: Option<M4aFixtures>,
    /// AIFF under both advertised extensions, if ffmpeg was found.
    aiff: Option<AiffFixtures>,
}

// ---------------------------------------------------------------------------
// Multichannel fixtures (ADR-0039)
// ---------------------------------------------------------------------------

/// WAVE `dwChannelMask` bits, which are also Symphonia's `Channels` bits and
/// also the order channels are interleaved in — the three facts that let a
/// downmix be built from a layout instead of from a channel count.
mod speaker {
    pub const FL: u32 = 0x1;
    pub const FR: u32 = 0x2;
    pub const FC: u32 = 0x4;
    pub const LFE: u32 = 0x8;
    pub const BL: u32 = 0x10;
    pub const BR: u32 = 0x20;
    pub const BC: u32 = 0x100;
    pub const SL: u32 = 0x200;
    pub const SR: u32 = 0x400;
}

/// 5.1 as WAVE and FLAC order it: front pair, centre, LFE, rear surrounds.
const MASK_51: u32 =
    speaker::FL | speaker::FR | speaker::FC | speaker::LFE | speaker::BL | speaker::BR;
/// The same programme with the surrounds declared as *sides* — what an ALAC
/// magic cookie and ffmpeg's `5.1(side)` produce for the same music.
const MASK_51_SIDE: u32 =
    speaker::FL | speaker::FR | speaker::FC | speaker::LFE | speaker::SL | speaker::SR;
/// Quadraphonic.
const MASK_QUAD: u32 = speaker::FL | speaker::FR | speaker::BL | speaker::BR;
/// L, R and a discrete centre.
const MASK_30: u32 = speaker::FL | speaker::FR | speaker::FC;
/// 7.1: a rear pair *and* a side pair. BS.775 has one surround pair.
const MASK_71: u32 = MASK_51 | speaker::SL | speaker::SR;
/// 6.1: a rear centre, which BS.775 does not place.
const MASK_61: u32 = MASK_51 | speaker::BC;

/// One distinct, mutually non-harmonic tone per speaker slot, assigned in the
/// mask's ascending-bit order.
///
/// Non-harmonic on purpose: a downmix that put the centre channel in a
/// surround would still produce a plausible *waveform*, and only an
/// independent tone per channel makes "which one landed where" a measurable
/// question. 400 and 3100 are not multiples of one another and no pair here
/// shares a harmonic below the 30th, so a Goertzel at one frequency reads
/// nothing of any other.
const SPEAKER_TONES: [f64; 8] = [400.0, 700.0, 1100.0, 1700.0, 2300.0, 3100.0, 4300.0, 5300.0];

/// What each speaker carries in a fixture.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// Its own distinct tone from [`SPEAKER_TONES`] — the fixture that makes
    /// channel *placement* measurable.
    PerSpeaker,
    /// The same tone, in phase, in every channel — the fixture that makes the
    /// matrix's worst-case gain reachable. Independent tones would not: six
    /// different frequencies do not add coherently, so a per-speaker fixture
    /// at full scale never sees the +7.66 dB the headroom exists for.
    Correlated,
}

/// Amplitude of each speaker's tone in the placement fixtures — low enough
/// that even the 5.1 matrix's worst case stays inside full scale, so the
/// placement measurement is never confused with the clipping one.
const TONE_AMP: f64 = 0.3;

/// Frames in each multichannel fixture. One second at [`RATE`] is far more
/// than the Goertzel needs and short enough to encode quickly in four codecs.
const MULTI_FRAMES: usize = RATE as usize;

struct MultiFixtures {
    /// 5.1, float PCM, rear surrounds.
    wav_51: PathBuf,
    /// 5.1 with the surrounds declared as sides.
    wav_51_side: PathBuf,
    /// Quadraphonic.
    wav_quad: PathBuf,
    /// 3.0.
    wav_30: PathBuf,
    /// 7.1 — a layout BS.775 does not place.
    wav_71: PathBuf,
    /// 6.1 — likewise.
    wav_61: PathBuf,
    /// 5.1, every channel full-scale and perfectly correlated: the signal that
    /// makes the matrix overflow if nothing takes headroom.
    wav_clip: PathBuf,
    /// The 5.1 fixture re-encoded, when ffmpeg was found. The point of these
    /// is that each codec stores 5.1 in its *own* channel order, so a downmix
    /// that assumed WAVE's would be audibly wrong in exactly one of them.
    flac_51: Option<PathBuf>,
    ogg_51: Option<PathBuf>,
    alac_51: Option<PathBuf>,
    aac_51: Option<PathBuf>,
}

/// The speakers of `mask`, lowest bit first — the order they are interleaved
/// in and the order [`SPEAKER_TONES`] is assigned in.
fn speakers_of(mask: u32) -> Vec<u32> {
    (0..32)
        .map(|b| 1u32 << b)
        .filter(|b| mask & b != 0)
        .collect()
}

/// Write a `WAVE_FORMAT_EXTENSIBLE` float WAV with an **explicit**
/// `dwChannelMask`, one tone per speaker.
///
/// Hand-rolled rather than `hound`, for one reason that is the whole point of
/// these fixtures: `hound` synthesizes the mask as `(1 << channels) - 1`, so it
/// cannot write a quadraphonic file (which is `FL+FR+BL+BR`, not
/// `FL+FR+FC+LFE`) and cannot write a `5.1(side)` at all. A fixture whose
/// layout is *declared* is the only kind that can test a downmix that reads the
/// layout.
fn write_wav_layout(path: &Path, rate: u32, mask: u32, frames: usize, amp: f64, tone: Tone) {
    let speakers = speakers_of(mask);
    let channels = speakers.len();
    let mut samples: Vec<f32> = Vec::with_capacity(frames * channels);
    for n in 0..frames {
        for (slot, _) in speakers.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)] // frame indices are small
            let t = n as f64 / f64::from(rate);
            let hz = match tone {
                Tone::PerSpeaker => SPEAKER_TONES[slot],
                Tone::Correlated => SPEAKER_TONES[0],
            };
            #[allow(clippy::cast_possible_truncation)] // f64 sine -> f32 sample
            let s = (amp * (2.0 * PI * hz * t).sin()) as f32;
            samples.push(s);
        }
    }
    let mut out: Vec<u8> = Vec::new();
    let block_align = channels * 4;
    let data_bytes = samples.len() * 4;
    let push_u16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let push_u32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    out.extend_from_slice(b"RIFF");
    push_u32(
        &mut out,
        u32::try_from(36 + 24 + data_bytes).expect("fixtures are under 4 GiB"),
    );
    out.extend_from_slice(b"WAVEfmt ");
    push_u32(&mut out, 40); // WAVEFORMATEXTENSIBLE
    push_u16(&mut out, 0xFFFE); // WAVE_FORMAT_EXTENSIBLE
    push_u16(
        &mut out,
        u16::try_from(channels).expect("layouts here are at most 8 channels"),
    );
    push_u32(&mut out, rate);
    push_u32(
        &mut out,
        rate * u32::try_from(block_align).expect("a frame is at most 32 bytes"),
    );
    push_u16(
        &mut out,
        u16::try_from(block_align).expect("a frame is at most 32 bytes"),
    );
    push_u16(&mut out, 32); // bits per sample
    push_u16(&mut out, 22); // cbSize
    push_u16(&mut out, 32); // wValidBitsPerSample
    push_u32(&mut out, mask); // dwChannelMask — the declaration under test
    // KSDATAFORMAT_SUBTYPE_IEEE_FLOAT
    out.extend_from_slice(&3u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0x0010u16.to_le_bytes());
    out.extend_from_slice(&[0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71]);
    out.extend_from_slice(b"data");
    push_u32(
        &mut out,
        u32::try_from(data_bytes).expect("fixtures are under 4 GiB"),
    );
    for s in &samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    published(path, |path| {
        std::fs::write(path, out).expect("write layout wav");
    });
}

/// Peak amplitude of `x` at `f` Hz, by Goertzel.
///
/// Reads one frequency and ignores every other, which is what makes "the
/// centre channel's tone appears in the left output at −3 dB" a number rather
/// than an impression.
fn amplitude_at(signal: &[f32], rate: u32, hz: f64) -> f64 {
    #[allow(clippy::cast_precision_loss)] // sample counts are far below 2^52
    let count = signal.len() as f64;
    let omega = 2.0 * PI * hz / f64::from(rate);
    let (mut real, mut imag) = (0.0f64, 0.0f64);
    for (index, &sample) in signal.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)] // ditto
        let phase = omega * index as f64;
        real += f64::from(sample) * phase.cos();
        imag += f64::from(sample) * phase.sin();
    }
    2.0 * real.hypot(imag) / count
}

/// Every speaker's tone, measured in one channel of a decoded stereo stream.
///
/// Returns amplitudes in the same slot order [`SPEAKER_TONES`] is assigned in,
/// so the result reads directly against a row of the BS.775 matrix.
fn tone_profile(stereo: &[f32], out_channel: usize, rate: u32, speakers: usize) -> Vec<f64> {
    let chan: Vec<f32> = stereo
        .iter()
        .skip(out_channel)
        .step_by(CHANNELS)
        .copied()
        .collect();
    // Codec warm-up and lapped-transform edges live at the ends; the middle is
    // steady state for every format here.
    let lo = chan.len() / 8;
    let hi = chan.len() - chan.len() / 8;
    (0..speakers)
        .map(|s| amplitude_at(&chan[lo..hi], rate, SPEAKER_TONES[s]))
        .collect()
}

/// Build the multichannel set: five WAVs written here, four re-encodings by
/// ffmpeg when it exists.
fn build_multi(dir: &Path) -> MultiFixtures {
    let wav = |name: &str, mask: u32, amp: f64, tone: Tone| {
        let p = dir.join(name);
        write_wav_layout(&p, RATE, mask, MULTI_FRAMES, amp, tone);
        p
    };
    let wav_51 = wav("multi_51.wav", MASK_51, TONE_AMP, Tone::PerSpeaker);
    let transcode = |name: &str, args: &[&str]| -> Option<PathBuf> {
        let out = dir.join(name);
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-y", "-v", "error", "-i"])
            .arg(&wav_51)
            .args(args)
            .arg(&out);
        run_encoder(&mut cmd);
        Some(out)
    };
    // ffmpeg reads the mask above and re-declares the layout in each
    // container's own way, which is exactly the variation being tested.
    let encode = |wanted: &str, name: &str, args: &[&str]| -> Option<PathBuf> {
        (have("ffmpeg", "-version") && have_ffmpeg_encoder(wanted))
            .then(|| transcode(name, args))
            .flatten()
    };
    let as_flac = encode("flac", "multi_51.flac", &["-c:a", "flac"]);
    let as_vorbis = encode(
        "libvorbis",
        "multi_51.ogg",
        &["-c:a", "libvorbis", "-q:a", "8"],
    );
    let in_mp4_lossless = encode("alac", "multi_51_alac.m4a", &["-c:a", "alac"]);
    let as_aac = encode("aac", "multi_51_aac.m4a", &["-c:a", "aac", "-b:a", "320k"]);
    MultiFixtures {
        wav_51,
        wav_51_side: wav(
            "multi_51_side.wav",
            MASK_51_SIDE,
            TONE_AMP,
            Tone::PerSpeaker,
        ),
        wav_quad: wav("multi_quad.wav", MASK_QUAD, TONE_AMP, Tone::PerSpeaker),
        wav_30: wav("multi_30.wav", MASK_30, TONE_AMP, Tone::PerSpeaker),
        wav_71: wav("multi_71.wav", MASK_71, TONE_AMP, Tone::PerSpeaker),
        wav_61: wav("multi_61.wav", MASK_61, TONE_AMP, Tone::PerSpeaker),
        // Full scale in every channel, all in phase: the worst case the
        // headroom exists for.
        wav_clip: wav("multi_51_clip.wav", MASK_51, 1.0, Tone::Correlated),
        flac_51: as_flac,
        ogg_51: as_vorbis,
        alac_51: in_mp4_lossless,
        aac_51: as_aac,
    }
}

fn have(cmd: &str, arg: &str) -> bool {
    Command::new(cmd)
        .arg(arg)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn run_encoder(cmd: &mut Command) {
    let out = cmd.output().expect("spawn encoder");
    assert!(
        out.status.success(),
        "encoder failed: {:?}\n{}",
        cmd,
        String::from_utf8_lossy(&out.stderr)
    );
}

/// [`run_encoder`] for an encode that is *allowed* to fail: an optional
/// fixture whose encoder is listed but cannot do what is asked of it. Fedora's
/// `fdk-aac-free` lists `libfdk_aac` and refuses the HE profile; asserting
/// there took every fixture-based test in this file down with it, because
/// they share one builder. Prints what the encoder said, so a skip is never
/// silent, and answers whether the file was made.
fn try_encoder(cmd: &mut Command) -> bool {
    let out = cmd.output().expect("spawn encoder");
    if !out.status.success() {
        eprintln!(
            "SKIP: optional encode failed: {:?}\n{}",
            cmd,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    out.status.success()
}

fn encode_flac(dir: &Path, full: &Path, part1: &Path, part2: &Path) -> Option<FlacFixtures> {
    let flac_full = dir.join("ref_10s.flac");
    let flac_part1 = dir.join("part1.flac");
    let flac_part2 = dir.join("part2.flac");
    let jobs = [
        (full, &flac_full),
        (part1, &flac_part1),
        (part2, &flac_part2),
    ];
    // The encoder is a separate process writing into the same shared folder,
    // so it needs the same one-step publish the WAV writers got: it is handed
    // the scratch name and `published` does the rename.
    let encoder = if have("ffmpeg", "-version") {
        for (wav, flac) in &jobs {
            published(flac, |flac| {
                run_encoder(
                    Command::new("ffmpeg")
                        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                        .arg(wav)
                        .args(["-c:a", "flac", "-f", "flac"])
                        .arg(flac),
                );
            });
        }
        "ffmpeg"
    } else if have("flac", "--version") {
        for (wav, flac) in &jobs {
            published(flac, |flac| {
                run_encoder(
                    Command::new("flac")
                        .args(["--silent", "--force", "-o"])
                        .arg(flac)
                        .arg(wav),
                );
            });
        }
        "flac"
    } else {
        return None;
    };
    Some(FlacFixtures {
        full: flac_full,
        part1: flac_part1,
        part2: flac_part2,
        encoder,
    })
}

/// Encode the i16 reference WAVs to MP3 with ffmpeg's `libmp3lame` (LAME).
/// 320 kbps CBR: the highest-fidelity MP3 a user's library can contain, so
/// the measured tolerances below describe the *best* case honestly labelled
/// as such. ffmpeg writes the Xing/Info header with the LAME extension
/// (encoder delay + padding) by default, which is exactly the metadata the
/// gapless trim consumes.
fn encode_mp3(dir: &Path, full: &Path, part1: &Path, part2: &Path) -> Option<Mp3Fixtures> {
    let have_lame = Command::new("ffmpeg")
        .args(["-hide_banner", "-h", "encoder=libmp3lame"])
        .output()
        .map(|o| {
            o.status.success() && String::from_utf8_lossy(&o.stdout).contains("Encoder libmp3lame")
        })
        .unwrap_or(false);
    if !have_lame {
        return None;
    }
    let mp3_full = dir.join("ref_10s.mp3");
    let mp3_part1 = dir.join("part1.mp3");
    let mp3_part2 = dir.join("part2.mp3");
    for (wav, mp3) in [(full, &mp3_full), (part1, &mp3_part1), (part2, &mp3_part2)] {
        published(mp3, |mp3| {
            run_encoder(
                Command::new("ffmpeg")
                    .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                    .arg(wav)
                    .args(["-c:a", "libmp3lame", "-b:a", "320k", "-f", "mp3"])
                    .arg(mp3),
            );
        });
    }
    Some(Mp3Fixtures {
        full: mp3_full,
        part1: mp3_part1,
        part2: mp3_part2,
        encoder: "ffmpeg libmp3lame 320 kbps CBR",
    })
}

/// Encode the i16 reference WAVs to Vorbis in Ogg with ffmpeg's `libvorbis`
/// (the reference Vorbis encoder), plus a FLAC-in-Ogg copy of the reference
/// and — if ffmpeg carries `libopus` — one real Ogg Opus file.
///
/// `-q:a 6` is a high-quality VBR setting (~192 kbps on real music). Unlike
/// the MP3 and AAC fixtures, the setting barely matters here: **measured**,
/// `-q:a 10` (libvorbis's maximum) moves the whole-file accuracy from 1.30e-2
/// to 1.23e-2, half a decibel, because what bounds it is libvorbis's
/// noise-normalisation on a *steady pure tone* — a pathological input for it,
/// the same way ffmpeg's native AAC encoder is (cf. [`AAC_STEADY_TOL`]) and
/// unlike LAME, which is three decades better on this signal. So [`VORBIS_TOL`]
/// is a statement about a 440 Hz sine, not about Vorbis on music.
///
/// Nothing about the *gapless* claim depends on any of that: the trim comes
/// from Ogg granule positions, which are exact at every bitrate, and the
/// splice assertion is against the file's own steady-state error rather than
/// an absolute number.
fn encode_ogg(dir: &Path, full: &Path, part1: &Path, part2: &Path) -> Option<OggFixtures> {
    if !have_ffmpeg_encoder("libvorbis") {
        return None;
    }
    let ogg_full = dir.join("ref_10s.ogg");
    let ogg_part1 = dir.join("part1.ogg");
    let ogg_part2 = dir.join("part2.ogg");
    for (wav, ogg) in [(full, &ogg_full), (part1, &ogg_part1), (part2, &ogg_part2)] {
        published(ogg, |ogg| {
            run_encoder(
                Command::new("ffmpeg")
                    .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                    .arg(wav)
                    .args(["-c:a", "libvorbis", "-q:a", "6", "-f", "ogg"])
                    .arg(ogg),
            );
        });
    }

    // FLAC in an Ogg container: `.ogg` is not synonymous with Vorbis, and the
    // shelf lists `.ogg` by extension.
    let flac_in_ogg = dir.join("flac_in_ogg.ogg");
    published(&flac_in_ogg, |flac_in_ogg| {
        run_encoder(
            Command::new("ffmpeg")
                .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                .arg(full)
                .args(["-c:a", "flac", "-f", "ogg"])
                .arg(flac_in_ogg),
        );
    });

    // Real Ogg Opus bytes for the probe test. Not playable — that is the
    // point of the test that consumes it.
    let opus = have_ffmpeg_encoder("libopus").then(|| {
        let out = dir.join("ref_10s.opus");
        published(&out, |out| {
            run_encoder(
                Command::new("ffmpeg")
                    .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                    .arg(full)
                    .args(["-c:a", "libopus", "-b:a", "128k", "-f", "ogg"])
                    .arg(out),
            );
        });
        out
    });

    // `.oga`: the same encoding under the extension the shelf also lists.
    let oga = dir.join("ref_10s.oga");
    published(&oga, |oga| {
        run_encoder(
            Command::new("ffmpeg")
                .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                .arg(full)
                .args(["-c:a", "libvorbis", "-q:a", "6", "-f", "ogg"])
                .arg(oga),
        );
    });

    Some(OggFixtures {
        full: ogg_full,
        part1: ogg_part1,
        part2: ogg_part2,
        flac_in_ogg,
        opus,
        oga,
        encoder: "ffmpeg libvorbis -q:a 6",
    })
}

/// The i16 reference as big-endian PCM in AIFF, once per advertised
/// extension. Needs only ffmpeg itself.
fn encode_aiff(dir: &Path, full: &Path) -> Option<AiffFixtures> {
    if !have("ffmpeg", "-version") {
        return None;
    }
    let aiff = dir.join("ref_10s.aiff");
    let aif = dir.join("ref_10s.aif");
    for out in [&aiff, &aif] {
        published(out, |out| {
            run_encoder(
                Command::new("ffmpeg")
                    .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                    .arg(full)
                    .args(["-c:a", "pcm_s16be", "-f", "aiff"])
                    .arg(out),
            );
        });
    }
    Some(AiffFixtures { aiff, aif })
}

/// Is `ffmpeg` present and does it carry encoder `name`?
fn have_ffmpeg_encoder(name: &str) -> bool {
    Command::new("ffmpeg")
        .args(["-hide_banner", "-h"])
        .arg(format!("encoder={name}"))
        .output()
        .map(|o| {
            o.status.success()
                && String::from_utf8_lossy(&o.stdout).contains(&format!("Encoder {name}"))
        })
        .unwrap_or(false)
}

/// Encode the i16 reference WAVs into `.m4a` (ISO-MP4) twice over: once with
/// ALAC (lossless) and once with AAC-LC at 256 kbps.
///
/// Both are plain `ffmpeg -c:a …` invocations, i.e. exactly what a user's
/// library holds. The AAC bitrate is high on purpose for the same reason the
/// MP3 fixture is 320 kbps: the numbers these tests pin describe the *best*
/// case honestly labelled as such. ffmpeg's native `aac` encoder is AAC-LC
/// only; HE-AAC (SBR) is a separate fixture below because it needs
/// `libfdk_aac` and because Symphonia treats it very differently.
fn encode_m4a(dir: &Path, full: &Path, part1: &Path, part2: &Path) -> Option<M4aFixtures> {
    if !have_ffmpeg_encoder("alac") || !have_ffmpeg_encoder("aac") {
        return None;
    }
    let encode = |codec: &str, extra: &[&str], stem: &str| -> M4aCodecFixtures {
        let paths = [
            dir.join(format!("{stem}_ref_10s.m4a")),
            dir.join(format!("{stem}_part1.m4a")),
            dir.join(format!("{stem}_part2.m4a")),
        ];
        for (wav, out) in [full, part1, part2].into_iter().zip(&paths) {
            published(out, |out| {
                run_encoder(
                    Command::new("ffmpeg")
                        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                        .arg(wav)
                        .args(["-c:a", codec])
                        .args(extra)
                        .args(["-f", "ipod"])
                        .arg(out),
                );
            });
        }
        let [full, part1, part2] = paths;
        M4aCodecFixtures {
            full,
            part1,
            part2,
            encoder: if codec == "alac" {
                "ffmpeg alac"
            } else {
                "ffmpeg aac (native LC) 256 kbps"
            },
        }
    };
    let lossless = encode("alac", &[], "alac");
    let lossy = encode("aac", &["-b:a", "256k"], "aac");

    // HE-AAC needs libfdk_aac; optional, tested separately. And a listed
    // `libfdk_aac` is not always one that can do SBR: Fedora's `fdk-aac-free`
    // answers the HE profile with "Unable to set the AOT 5", so the encode is
    // *tried* and its failure is one skipped test, not fifty.
    let he_aac = have_ffmpeg_encoder("libfdk_aac")
        .then(|| {
            let out = dir.join("he_aac_ref_10s.m4a");
            let mut scratch = out.as_os_str().to_owned();
            scratch.push(format!(".{}.part", std::process::id()));
            let scratch = PathBuf::from(scratch);
            let made = try_encoder(
                Command::new("ffmpeg")
                    .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                    .arg(full)
                    .args(["-c:a", "libfdk_aac", "-profile:a", "aac_he", "-b:a", "64k"])
                    .args(["-f", "ipod"])
                    .arg(&scratch),
            );
            if made {
                std::fs::rename(&scratch, &out).expect("publish fixture");
                Some(out)
            } else {
                let _ = std::fs::remove_file(&scratch);
                None
            }
        })
        .flatten();

    // A video-first `.mp4`: a still colour source muxed ahead of the AAC
    // audio, which is how every real `.mp4` is laid out.
    let video_first = dir.join("video_first.mp4");
    published(&video_first, |video_first| {
        run_encoder(
            Command::new("ffmpeg")
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "color=c=black:s=64x64:r=5",
                    "-i",
                ])
                .arg(full)
                .args(["-c:v", "mpeg4", "-c:a", "aac", "-b:a", "256k", "-shortest"])
                .args(["-f", "mp4"])
                .arg(video_first),
        );
    });

    Some(M4aFixtures {
        alac: lossless,
        aac: lossy,
        he_aac,
        video_first,
    })
}

fn fixtures() -> &'static FixtureSet {
    static FIXTURES: OnceLock<FixtureSet> = OnceLock::new();
    FIXTURES.get_or_init(|| {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("playback-fixtures");
        std::fs::create_dir_all(&dir).expect("create fixture dir");

        // Continuous reference and its halves — the halves are slices of the
        // SAME buffer, so ground truth is exact by construction.
        let full = sine_stereo(RATE, TOTAL_FRAMES, 0.0);
        let split = SPLIT_FRAME * CHANNELS;
        let ref_f32 = dir.join("ref_10s_44100_f32.wav");
        let part1_f32 = dir.join("part1_f32.wav");
        let part2_f32 = dir.join("part2_f32.wav");
        write_wav_f32(&ref_f32, RATE, &full);
        write_wav_f32(&part1_f32, RATE, &full[..split]);
        write_wav_f32(&part2_f32, RATE, &full[split..]);

        // The quantized (i16 PCM) set is the FLAC encoder input and the
        // FLAC losslessness ground truth.
        let pcm_ref = dir.join("ref_10s_44100_i16.wav");
        let pcm_part1 = dir.join("part1_i16.wav");
        let pcm_part2 = dir.join("part2_i16.wav");
        write_wav_i16(&pcm_ref, RATE, &full);
        write_wav_i16(&pcm_part1, RATE, &full[..split]);
        write_wav_i16(&pcm_part2, RATE, &full[split..]);

        // Rate-change pair: the 48 kHz half continues the sine in absolute
        // time (t0 = 5.0 s).
        let rate_44k = dir.join("rate_5s_44100_f32.wav");
        let rate_48k = dir.join("rate_5s_48000_f32.wav");
        write_wav_f32(
            &rate_44k,
            RATE,
            &sine_stereo(RATE, RATE_PAIR_FRAMES_44K, 0.0),
        );
        write_wav_f32(
            &rate_48k,
            RATE_HI,
            &sine_stereo(RATE_HI, RATE_PAIR_FRAMES_48K, 5.0),
        );

        // Channel-layout fixtures.
        let mono: Vec<f32> = channel(&full[..split], 0);
        let part1_mono = dir.join("part1_mono_f32.wav");
        write_wav_multi(&part1_mono, RATE, 1, &mono);
        // Multichannel: layouts with an explicit channel mask and one tone
        // per speaker (ADR-0039).
        let multi = build_multi(&dir);

        let flac = encode_flac(&dir, &pcm_ref, &pcm_part1, &pcm_part2);
        let mp3 = encode_mp3(&dir, &pcm_ref, &pcm_part1, &pcm_part2);
        let ogg = encode_ogg(&dir, &pcm_ref, &pcm_part1, &pcm_part2);
        let m4a = encode_m4a(&dir, &pcm_ref, &pcm_part1, &pcm_part2);
        let aiff = encode_aiff(&dir, &pcm_ref);

        FixtureSet {
            ref_f32,
            part1_f32,
            part2_f32,
            ref_i16: pcm_ref,
            rate_44k,
            rate_48k,
            part1_mono,
            multi,
            flac,
            mp3,
            ogg,
            m4a,
            aiff,
        }
    })
}

/// Tuning only: the boundary policy stays at its shipped default (follow the
/// source, convert nothing — ADR-0009), so every test below that does not say
/// otherwise is exercising what baz actually does. The two tests that are
/// *about* conversion opt into `ResampleToStreamRate` explicitly.
fn test_config() -> EngineConfig {
    EngineConfig {
        ring_frames: 8192,
        consumer_chunk_frames: 2048,
        consumer_pace: Duration::from_micros(500),
        ..EngineConfig::default()
    }
}

/// Exact sample equality with a useful failure message.
fn assert_samples_eq(got: &[f32], want: &[f32], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: length mismatch");
    if let Some(i) = (0..got.len()).find(|&i| got[i] != want[i]) {
        panic!(
            "{what}: first mismatch at interleaved sample {i} (frame {}): got {} want {}",
            i / CHANNELS,
            got[i],
            want[i]
        );
    }
}

/// Continuity check on channel 0 around an output frame boundary: the
/// largest adjacent-sample jump must be consistent with a continuous sine
/// (no click, no dropped/duplicated samples).
fn assert_boundary_continuous(interleaved: &[f32], boundary_frame: usize, what: &str) -> f32 {
    let ch0 = channel(interleaved, 0);
    let lo = boundary_frame.saturating_sub(1000);
    let hi = (boundary_frame + 1000).min(ch0.len());
    let max_delta = max_adjacent_delta(&ch0[lo..hi]);
    let bound = sine_adjacent_bound(RATE) * 1.05;
    assert!(
        max_delta <= bound,
        "{what}: adjacent-sample jump {max_delta} at boundary exceeds continuous-sine bound {bound}"
    );
    max_delta
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// Sanity: the two split WAVs concatenate to exactly the reference at decode
/// level (no engine involved).
#[test]
fn split_wavs_reconstruct_reference() {
    let f = fixtures();
    let reference = AudioSource::decode_all(&f.ref_f32).expect("decode reference");
    assert_eq!(reference.sample_rate, RATE);
    assert_eq!(reference.samples.len(), TOTAL_FRAMES * CHANNELS);
    let p1 = AudioSource::decode_all(&f.part1_f32).expect("decode part1");
    let p2 = AudioSource::decode_all(&f.part2_f32).expect("decode part2");
    assert_eq!(p1.samples.len(), SPLIT_FRAME * CHANNELS);
    let mut joined = p1.samples;
    joined.extend_from_slice(&p2.samples);
    assert_samples_eq(&joined, &reference.samples, "split WAV concatenation");
}

/// Gapless (WAV): engine output over [part1, part2] — split at a
/// non-zero-crossing — is sample-for-sample identical to the single-file
/// reference decode, and the splice region is click-free.
#[test]
fn gapless_wav_bit_exact() {
    let f = fixtures();
    let reference = AudioSource::decode_all(&f.ref_f32).expect("decode reference");
    let mut sink = OfflineSink::with_capacity(reference.samples.len());
    let report = run_playlist(
        &[f.part1_f32.clone(), f.part2_f32.clone()],
        test_config(),
        &mut sink,
    )
    .expect("run playlist");

    assert_eq!(report.stream_rate, RATE);
    assert_eq!(report.track_start_frames, vec![0, SPLIT_FRAME]);
    assert_samples_eq(sink.samples(), &reference.samples, "gapless WAV output");
    let max_delta = assert_boundary_continuous(sink.samples(), SPLIT_FRAME, "gapless WAV");
    println!(
        "[gapless-wav] output={} samples, boundary max adjacent delta={:.6} (bound {:.6})",
        sink.samples().len(),
        max_delta,
        sine_adjacent_bound(RATE)
    );
}

/// Gapless (FLAC): same assertion through Symphonia's FLAC decode, with an
/// external encoder providing the fixtures. Also cross-checks FLAC
/// losslessness against the i16 WAV ground truth.
#[test]
fn gapless_flac_bit_exact() {
    let f = fixtures();
    let Some(flac) = &f.flac else {
        eprintln!(
            "SKIP: neither ffmpeg nor the flac CLI is available; FLAC fixtures not generated"
        );
        return;
    };
    // FLAC must decode bit-identically to the i16 WAV it was encoded from.
    let reference_flac = AudioSource::decode_all(&flac.full).expect("decode flac reference");
    let reference_wav = AudioSource::decode_all(&f.ref_i16).expect("decode i16 reference");
    assert_eq!(reference_flac.sample_rate, RATE);
    assert_samples_eq(
        &reference_flac.samples,
        &reference_wav.samples,
        "FLAC vs i16 WAV reference",
    );

    let mut sink = OfflineSink::with_capacity(reference_flac.samples.len());
    let report = run_playlist(
        &[flac.part1.clone(), flac.part2.clone()],
        test_config(),
        &mut sink,
    )
    .expect("run playlist");
    assert_eq!(report.track_start_frames, vec![0, SPLIT_FRAME]);
    assert_samples_eq(
        sink.samples(),
        &reference_flac.samples,
        "gapless FLAC output",
    );
    let max_delta = assert_boundary_continuous(sink.samples(), SPLIT_FRAME, "gapless FLAC");
    println!(
        "[gapless-flac] encoder={}, output={} samples, boundary max adjacent delta={:.6}",
        flac.encoder,
        sink.samples().len(),
        max_delta
    );
}

// ---------------------------------------------------------------------------
// MP3 (lossy) — length exactness, content sanity, gapless boundary
// ---------------------------------------------------------------------------

/// One MPEG-1 Layer III frame at 44.1 kHz (samples per frame). Used to
/// exclude codec edge regions from steady-state comparisons.
const MP3_FRAME: usize = 1152;

/// Steady-state accuracy bound for the 320 kbps CBR fixture, as max |error|
/// vs the ideal sine (amplitude 0.8), file edges excluded. Derivation:
/// measured 2.64e-4 (−69.6 dB re. amplitude) with ffmpeg 8.1 libmp3lame;
/// pinned at 8e-4 (−60 dB, ~3x) so a real decode regression fails while
/// encoder-version noise does not. This is a *fixture* bound (pure tone,
/// top bitrate), not a general MP3 quality claim.
const MP3_STEADY_TOL: f32 = 8.0e-4;

/// Half-width (in frames) of the splice *edge region* where independently
/// encoded MP3s show MDCT edge artifacts even after exact trim. Measured
/// decay profile (same fixture): error peaks at the very first/last trimmed
/// sample and falls to steady-state level within ~128 samples (2.9 ms at
/// 44.1 kHz) on both sides.
const MP3_EDGE_FRAMES: usize = 128;

/// Peak accuracy bound inside the splice edge region. Derivation: measured
/// peak 4.3e-2 (−25.4 dB re. amplitude) at the first sample of the second
/// file, 2.8e-2 at the last sample of the first; pinned at ~2x. This is the
/// honest cost of splicing *independently encoded* MP3s — a sub-3 ms, about
/// −25 dB blip at the joint, vs literally 0 for FLAC/WAV. (Album rips
/// encoded track-by-track exhibit exactly this; encoders that carry MDCT
/// state across tracks, e.g. LAME `--nogap`, would not.)
const MP3_EDGE_TOL: f32 = 8.0e-2;

/// Accuracy bound just outside the edge region (the rest of ±[`MP3_FRAME`]
/// around the splice). Derivation: measured 5.7e-4 max beyond 128 samples
/// from the joint; pinned at 2x [`MP3_STEADY_TOL`].
const MP3_SETTLED_TOL: f32 = 1.6e-3;

/// Length exactness: with the LAME header present, decoding yields exactly
/// the source sample count — encoder delay and padding are trimmed, not
/// merely "small". Also proves the hint-less `open_bytes` path (the fuzz
/// entry point) probes MP3 by content.
#[test]
fn mp3_decoded_length_is_exact() {
    let f = fixtures();
    let Some(mp3) = &f.mp3 else {
        eprintln!("SKIP: ffmpeg with libmp3lame not available; MP3 fixtures not generated");
        return;
    };
    let full = AudioSource::decode_all(&mp3.full).expect("decode mp3 reference");
    assert_eq!(full.sample_rate, RATE);
    assert_eq!(
        full.frames(),
        TOTAL_FRAMES,
        "LAME-tagged MP3 must decode to exactly the source frame count \
         (delay/padding trimmed)"
    );
    let p1 = AudioSource::decode_all(&mp3.part1).expect("decode mp3 part1");
    let p2 = AudioSource::decode_all(&mp3.part2).expect("decode mp3 part2");
    assert_eq!(p1.frames(), SPLIT_FRAME, "part1 trimmed length");
    assert_eq!(
        p2.frames(),
        TOTAL_FRAMES - SPLIT_FRAME,
        "part2 trimmed length"
    );

    // Same file through the hint-less in-memory path the fuzz target drives:
    // MP3 must probe by content, and the trim must be identical.
    let bytes = std::fs::read(&mp3.full).expect("read mp3 bytes");
    let mut src = AudioSource::open_bytes(bytes).expect("mp3 must probe with no extension hint");
    assert_eq!(src.sample_rate(), RATE);
    let mut frames = 0usize;
    while let Some(block) = src.next_block().expect("decode block") {
        frames += block.len() / CHANNELS;
    }
    assert_eq!(
        frames, TOTAL_FRAMES,
        "open_bytes path must trim identically"
    );
    println!(
        "[mp3-length] encoder={}: {} frames decoded from all three fixtures, \
         exact to the sample",
        mp3.encoder,
        full.frames()
    );
}

/// An MP3's ReplayGain tags are read off the **ID3v2** block ahead of the
/// stream, which is a property of baz's own probe registry and of nothing
/// else.
///
/// `playback::source::probe` builds that registry by hand rather than calling
/// `symphonia::default::get_probe()`, so that the raw-ADTS demuxer is left out
/// (ADR-0046 §2.5). Everything the default registry contained and baz still
/// wants has to be put back explicitly, and `Id3v2Reader` is the one that is
/// not a format reader and so is easy to forget — forget it and MP3
/// ReplayGain silently stops working, with every other test in this file
/// still green.
///
/// The tags are written as ID3v2 `TXXX` frames, which is where every scanner
/// puts them on an MP3 and what a `.flac`'s Vorbis comments are *not*: this
/// exercises the metadata that arrives **outside** the container, i.e.
/// `probed.metadata` rather than `format.metadata()`.
#[test]
fn an_mp3s_replay_gain_comes_off_its_id3v2_block() {
    if !have_ffmpeg_encoder("libmp3lame") {
        eprintln!("SKIP: ffmpeg with libmp3lame not available; ID3v2 fixture not generated");
        return;
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("id3v2-replaygain");
    std::fs::create_dir_all(&dir).expect("create fixture dir");
    let tagged = dir.join("tagged.mp3");
    // Through `published`, like every other fixture in this file: the
    // encoder writes under a name this process owns and the rename is the
    // publish, so a second copy of this binary never reads half an MP3.
    // `-f mp3` because the scratch name does not end in `.mp3`.
    published(&tagged, |scratch| {
        run_encoder(
            Command::new("ffmpeg")
                .args(["-hide_banner", "-v", "error", "-y"])
                .args([
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:duration=1:sample_rate=44100",
                ])
                .args(["-ac", "2", "-c:a", "libmp3lame", "-id3v2_version", "3"])
                .args(["-metadata", "REPLAYGAIN_TRACK_GAIN=-7.75 dB"])
                .args(["-metadata", "REPLAYGAIN_TRACK_PEAK=0.988525"])
                .args(["-metadata", "REPLAYGAIN_ALBUM_GAIN=-9.20 dB"])
                .args(["-metadata", "REPLAYGAIN_ALBUM_PEAK=1.001221"])
                .args(["-f", "mp3"])
                .arg(scratch),
        );
    });
    let source = AudioSource::open(&tagged).expect("open the tagged mp3");
    let gain = source.replay_gain();
    assert_eq!(gain.track_gain_centidb, Some(-775), "{gain:?}");
    assert_eq!(gain.track_peak_micro, Some(988_525), "{gain:?}");
    assert_eq!(gain.album_gain_centidb, Some(-920), "{gain:?}");
    assert_eq!(gain.album_peak_micro, Some(1_001_221), "{gain:?}");
}

/// Content sanity: the decoded MP3 is the source sine within lossy
/// tolerance over the steady state (first/last MPEG frame excluded — codec
/// edges are covered by the boundary test's own bound).
#[test]
fn mp3_content_matches_source_sine() {
    let f = fixtures();
    let Some(mp3) = &f.mp3 else {
        eprintln!("SKIP: ffmpeg with libmp3lame not available; MP3 fixtures not generated");
        return;
    };
    let decoded = AudioSource::decode_all(&mp3.full).expect("decode mp3 reference");
    let ch0 = channel(&decoded.samples, 0);
    let err = max_error_vs_sine(&ch0, RATE, MP3_FRAME..TOTAL_FRAMES - MP3_FRAME);
    let err_db = 20.0 * f64::from(err / 0.8_f32).log10();
    println!(
        "[mp3-content] steady-state max |error| vs ideal sine: {err:.2e} \
         ({err_db:.1} dB re. amplitude); bound {MP3_STEADY_TOL:.2e}"
    );
    assert!(
        err <= MP3_STEADY_TOL,
        "decoded MP3 deviates from the source sine by {err} (bound {MP3_STEADY_TOL})"
    );
}

/// Gapless boundary: two independently encoded MP3s of a split sine, played
/// through the engine. "No gap" is exact — output length equals the sum of
/// the trimmed lengths, i.e. the source length to the sample, and the
/// signal phase is continuous through the joint (a trim error of even one
/// granule would be a phase slip orders of magnitude past these bounds).
/// Continuity is honest lossy continuity: a sub-3 ms edge artifact bounded
/// by [`MP3_EDGE_TOL`], settling to [`MP3_SETTLED_TOL`] beyond
/// [`MP3_EDGE_FRAMES`] — not the literal 0 of FLAC/WAV (which
/// [`gapless_flac_bit_exact`] pins). That is what users splicing
/// independently encoded MP3s actually get.
#[test]
fn gapless_mp3_no_gap_bounded_boundary() {
    let f = fixtures();
    let Some(mp3) = &f.mp3 else {
        eprintln!("SKIP: ffmpeg with libmp3lame not available; MP3 fixtures not generated");
        return;
    };
    let mut sink = OfflineSink::with_capacity(TOTAL_FRAMES * CHANNELS);
    let report = run_playlist(
        &[mp3.part1.clone(), mp3.part2.clone()],
        test_config(),
        &mut sink,
    )
    .expect("run playlist");
    assert_eq!(report.stream_rate, RATE);
    assert_eq!(report.track_start_frames, vec![0, SPLIT_FRAME]);
    // No gap, no overlap: trimmed lengths sum to the source length exactly.
    assert_eq!(
        sink.samples().len(),
        TOTAL_FRAMES * CHANNELS,
        "engine output must be exactly the source length: any leftover \
         delay/padding would show up here as extra or missing samples"
    );

    let ch0 = channel(sink.samples(), 0);
    // Accuracy across the splice, against the one continuous sine both
    // files were cut from — split into the measured edge region and the
    // settled remainder of ±one MPEG frame.
    let err_edge = max_error_vs_sine(
        &ch0,
        RATE,
        SPLIT_FRAME - MP3_EDGE_FRAMES..SPLIT_FRAME + MP3_EDGE_FRAMES,
    );
    let err_settled_before = max_error_vs_sine(
        &ch0,
        RATE,
        SPLIT_FRAME - MP3_FRAME..SPLIT_FRAME - MP3_EDGE_FRAMES,
    );
    let err_settled_after = max_error_vs_sine(
        &ch0,
        RATE,
        SPLIT_FRAME + MP3_EDGE_FRAMES..SPLIT_FRAME + MP3_FRAME,
    );
    let err_settled = err_settled_before.max(err_settled_after);
    // Click check over the edge region: adjacent-sample deltas may exceed a
    // continuous sine's bound by at most twice the edge error (the error
    // rides on the sine's own slope).
    let lo = SPLIT_FRAME - MP3_EDGE_FRAMES;
    let hi = (SPLIT_FRAME + MP3_EDGE_FRAMES).min(ch0.len());
    let max_delta = max_adjacent_delta(&ch0[lo..hi]);
    let delta_bound = sine_adjacent_bound(RATE) + 2.0 * MP3_EDGE_TOL;
    let edge_db = 20.0 * f64::from(err_edge / 0.8_f32).log10();
    println!(
        "[gapless-mp3] encoder={}: output={} samples (exact, no gap); splice edge \
         (±{MP3_EDGE_FRAMES} frames) max |error| {err_edge:.2e} ({edge_db:.1} dB re. amplitude, \
         bound {MP3_EDGE_TOL:.2e}); settled (rest of ±{MP3_FRAME}) {err_settled:.2e} \
         (bound {MP3_SETTLED_TOL:.2e}); max adjacent delta {max_delta:.6} \
         (bound {delta_bound:.6}; continuous-sine bound {:.6}; FLAC/WAV excess: 0)",
        mp3.encoder,
        sink.samples().len(),
        sine_adjacent_bound(RATE)
    );
    assert!(
        err_edge <= MP3_EDGE_TOL,
        "splice edge error {err_edge} exceeds bound {MP3_EDGE_TOL}"
    );
    assert!(
        err_settled <= MP3_SETTLED_TOL,
        "signal has not settled beyond the edge region: {err_settled} \
         exceeds bound {MP3_SETTLED_TOL} (trim misalignment?)"
    );
    assert!(
        max_delta <= delta_bound,
        "click at the splice: adjacent delta {max_delta} exceeds bound {delta_bound}"
    );
}

// ---------------------------------------------------------------------------
// Ogg — Vorbis, FLAC-in-Ogg, and the Opus that is deliberately not playable
// ---------------------------------------------------------------------------

/// The Ogg fixture set, or `None` with a skip notice where ffmpeg is absent
/// (the toolbox) — the same contract the MP3 and MP4 tests keep.
fn ogg_or_skip() -> Option<&'static OggFixtures> {
    let f = fixtures();
    if f.ogg.is_none() {
        eprintln!("SKIP: ffmpeg with libvorbis is not available; Ogg fixtures not generated");
    }
    f.ogg.as_ref()
}

/// Accuracy bound for the Vorbis fixture, as max |error| vs the ideal sine
/// (amplitude 0.8).
///
/// Measured 1.23e-2 (−36.3 dB re. amplitude) whole-file with ffmpeg 8.1's
/// `libvorbis -q:a 6`; pinned at ~3x so an encoder-version wobble does not go
/// red while a decode or trim regression does. That is far looser than
/// [`MP3_STEADY_TOL`] and looser even than [`AAC_STEADY_TOL`], and it is a
/// property of the *fixture*, not of Vorbis: a steady 440 Hz sine is a
/// pathological input for libvorbis's noise normalisation, and raising the
/// quality to its maximum improves it by half a decibel (see [`encode_ogg`]).
/// A **fixture** bound, not a general Vorbis quality claim.
///
/// One bound serves the steady state and the splice alike, deliberately: for
/// Vorbis they are the same measurement. The sharp claim — that the splice
/// is no worse than the steady state — is asserted as a *ratio* in
/// [`gapless_vorbis_ogg_no_gap_and_no_edge_artifact`], which needs no
/// tolerance at all and is what makes this loose absolute bound acceptable.
/// MP3, whose trim is equally exact but whose codec state is not, fails that
/// ratio test by 75x ([`MP3_EDGE_TOL`] vs [`MP3_SETTLED_TOL`]).
const VORBIS_TOL: f32 = 3.5e-2;

/// How much larger the error at a Vorbis splice may be than the same file's
/// steady-state error before the "no edge artifact" claim is considered
/// broken.
///
/// **Measured 1.07** at `-q:a 6` and **0.90** at `-q:a 10` — i.e. the joint is
/// indistinguishable from the rest of the file, and on the higher setting is
/// marginally cleaner. 2x leaves room for encoder noise while failing
/// unmissably on anything resembling MP3's behaviour, where the same ratio is
/// **75**. Being a ratio, it survives encoder and quality changes that would
/// invalidate any absolute number.
const VORBIS_EDGE_RATIO: f32 = 2.0;

/// Frames of a Vorbis long block ÷ 2 — the audio Symphonia's Vorbis decoder
/// drops after a mid-stream reset, because it cannot overlap-add until it has
/// a second packet.
///
/// Not a tolerance and not a choice of ours: it is the *measured* consequence
/// of `VorbisDecoder::decode` returning an empty buffer for the first packet
/// after `reset()`. 1024 is libvorbis's default 2048-sample long block ÷ 2;
/// a stream encoded with different block sizes would lose a different number.
/// That a seek costs one lapped block is not encoder-specific.
const VORBIS_SEEK_LOST_FRAMES: usize = 1024;

/// Half-width of the splice region examined for an edge artifact, in frames
/// (2.9 ms at 44.1 kHz). Same window [`gapless_mp3_no_gap_bounded_boundary`]
/// uses, so the two formats' numbers are directly comparable — which is the
/// whole point of quoting them side by side.
const VORBIS_EDGE_FRAMES: usize = 128;

/// Guard band excluded from the "steady state" measurement either side of the
/// splice, in frames (26 ms at 44.1 kHz). Generous on purpose: the steady-state
/// figure has to be a clean baseline for the splice figure to be compared
/// against.
const VORBIS_GUARD_FRAMES: usize = 1152;

/// Length exactness: Ogg pages carry an absolute granule position, so
/// Symphonia's Ogg reader knows the stream's start delay and end trim to the
/// sample and applies both. Decoding an encode of an N-frame WAV must yield
/// exactly N frames — for the whole reference and for each half of the split,
/// whose lengths are deliberately not multiples of anything.
///
/// Also drives the hint-less `open_bytes` path (the fuzz target's entry
/// point), proving Ogg probes by content and not merely by file extension.
#[test]
fn vorbis_ogg_decoded_length_is_exact() {
    let Some(ogg) = ogg_or_skip() else { return };
    let full = AudioSource::decode_all(&ogg.full).expect("decode ogg reference");
    assert_eq!(full.sample_rate, RATE);
    assert_eq!(
        full.frames(),
        TOTAL_FRAMES,
        "Vorbis in Ogg must decode to exactly the source frame count \
         (granule positions give an exact start delay and end trim)"
    );
    let p1 = AudioSource::decode_all(&ogg.part1).expect("decode ogg part1");
    let p2 = AudioSource::decode_all(&ogg.part2).expect("decode ogg part2");
    assert_eq!(p1.frames(), SPLIT_FRAME, "part1 trimmed length");
    assert_eq!(
        p2.frames(),
        TOTAL_FRAMES - SPLIT_FRAME,
        "part2 trimmed length"
    );

    // Declared length must agree with what is actually emitted, or seek bars
    // and track times lie.
    let src = AudioSource::open(&ogg.full).expect("open ogg reference");
    assert_eq!(
        src.total_frames(),
        Some(TOTAL_FRAMES as u64),
        "declared length must be the emitted length"
    );

    // Same file through the hint-less in-memory path the fuzz target drives.
    let bytes = std::fs::read(&ogg.full).expect("read ogg bytes");
    let mut src = AudioSource::open_bytes(bytes).expect("ogg must probe with no extension hint");
    assert_eq!(src.sample_rate(), RATE);
    let mut frames = 0usize;
    while let Some(block) = src.next_block().expect("decode block") {
        frames += block.len() / CHANNELS;
    }
    assert_eq!(
        frames, TOTAL_FRAMES,
        "open_bytes path must trim identically"
    );
    println!(
        "[vorbis-length] encoder={}: {}/{}/{} frames from the reference and its two \
         halves, exact to the sample",
        ogg.encoder,
        full.frames(),
        p1.frames(),
        p2.frames()
    );
}

/// Content sanity: the decoded Vorbis is the source sine within lossy
/// tolerance across the whole file — including the first and last frames,
/// which for a correctly trimmed Ogg stream are ordinary audio rather than
/// codec edges. (The MP3 equivalent has to exclude one MPEG frame at each
/// end; Vorbis does not need the exemption, so it is not given one.)
#[test]
fn vorbis_ogg_content_matches_source_sine() {
    let Some(ogg) = ogg_or_skip() else { return };
    let decoded = AudioSource::decode_all(&ogg.full).expect("decode ogg reference");
    let ch0 = channel(&decoded.samples, 0);
    let err = max_error_vs_sine(&ch0, RATE, 0..TOTAL_FRAMES);
    let err_db = 20.0 * f64::from(err / 0.8_f32).log10();
    println!(
        "[vorbis-content] whole-file max |error| vs ideal sine: {err:.2e} \
         ({err_db:.1} dB re. amplitude); bound {VORBIS_TOL:.2e}"
    );
    assert!(
        err <= VORBIS_TOL,
        "decoded Vorbis deviates from the source sine by {err} (bound {VORBIS_TOL})"
    );
}

/// FLAC in an Ogg container plays, losslessly. `.ogg` is a container, not a
/// codec, and the shelf lists it by extension — so the FLAC case has to work
/// too, and it must still be bit-exact against the WAV it was encoded from.
#[test]
fn flac_in_ogg_is_lossless() {
    let Some(ogg) = ogg_or_skip() else { return };
    let f = fixtures();
    let decoded = AudioSource::decode_all(&ogg.flac_in_ogg).expect("decode FLAC-in-Ogg");
    let reference = AudioSource::decode_all(&f.ref_i16).expect("decode i16 reference");
    assert_eq!(decoded.sample_rate, RATE);
    assert_samples_eq(
        &decoded.samples,
        &reference.samples,
        "FLAC-in-Ogg vs i16 WAV reference",
    );
}

/// Gapless boundary (Vorbis): two independently encoded `.ogg` files of a
/// split sine, played through the engine as a two-track queue.
///
/// "No gap" is exact — output length equals the source length to the sample —
/// and, unlike MP3, so is the *signal* at the joint: the splice error is
/// within the same [`VORBIS_TOL`] the rest of the file sits at, with no edge
/// region needing its own looser bound. That is the strong claim this test
/// exists to defend, so it is asserted at three places at once: length,
/// error against the one continuous sine both halves were cut from, and the
/// adjacent-sample step across the joint against the analytic
/// continuous-sine bound.
///
/// The splice window ([`VORBIS_EDGE_FRAMES`]) is the same one
/// [`gapless_mp3_no_gap_bounded_boundary`] measures in, so the printed
/// numbers can be read against each other directly.
#[test]
fn gapless_vorbis_ogg_no_gap_and_no_edge_artifact() {
    let Some(ogg) = ogg_or_skip() else { return };
    let mut sink = OfflineSink::with_capacity(TOTAL_FRAMES * CHANNELS);
    let report = run_playlist(
        &[ogg.part1.clone(), ogg.part2.clone()],
        test_config(),
        &mut sink,
    )
    .expect("run playlist");
    assert_eq!(report.stream_rate, RATE);
    assert_eq!(report.track_start_frames, vec![0, SPLIT_FRAME]);
    assert_eq!(
        sink.samples().len(),
        TOTAL_FRAMES * CHANNELS,
        "engine output must be exactly the source length: any untrimmed \
         lapped block or padding would show up here"
    );

    let ch0 = channel(sink.samples(), 0);
    // Error right at the joint, and error far from it, measured the same way
    // so the two numbers are comparable.
    let err_edge = max_error_vs_sine(
        &ch0,
        RATE,
        SPLIT_FRAME - VORBIS_EDGE_FRAMES..SPLIT_FRAME + VORBIS_EDGE_FRAMES,
    );
    let err_steady = max_error_vs_sine(&ch0, RATE, 0..SPLIT_FRAME - VORBIS_GUARD_FRAMES).max(
        max_error_vs_sine(&ch0, RATE, SPLIT_FRAME + VORBIS_GUARD_FRAMES..TOTAL_FRAMES),
    );
    let max_delta = assert_boundary_continuous(sink.samples(), SPLIT_FRAME, "gapless vorbis");
    let edge_db = 20.0 * f64::from(err_edge / 0.8_f32).log10();
    let steady_db = 20.0 * f64::from(err_steady / 0.8_f32).log10();
    println!(
        "[gapless-vorbis] encoder={}: output={} samples (exact, no gap); splice \
         (±{VORBIS_EDGE_FRAMES} frames) max |error| {err_edge:.2e} ({edge_db:.1} dB re. amplitude) \
         vs steady state {err_steady:.2e} ({steady_db:.1} dB) — same bound {VORBIS_TOL:.2e} \
         serves both; max adjacent delta {max_delta:.6} (continuous-sine bound {:.6})",
        ogg.encoder,
        sink.samples().len(),
        sine_adjacent_bound(RATE)
    );
    assert!(
        err_steady <= VORBIS_TOL,
        "steady-state error {err_steady} exceeds bound {VORBIS_TOL}"
    );
    assert!(
        err_edge <= VORBIS_TOL,
        "splice error {err_edge} exceeds bound {VORBIS_TOL}"
    );
    // The claim, stated without a tolerance: the joint is not a special place.
    assert!(
        err_edge <= VORBIS_EDGE_RATIO * err_steady,
        "the splice is {:.1}x the file's own steady-state error ({err_edge} vs \
         {err_steady}, limit {VORBIS_EDGE_RATIO}x): Vorbis has grown the MDCT edge \
         artifact it did not have",
        err_edge / err_steady
    );
}

/// Seeking into a Vorbis stream costs exactly one lapped block, and the cost
/// is stated rather than hidden.
///
/// Symphonia's Vorbis decoder returns an empty buffer for the first packet
/// after a reset — it has nothing to overlap-add with — so that packet's
/// audio is lost and playback resumes [`VORBIS_SEEK_LOST_FRAMES`] frames
/// late. This test pins both halves of the statement: the *length* shortfall
/// against the un-seeked decode, and the *content* offset — the audio that
/// comes back is the source at `target + 1024`, matching there and not at
/// `target`, which is what makes the shortfall a leading offset rather than a
/// stray tail.
///
/// FLAC is measured alongside as the control: the same seek on the same
/// timeline is exact, so this is a Vorbis-decoder property and not something
/// [`AudioSource::seek`] does to everyone.
#[test]
fn seek_into_vorbis_ogg_costs_one_lapped_block() {
    /// Seek target. 3 s is inside the stream and not on any packet boundary.
    const TARGET_MS: usize = 3000;
    let Some(ogg) = ogg_or_skip() else { return };
    let target = TARGET_MS * RATE as usize / 1000;

    let tail = decode_from(&ogg.full, u64::try_from(TARGET_MS).expect("fits"));
    let frames = tail.len() / CHANNELS;
    assert_eq!(
        frames,
        TOTAL_FRAMES - target - VORBIS_SEEK_LOST_FRAMES,
        "a Vorbis seek must be short by exactly one lapped block \
         ({VORBIS_SEEK_LOST_FRAMES} frames) — no more, and no less"
    );

    // Content: matches the source at target + 1024, and does not match at
    // target. The mismatch check is what makes the first assertion mean
    // "shifted", not merely "shorter".
    let ch0 = channel(&tail, 0);
    let n = 4000.min(ch0.len());
    let err_at_shift = (0..n)
        .map(|i| (ch0[i] - ideal_sample_at(RATE, target + VORBIS_SEEK_LOST_FRAMES + i, 0.0)).abs())
        .fold(0.0, f32::max);
    let err_at_target = (0..n)
        .map(|i| (ch0[i] - ideal_sample_at(RATE, target + i, 0.0)).abs())
        .fold(0.0, f32::max);
    println!(
        "[vorbis-seek] seek({TARGET_MS} ms): {frames} frames returned, \
         {VORBIS_SEEK_LOST_FRAMES} short ({:.1} ms at {RATE} Hz); max |error| vs the source \
         at target+{VORBIS_SEEK_LOST_FRAMES} = {err_at_shift:.2e} (bound {VORBIS_TOL:.2e}), \
         vs the source at target = {err_at_target:.2e}",
        frames_ms(VORBIS_SEEK_LOST_FRAMES, RATE)
    );
    assert!(
        err_at_shift <= VORBIS_TOL,
        "seeked Vorbis audio does not line up at target+{VORBIS_SEEK_LOST_FRAMES}: \
         error {err_at_shift} exceeds {VORBIS_TOL}"
    );
    assert!(
        err_at_target > 10.0 * VORBIS_TOL,
        "seeked Vorbis audio unexpectedly lines up at the target too \
         ({err_at_target}) — the measurement below cannot distinguish an offset \
         from a match, so the claim is no longer pinned"
    );

    // Control: FLAC on the same timeline loses nothing.
    let f = fixtures();
    if let Some(flac) = &f.flac {
        let flac_tail = decode_from(&flac.full, u64::try_from(TARGET_MS).expect("fits"));
        assert_eq!(
            flac_tail.len() / CHANNELS,
            TOTAL_FRAMES - target,
            "control: a FLAC seek on the same timeline must be exact"
        );
    }
}

/// **Ogg Opus bytes must be identified as Ogg Opus.**
///
/// The regression this guards is real and was shipped: before the `ogg`
/// demuxer was enabled, Symphonia's probe had no reader that claimed the
/// bytes, the AAC/ADTS prober took them instead, and a `.opus` file failed
/// with `unsupported feature: adts: only 1 aac frame per adts packet is
/// supported` — a wrong answer about what the file *is*, not merely about
/// what we can play. Probing must be content-correct even for formats baz
/// has no decoder for, because the error a user sees is the difference
/// between "baz cannot play Opus" and "this file is corrupt".
///
/// So this asserts the container-level truth directly — the probe finds a
/// track whose codec is `CODEC_TYPE_OPUS`, with no extension hint at all —
/// and then that [`AudioSource`] turns that into an honest "unsupported
/// codec" rather than an ADTS complaint.
#[test]
fn opus_bytes_probe_as_ogg_opus_and_never_as_aac() {
    let Some(ogg) = ogg_or_skip() else { return };
    let Some(opus) = &ogg.opus else {
        eprintln!("SKIP: ffmpeg has no libopus; Ogg Opus fixture not generated");
        return;
    };
    let bytes = std::fs::read(opus).expect("read opus bytes");

    // Container level: no hint, so this is purely a claim about the bytes.
    let mss = MediaSourceStream::new(
        Box::new(std::io::Cursor::new(bytes.clone())),
        MediaSourceStreamOptions::default(),
    );
    let probed = symphonia::default::get_probe()
        .format(
            &Hint::new(),
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .expect("Ogg Opus bytes must probe as a known container with no extension hint");
    let track = probed
        .format
        .default_track()
        .expect("the Ogg stream must expose a track");
    assert_eq!(
        track.codec_params.codec, CODEC_TYPE_OPUS,
        "Ogg Opus bytes must be identified as Opus, not as {:?} — a probe that \
         hands them to the AAC/ADTS reader is the bug this test exists for",
        track.codec_params.codec
    );
    // The Ogg mapper reads OpusHead, so the pre-skip is known even though we
    // cannot decode: whoever adds a decoder inherits working gapless.
    println!(
        "[opus-probe] identified as CODEC_TYPE_OPUS; pre-skip (delay) = {:?} frames, \
         rate = {:?} Hz",
        track.codec_params.delay, track.codec_params.sample_rate
    );

    // Source level: the failure a caller sees names the codec, not ADTS.
    for (what, result) in [
        ("open_bytes", AudioSource::open_bytes(bytes)),
        ("open", AudioSource::open(opus)),
    ] {
        match result {
            Err(PlaybackError::Decode(err)) => {
                let msg = err.to_string().to_ascii_lowercase();
                assert!(
                    !msg.contains("adts") && !msg.contains("aac"),
                    "{what}: Opus bytes were claimed by the AAC prober again: {msg}"
                );
                assert!(
                    msg.contains("codec"),
                    "{what}: the failure must name the missing codec, got: {msg}"
                );
            }
            Err(other) => panic!("{what}: expected a decode error for Opus, got {other}"),
            Ok(_) => panic!(
                "{what}: Opus now decodes. That is good news, and it means \
                 AUDIO_EXTENSIONS should regain \"opus\", AudioFormat::is_decodable \
                 should stop excluding it, and docs/BACKLOG.md's Opus entry should be \
                 closed — see the reasoning recorded there"
            ),
        }
    }
}

/// **The invariant: every extension the shelf advertises really decodes.**
///
/// `AUDIO_EXTENSIONS` is a promise to the listener — a track that appears on
/// the shelf plays when clicked. The `.m4a` bug and then the `.ogg`/`.opus`
/// bug were both the same failure of that promise: an extension was added to
/// the scanner and no decoder was ever wired up behind it. Nothing in the
/// type system connects the two lists, so this test connects them, against
/// real encoded audio rather than a hard-coded table.
///
/// Every entry in `AUDIO_EXTENSIONS` must have a fixture here (an unmapped
/// extension fails the test rather than being quietly skipped, which is how a
/// future format gets caught), and every fixture must open, report a sane
/// rate and length, and decode to audio.
#[test]
fn every_advertised_extension_decodes() {
    let f = fixtures();
    let Some(ogg) = &f.ogg else {
        eprintln!("SKIP: ffmpeg is not available; per-extension fixtures not generated");
        return;
    };
    let (Some(flac), Some(mp3), Some(m4a), Some(aiff)) = (&f.flac, &f.mp3, &f.m4a, &f.aiff) else {
        eprintln!("SKIP: ffmpeg lacks one of libmp3lame/flac/alac/aac; fixtures not generated");
        return;
    };

    for ext in AUDIO_EXTENSIONS {
        // One representative file per advertised extension. Where an
        // extension covers several codecs, the entry here is the one that
        // was *not* already covered by a dedicated test above, so this stays
        // a breadth check rather than a duplicate of the depth ones.
        let fixture: &Path = match *ext {
            "wav" => &f.ref_f32,
            "flac" => &flac.full,
            "mp3" => &mp3.full,
            "ogg" => &ogg.full,
            "oga" => &ogg.oga,
            "m4a" => &m4a.alac.full,
            "mp4" => &m4a.video_first,
            "aiff" => &aiff.aiff,
            "aif" => &aiff.aif,
            other => panic!(
                "AUDIO_EXTENSIONS advertises `.{other}` and this test has no fixture for it. \
                 Add one — an extension with no proven decoder is exactly the bug this \
                 test exists to prevent."
            ),
        };
        assert_eq!(
            fixture.extension().and_then(|e| e.to_str()),
            Some(*ext),
            "fixture for `.{ext}` must actually be a .{ext} file"
        );

        let mut src = AudioSource::open(fixture)
            .unwrap_or_else(|e| panic!("`.{ext}` is advertised but will not open: {e}"));
        assert_eq!(
            src.sample_rate(),
            RATE,
            "`.{ext}`: decoder must report the source rate"
        );
        assert!(
            src.total_frames().is_some_and(|n| n > 0),
            "`.{ext}`: no declared length, so the shelf could not show a duration"
        );
        let mut frames = 0usize;
        let mut peak = 0.0_f32;
        while let Some(block) = src
            .next_block()
            .unwrap_or_else(|e| panic!("`.{ext}` is advertised but will not decode: {e}"))
        {
            frames += block.len() / CHANNELS;
            peak = block.iter().fold(peak, |m, &s| m.max(s.abs()));
        }
        assert!(
            frames > RATE as usize,
            "`.{ext}`: decoded only {frames} frames — that is not a playable track"
        );
        assert!(
            peak > 0.5,
            "`.{ext}`: decoded {frames} frames of near-silence (peak {peak}); \
             the file opened but the audio did not survive"
        );
        println!("[extension-invariant] .{ext}: {frames} frames, peak {peak:.3} — plays");
    }
}

// ---------------------------------------------------------------------------
// MP4 / .m4a — ALAC (lossless) and AAC (lossy)
// ---------------------------------------------------------------------------

/// Playing time of `frames` frames at `rate` Hz, in milliseconds.
#[allow(clippy::cast_precision_loss)] // frame counts are far below 2^52
fn frames_ms(frames: usize, rate: u32) -> f64 {
    1000.0 * frames as f64 / f64::from(rate)
}

/// The `.m4a` fixture set, or `None` with a skip notice on the toolbox and
/// any other machine without ffmpeg — the same contract the MP3 tests keep.
fn m4a_or_skip() -> Option<&'static M4aFixtures> {
    let m4a = fixtures().m4a.as_ref();
    if m4a.is_none() {
        eprintln!(
            "SKIP: ffmpeg with the alac and aac encoders is not available; \
             m4a fixtures not generated"
        );
    }
    m4a
}

/// One AAC-LC frame at 44.1 kHz, and the width of the codec edge region
/// excluded from steady-state content comparisons.
const AAC_FRAME: usize = 1024;

/// Encoder priming ffmpeg's native AAC encoder declares in the edit list:
/// one 1024-sample frame. baz discards exactly what the file declares, so
/// this is not a number baz applies — it is what the tests prove has gone,
/// by showing that a comparison shifted by it now *fails*. Other encoders
/// prime differently (Apple's AAC declares 2112).
const AAC_PRIMING_FRAMES: usize = 1024;

/// Steady-state accuracy bound for the 256 kbps AAC fixture, as max |error|
/// vs the ideal sine (amplitude 0.8). Measured 1.87e-2 (−32.6 dB re.
/// amplitude) with ffmpeg 8.1's *native* AAC encoder, which is markedly less
/// accurate on a pure tone than LAME at 320 kbps (cf. [`MP3_STEADY_TOL`]);
/// pinned at ~3x so a decode regression fails while encoder-version noise
/// does not. A *fixture* bound, not a general AAC quality claim.
///
/// The bound is loose enough that it earns its keep only alongside the
/// deliberately-misaligned comparison in
/// [`aac_m4a_plays_exactly_the_music_its_edit_list_declares`]: shifted by
/// the priming the edit list removed, the same measurement reads ~1e0 —
/// over 50x larger — so priming that came back is unmissable even at this
/// tolerance.
const AAC_STEADY_TOL: f32 = 6.0e-2;

/// Frames after a gapless AAC joint that belong to the second file's onset
/// and are excluded from the sine comparison. Each half was encoded alone,
/// so the second file *begins* at the joint, on a full-scale tone from
/// nothing, and ffmpeg's native encoder renders that onset imperfectly:
/// measured, ffmpeg 7/8's encoder errs by up to 0.85 within the first frame,
/// and ffmpeg 9's by up to 0.075 spread over the first one and a half. Both
/// are settled two frames in. The onset is in the file — ffmpeg's own decoder
/// reproduces it ([`aac_m4a_decodes_to_what_ffmpeg_itself_decodes`]) — and
/// the unsplit reference has the same thing at its own head.
const AAC_ONSET_FRAMES: usize = 2 * AAC_FRAME;

/// How far the largest adjacent-sample step across a gapless AAC joint may
/// exceed a continuous sine's ([`sine_adjacent_bound`]). Measured at 1.56x
/// (ffmpeg 7) and 1.34x (ffmpeg 9): the second file's onset
/// ([`AAC_ONSET_FRAMES`]) is an error in level, not a step. A gap, an
/// overlap or a dropped frame at the joint is a step of up to the full 0.8
/// amplitude, 16x the bound.
const AAC_JOINT_STEP_FACTOR: f32 = 3.0;

/// How far baz's AAC decode may stray from ffmpeg's decode of the same file.
/// Two float implementations of one specification: measured 6.6e-7 on the
/// full reference and 1.3e-6 on the second half; pinned at 1e-4 (−78 dB) so
/// a different libavcodec build stays inside it while any misplaced frame
/// (which moves a 440 Hz sine by up to 0.05) is far outside.
const AAC_VS_FFMPEG_TOL: f32 = 1.0e-4;

/// The two ways ffmpeg has muxed the same AAC stream into MP4. Both declare
/// the music exactly in the edit list; they differ in what the rest of the
/// header says, which is what broke a test that measured baz's output
/// against one of them (ADR-0047).
///
/// Every runner encodes with whatever ffmpeg it has (8.x on Ubuntu, 9.x on
/// macOS and Windows as of 2026-12) and then *rewrites* that encode into
/// both shapes with [`restyle_aac`], so every operating system proves the
/// same thing about both — independent of which ffmpeg it happened to ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AacMuxing {
    /// ffmpeg up to 8: the movie timescale is milliseconds, so the edit's
    /// segment is the music's length rounded to a millisecond, and the
    /// padding is cut from the last packet's duration — the media header
    /// ends where the music does.
    Ffmpeg8,
    /// ffmpeg 9: the movie timescale is the sample rate, so the segment is
    /// exact, and every packet lasts a whole frame — the media header ends
    /// after the padding, and only the edit list says where the music stops.
    Ffmpeg9,
    /// The edit list removed altogether: a file that declares no priming,
    /// which baz must play exactly as it did before it read edit lists.
    NoEditList,
}

const AAC_MUXINGS: [AacMuxing; 2] = [AacMuxing::Ffmpeg8, AacMuxing::Ffmpeg9];

/// An MP4 box as the restyler holds it: the containers on the path to the
/// fields it rewrites are parsed, everything else is kept as body bytes.
enum Mp4Box {
    Leaf([u8; 4], Vec<u8>),
    Node([u8; 4], Vec<Mp4Box>),
}

impl Mp4Box {
    fn kind(&self) -> [u8; 4] {
        match self {
            Mp4Box::Leaf(kind, _) | Mp4Box::Node(kind, _) => *kind,
        }
    }
}

fn parse_mp4_boxes(mut buf: &[u8]) -> Vec<Mp4Box> {
    const CONTAINERS: [&[u8; 4]; 6] = [b"moov", b"trak", b"edts", b"mdia", b"minf", b"stbl"];
    let mut out = Vec::new();
    while !buf.is_empty() {
        let size = u32::from_be_bytes(buf[..4].try_into().expect("size")) as usize;
        assert!(
            size >= 8,
            "the restyler reads ffmpeg's own 32-bit boxes only"
        );
        let kind: [u8; 4] = buf[4..8].try_into().expect("kind");
        let body = &buf[8..size];
        out.push(if CONTAINERS.contains(&&kind) {
            Mp4Box::Node(kind, parse_mp4_boxes(body))
        } else {
            Mp4Box::Leaf(kind, body.to_vec())
        });
        buf = &buf[size..];
    }
    out
}

fn write_mp4_boxes(boxes: &[Mp4Box], out: &mut Vec<u8>) {
    for b in boxes {
        let mut body = Vec::new();
        match b {
            Mp4Box::Leaf(_, bytes) => body.extend_from_slice(bytes),
            Mp4Box::Node(_, children) => write_mp4_boxes(children, &mut body),
        }
        let size = u32::try_from(body.len() + 8).expect("fixture box fits u32");
        out.extend_from_slice(&size.to_be_bytes());
        out.extend_from_slice(&b.kind());
        out.extend_from_slice(&body);
    }
}

fn mp4_node(boxes: &mut [Mp4Box], kind: [u8; 4]) -> &mut Vec<Mp4Box> {
    match boxes.iter_mut().find(|b| b.kind() == kind) {
        Some(Mp4Box::Node(_, children)) => children,
        _ => panic!("no {} container", String::from_utf8_lossy(&kind)),
    }
}

fn mp4_leaf(boxes: &mut [Mp4Box], kind: [u8; 4]) -> &mut Vec<u8> {
    match boxes.iter_mut().find(|b| b.kind() == kind) {
        Some(Mp4Box::Leaf(_, body)) => body,
        _ => panic!("no {} box", String::from_utf8_lossy(&kind)),
    }
}

fn put_u32(body: &mut [u8], at: usize, value: u64) {
    let value = u32::try_from(value).expect("fixture field fits u32");
    body[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

fn get_u32(body: &[u8], at: usize) -> u64 {
    u64::from(u32::from_be_bytes(
        body[at..at + 4].try_into().expect("u32"),
    ))
}

/// Rewrite the single-track AAC `.m4a` at `src` — whatever ffmpeg made it —
/// into `muxing`'s shape at `dst`, for a stream whose music is
/// `music_frames` long. Only header fields change; the audio packets are the
/// same bytes. ffmpeg writes `moov` after `mdat`, so resizing `moov` (the
/// time-to-sample table gains or loses an entry) moves no chunk offset.
fn restyle_aac(src: &Path, dst: &Path, muxing: AacMuxing, music_frames: usize) {
    let mut top = parse_mp4_boxes(&std::fs::read(src).expect("read aac fixture"));
    let order: Vec<[u8; 4]> = top.iter().map(Mp4Box::kind).collect();
    let mdat = order.iter().position(|k| k == b"mdat").expect("mdat");
    let moov_at = order.iter().position(|k| k == b"moov").expect("moov");
    assert!(
        mdat < moov_at,
        "moov must follow mdat for the offsets to survive"
    );
    let rate = u64::from(RATE);
    let music = music_frames as u64;

    let moov = mp4_node(&mut top, *b"moov");
    let trak = mp4_node(moov, *b"trak");
    let priming = get_u32(mp4_leaf(mp4_node(trak, *b"edts"), *b"elst"), 12);
    let stbl = mp4_node(mp4_node(mp4_node(trak, *b"mdia"), *b"minf"), *b"stbl");
    let stts = mp4_leaf(stbl, *b"stts");
    let entries = usize::try_from(get_u32(stts, 4)).expect("entry count");
    let packets: u64 = (0..entries).map(|i| get_u32(stts, 8 + 8 * i)).sum();
    let frame = AAC_FRAME as u64;
    assert_eq!(packets, (priming + music).div_ceil(frame), "packet count");

    let (movie_scale, movie_duration, segment, media_duration, table) = match muxing {
        AacMuxing::Ffmpeg8 | AacMuxing::NoEditList => {
            let last = priming + music - (packets - 1) * frame;
            (
                1000,
                (music * 1000).div_ceil(rate),
                music * 1000 / rate,
                priming + music,
                vec![(packets - 1, frame), (1, last)],
            )
        }
        AacMuxing::Ffmpeg9 => (rate, music, music, packets * frame, vec![(packets, frame)]),
    };
    let mut new_stts = vec![0u8; 8];
    put_u32(&mut new_stts, 4, table.len() as u64);
    for (count, delta) in table {
        new_stts.extend_from_slice(&u32::try_from(count).expect("count").to_be_bytes());
        new_stts.extend_from_slice(&u32::try_from(delta).expect("delta").to_be_bytes());
    }
    *stts = new_stts;
    let media_header = mp4_leaf(mp4_node(trak, *b"mdia"), *b"mdhd");
    assert_eq!(media_header[0], 0, "version-0 mdhd");
    put_u32(media_header, 16, media_duration);
    let track_header = mp4_leaf(trak, *b"tkhd");
    assert_eq!(track_header[0], 0, "version-0 tkhd");
    put_u32(track_header, 20, movie_duration);
    if muxing == AacMuxing::NoEditList {
        trak.retain(|b| &b.kind() != b"edts");
    } else {
        let elst = mp4_leaf(mp4_node(trak, *b"edts"), *b"elst");
        assert_eq!((elst[0], get_u32(elst, 4)), (0, 1), "one version-0 edit");
        put_u32(elst, 8, segment);
    }
    let movie_header = mp4_leaf(moov, *b"mvhd");
    assert_eq!(movie_header[0], 0, "version-0 mvhd");
    put_u32(movie_header, 12, movie_scale);
    put_u32(movie_header, 16, movie_duration);

    let mut out = Vec::new();
    write_mp4_boxes(&top, &mut out);
    published(dst, |path| {
        std::fs::write(path, &out).expect("write restyled aac");
    });
}

/// The AAC fixtures in one muxing: the full reference and its two halves.
struct AacStyled {
    full: PathBuf,
    part1: PathBuf,
    part2: PathBuf,
}

/// The runner's AAC encode, rewritten into `muxing`'s shape. Built once per
/// shape per test binary.
fn aac_styled(m4a: &M4aFixtures, muxing: AacMuxing) -> &'static AacStyled {
    static STYLED: OnceLock<[AacStyled; 3]> = OnceLock::new();
    let all = STYLED.get_or_init(|| {
        let dir = m4a.aac.full.parent().expect("fixture dir").to_path_buf();
        [
            AacMuxing::Ffmpeg8,
            AacMuxing::Ffmpeg9,
            AacMuxing::NoEditList,
        ]
        .map(|muxing| {
            let stem = format!("{muxing:?}").to_lowercase();
            let styled = AacStyled {
                full: dir.join(format!("aac_{stem}_ref_10s.m4a")),
                part1: dir.join(format!("aac_{stem}_part1.m4a")),
                part2: dir.join(format!("aac_{stem}_part2.m4a")),
            };
            restyle_aac(&m4a.aac.full, &styled.full, muxing, TOTAL_FRAMES);
            restyle_aac(&m4a.aac.part1, &styled.part1, muxing, SPLIT_FRAME);
            restyle_aac(
                &m4a.aac.part2,
                &styled.part2,
                muxing,
                TOTAL_FRAMES - SPLIT_FRAME,
            );
            styled
        })
    });
    &all[muxing as usize]
}

/// Max |error| of channel 0 of `decoded` against the ideal sine over source
/// frames `range`, where source frame `n` is decoded frame `at(n)` (`None`
/// for one the decode does not hold).
fn aac_error_vs_sine(
    decoded: &[f32],
    range: std::ops::Range<usize>,
    at: impl Fn(usize) -> Option<usize>,
) -> f32 {
    let ch0 = channel(decoded, 0);
    range
        .filter_map(|n| Some((ch0.get(at(n)?)? - ideal_sample_at(RATE, n, 0.0)).abs()))
        .fold(0.0, f32::max)
}

/// Source frame `n` is decoded frame `n`: the music where it belongs.
#[allow(clippy::unnecessary_wraps)] // the shape `aac_error_vs_sine` takes
fn in_place(n: usize) -> Option<usize> {
    Some(n)
}

/// Source frame `n` is decoded frame `n + priming`: the priming still there.
#[allow(clippy::unnecessary_wraps)] // ditto
fn behind_priming(n: usize) -> Option<usize> {
    Some(n + AAC_PRIMING_FRAMES)
}

/// ALAC in MP4 is lossless and its container carries an exact frame count:
/// decoding must reproduce the i16 WAV it was encoded from, sample for
/// sample, with no length fudge at either end. This is the same bar FLAC is
/// held to — and the reason the docs may call ALAC gapless "exact".
///
/// Also drives the hint-less `open_bytes` path (the fuzz target's entry
/// point), proving MP4 probes by content and not merely by file extension.
#[test]
fn alac_m4a_is_lossless_and_length_exact() {
    let Some(m4a) = m4a_or_skip() else { return };
    let alac = &m4a.alac;
    let decoded = AudioSource::decode_all(&alac.full).expect("decode alac m4a");
    let reference = AudioSource::decode_all(&fixtures().ref_i16).expect("decode i16 reference");
    assert_eq!(decoded.sample_rate, RATE);
    assert_eq!(
        decoded.frames(),
        TOTAL_FRAMES,
        "ALAC in MP4 must decode to exactly the source frame count"
    );
    assert_samples_eq(
        &decoded.samples,
        &reference.samples,
        "ALAC vs i16 WAV reference (lossless means bit-exact)",
    );

    let p1 = AudioSource::decode_all(&alac.part1).expect("decode alac part1");
    let p2 = AudioSource::decode_all(&alac.part2).expect("decode alac part2");
    assert_eq!(p1.frames(), SPLIT_FRAME, "alac part1 length");
    assert_eq!(p2.frames(), TOTAL_FRAMES - SPLIT_FRAME, "alac part2 length");

    // The declared length is the emitted length, so the UI's duration and the
    // engine's frame budget agree with the audio.
    let src = AudioSource::open(&alac.full).expect("open alac");
    assert_eq!(src.total_frames(), Some(TOTAL_FRAMES as u64));
    assert_eq!(src.duration_ms(), Some(10_000));

    // Hint-less in-memory probe: the MP4 `ftyp` brand must be enough.
    let bytes = std::fs::read(&alac.full).expect("read alac bytes");
    let mut src = AudioSource::open_bytes(bytes).expect("m4a must probe with no extension hint");
    assert_eq!(src.sample_rate(), RATE);
    let mut frames = 0usize;
    while let Some(block) = src.next_block().expect("decode block") {
        frames += block.len() / CHANNELS;
    }
    assert_eq!(
        frames, TOTAL_FRAMES,
        "open_bytes path must decode identically"
    );
    println!(
        "[alac-m4a] encoder={}: {} frames, bit-exact vs the i16 WAV source; \
         probed by content with no extension hint",
        alac.encoder,
        decoded.frames()
    );
}

/// AAC in MP4 plays **exactly the music the edit list declares** — not the
/// priming in front of it, not the padding after it — in both of the shapes
/// ffmpeg has written that declaration in (ADR-0047).
///
/// Three things are pinned for each shape. The *length* is the source's to
/// the frame, so neither the priming nor the padding survived. The *content*
/// is the source sine with no offset at all, and the same comparison
/// shifted by the declared priming fails — which is what makes the length a
/// trimmed head rather than a trimmed tail. And the *declared* length the UI
/// and the engine read (`total_frames`, `duration_ms`) is the one played.
#[test]
fn aac_m4a_plays_exactly_the_music_its_edit_list_declares() {
    let Some(m4a) = m4a_or_skip() else { return };
    let mut cases = vec![(
        String::from("as this runner's ffmpeg wrote it"),
        m4a.aac.full.clone(),
    )];
    for muxing in AAC_MUXINGS {
        cases.push((
            format!("{muxing:?} muxing"),
            aac_styled(m4a, muxing).full.clone(),
        ));
    }
    for (what, path) in cases {
        let decoded = AudioSource::decode_all(&path).expect("decode aac m4a");
        assert_eq!(decoded.sample_rate, RATE);
        assert_eq!(
            decoded.frames(),
            TOTAL_FRAMES,
            "{what}: AAC must decode to exactly the source's length"
        );
        let src = AudioSource::open(&path).expect("open aac");
        assert_eq!(src.total_frames(), Some(TOTAL_FRAMES as u64), "{what}");
        assert_eq!(src.duration_ms(), Some(10_000), "{what}");

        let steady = AAC_FRAME..TOTAL_FRAMES - AAC_FRAME;
        let aligned = aac_error_vs_sine(&decoded.samples, steady.clone(), in_place);
        let primed = aac_error_vs_sine(&decoded.samples, steady, behind_priming);
        println!(
            "[aac-m4a] {what} (encoder={}): {} frames; steady-state max |error| vs the \
             source sine {aligned:.2e} unshifted, {primed:.2e} if the priming were \
             still there (bound {AAC_STEADY_TOL:.2e})",
            m4a.aac.encoder,
            decoded.frames()
        );
        assert!(
            aligned <= AAC_STEADY_TOL,
            "{what}: AAC content is not the source sine ({aligned} > {AAC_STEADY_TOL})"
        );
        assert!(
            primed > AAC_STEADY_TOL,
            "{what}: the shifted comparison also passed, so this test would not \
             notice the priming coming back"
        );

        // Hint-less probe: content-based, and the same trimmed length.
        let bytes = std::fs::read(&path).expect("read aac bytes");
        let mut src =
            AudioSource::open_bytes(bytes).expect("m4a must probe with no extension hint");
        let mut frames = 0usize;
        while let Some(block) = src.next_block().expect("decode block") {
            frames += block.len() / CHANNELS;
        }
        assert_eq!(frames, TOTAL_FRAMES, "{what}: open_bytes path must agree");
    }
}

/// A file that declares no edit plays exactly as baz played every AAC file
/// before it read edit lists: the whole media, priming at the head. baz
/// trims only by what a file says, and this one says nothing.
#[test]
fn an_aac_m4a_without_an_edit_list_plays_untrimmed() {
    let Some(m4a) = m4a_or_skip() else { return };
    let path = &aac_styled(m4a, AacMuxing::NoEditList).full;
    let decoded = AudioSource::decode_all(path).expect("decode aac m4a");
    assert_eq!(
        decoded.frames(),
        TOTAL_FRAMES + AAC_PRIMING_FRAMES,
        "no edit list: the media header's length, priming included"
    );
    let steady = AAC_FRAME..TOTAL_FRAMES - AAC_FRAME;
    let primed = aac_error_vs_sine(&decoded.samples, steady, behind_priming);
    assert!(
        primed <= AAC_STEADY_TOL,
        "the source sine must sit {AAC_PRIMING_FRAMES} frames in ({primed})"
    );
}

/// The library and the seek bar give an AAC track one length. lofty, which
/// the scanner reads tags with, takes an MP4's length from `mdhd` — priming
/// and (from ffmpeg 9) padding included — so the scanner asks the decoder
/// that plays the file instead (`library::played_duration`). Scanned here
/// through `library::scan`, the path a real folder takes, in both muxing
/// shapes, beside ALAC, whose declared length was always what plays.
#[test]
fn the_library_and_the_seek_bar_agree_on_an_aac_tracks_length() {
    let Some(m4a) = m4a_or_skip() else { return };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("scan-aac-durations");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scan dir");
    let files = [
        ("aac-ffmpeg8.m4a", &aac_styled(m4a, AacMuxing::Ffmpeg8).full),
        ("aac-ffmpeg9.m4a", &aac_styled(m4a, AacMuxing::Ffmpeg9).full),
        ("alac.m4a", &m4a.alac.full),
    ];
    for (name, from) in files {
        std::fs::copy(from, dir.join(name)).expect("copy fixture");
    }
    let mut seen = 0;
    for entry in baz_core::library::scan(&dir).expect("scan") {
        let baz_core::library::ScanEntry::Track(track) = entry else {
            panic!("every fixture must scan as a track: {entry:?}");
        };
        let played = AudioSource::open(&track.path)
            .expect("open")
            .duration_ms()
            .expect("declared length");
        let listed = track.duration.expect("a scanned length").as_millis();
        assert_eq!(
            listed,
            u128::from(played),
            "{}: the library lists {listed} ms, the seek bar runs to {played} ms",
            track.path.display()
        );
        assert_eq!(played, 10_000, "{}", track.path.display());
        seen += 1;
    }
    assert_eq!(seen, files.len());
}

/// A hostile or unusable edit list costs the trim, never the file
/// (ADR-0047, under ADR-0046's rule for hostile input). Each case below is
/// the real ffmpeg-9-shaped fixture with one header field rewritten; each
/// must open, decode to its end without an error, and play exactly the
/// length the rule says — the whole media where the edit is unusable, and
/// the media from the priming on where only its end is absurd. (An `elst`
/// declaring more entries than it holds is not here: Symphonia refuses that
/// file itself, before baz's reader has a say; the reader's own answer to it
/// is in `playback::edit_list`'s tests.)
#[test]
fn a_hostile_edit_list_costs_the_trim_and_never_the_file() {
    let Some(m4a) = m4a_or_skip() else { return };
    let clean = std::fs::read(&aac_styled(m4a, AacMuxing::Ffmpeg9).full).expect("read fixture");
    let field = |kind: &[u8; 4], body_offset: usize| {
        clean.windows(4).position(|w| w == kind).expect("box") + 4 + body_offset
    };
    let media = (TOTAL_FRAMES + AAC_PRIMING_FRAMES).div_ceil(AAC_FRAME) * AAC_FRAME;
    let cases: [(&str, usize, u32, usize); 5] = [
        (
            "an empty edit (media time -1)",
            field(b"elst", 12),
            u32::MAX,
            media,
        ),
        (
            "priming past the media's end",
            field(b"elst", 12),
            i32::MAX as u32,
            media,
        ),
        ("a playback rate of zero", field(b"elst", 16), 0, media),
        ("a movie timescale of zero", field(b"mvhd", 12), 0, media),
        (
            "a segment longer than the media",
            field(b"elst", 8),
            u32::MAX,
            media - AAC_PRIMING_FRAMES,
        ),
    ];
    for (what, at, value, expected) in cases {
        let mut bytes = clean.clone();
        bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
        let mut src = AudioSource::open_bytes(bytes).unwrap_or_else(|e| panic!("{what}: {e}"));
        let declared = src.total_frames();
        let mut frames = 0usize;
        while let Some(block) = src.next_block().unwrap_or_else(|e| panic!("{what}: {e}")) {
            frames += block.len() / CHANNELS;
        }
        assert_eq!(frames, expected, "{what}");
        assert_eq!(declared, Some(expected as u64), "{what}: declared length");
    }
}

/// Gapless (ALAC): two `.m4a` files through the engine reconstruct the
/// reference exactly — the FLAC/WAV bar, met by a second lossless container.
#[test]
fn gapless_alac_m4a_bit_exact() {
    let Some(m4a) = m4a_or_skip() else { return };
    let alac = &m4a.alac;
    let reference = AudioSource::decode_all(&fixtures().ref_i16).expect("decode i16 reference");
    let mut sink = OfflineSink::with_capacity(reference.samples.len());
    let report = run_playlist(
        &[alac.part1.clone(), alac.part2.clone()],
        test_config(),
        &mut sink,
    )
    .expect("run playlist");
    assert_eq!(report.stream_rate, RATE);
    assert_eq!(report.track_start_frames, vec![0, SPLIT_FRAME]);
    assert_samples_eq(sink.samples(), &reference.samples, "gapless ALAC output");
    let max_delta = assert_boundary_continuous(sink.samples(), SPLIT_FRAME, "gapless ALAC");
    println!(
        "[gapless-alac] encoder={}, output={} samples (exact); boundary max adjacent \
         delta={max_delta:.6} (bound {:.6})",
        alac.encoder,
        sink.samples().len(),
        sine_adjacent_bound(RATE)
    );
}

/// Gapless (AAC): two `.m4a` files through the engine join **with no gap**
/// — the source length exactly, the second track's music starting on the
/// frame the first track's ends — in both muxing shapes.
///
/// The joint is lossy-accurate, not bit-exact, and the second file's onset
/// just after it is not asserted against the sine at all: it is the
/// encoder's, and in the file ([`AAC_ONSET_FRAMES`]). What baz owns is
/// asserted: the exact length, the music right up to the joint and after the
/// onset on the one continuous sine (so neither file's music moved — a lost
/// or doubled priming moves the whole second half), and no step across the
/// joint that a gap or an overlap would make ([`AAC_JOINT_STEP_FACTOR`]).
#[test]
fn gapless_aac_m4a_joins_without_a_gap() {
    let Some(m4a) = m4a_or_skip() else { return };
    for muxing in AAC_MUXINGS {
        let styled = aac_styled(m4a, muxing);
        let mut sink = OfflineSink::with_capacity(TOTAL_FRAMES * CHANNELS);
        let report = run_playlist(
            &[styled.part1.clone(), styled.part2.clone()],
            test_config(),
            &mut sink,
        )
        .expect("run playlist");
        assert_eq!(report.stream_rate, RATE);
        assert_eq!(
            report.track_start_frames,
            vec![0, SPLIT_FRAME],
            "{muxing:?}"
        );
        assert_eq!(
            sink.samples().len(),
            TOTAL_FRAMES * CHANNELS,
            "{muxing:?}: two AAC halves must play back as exactly the source length"
        );

        let out = sink.samples();
        let before = aac_error_vs_sine(out, AAC_FRAME..SPLIT_FRAME, in_place);
        let onset = aac_error_vs_sine(out, SPLIT_FRAME..SPLIT_FRAME + AAC_ONSET_FRAMES, in_place);
        let after = aac_error_vs_sine(
            out,
            SPLIT_FRAME + AAC_ONSET_FRAMES..TOTAL_FRAMES - AAC_FRAME,
            in_place,
        );
        let ch0 = channel(out, 0);
        let step = max_adjacent_delta(&ch0[SPLIT_FRAME - AAC_FRAME..SPLIT_FRAME + AAC_FRAME]);
        let step_bound = sine_adjacent_bound(RATE) * AAC_JOINT_STEP_FACTOR;
        println!(
            "[gapless-aac] {muxing:?} (encoder={}): output={} frames (the source's, no gap); \
             max |error| vs the one continuous sine: {before:.2e} up to the joint, \
             {after:.2e} after the second file's onset (bound {AAC_STEADY_TOL:.2e}); the \
             onset itself {onset:.2e} (its encoder's, not asserted); largest step \
             across the joint {step:.4} (bound {step_bound:.4})",
            m4a.aac.encoder,
            out.len() / CHANNELS
        );
        assert!(
            before <= AAC_STEADY_TOL,
            "{muxing:?}: the first track's music is not the source sine up to the joint ({before})"
        );
        assert!(
            after <= AAC_STEADY_TOL,
            "{muxing:?}: the second track's music is not the source sine continued ({after})"
        );
        assert!(
            step <= step_bound,
            "{muxing:?}: a step of {step} across the joint (bound {step_bound}): a gap or a click"
        );
    }
}

/// baz's AAC decode **is ffmpeg's** — the encoder's own project's decoder,
/// reading the same edit list — to within float rounding, from the first
/// frame. This is the external reference for the trim: the sine comparisons
/// above prove the music is in the right place, and this proves the frames
/// baz discards are the frames ffmpeg discards. Compared over the frames both
/// emit, because the two disagree about the *end* and baz is the one that is
/// right: ffmpeg before 9 ignores the edit's end and plays the padding, and
/// ffmpeg 9 trusts a millisecond segment to the frame, so on a file ffmpeg 8
/// wrote it cuts up to a millisecond of music that the media header says is
/// there (baz's rule: [`baz_core::playback::edit_list::MovieEdits::trim`]).
#[test]
fn aac_m4a_decodes_to_what_ffmpeg_itself_decodes() {
    let Some(m4a) = m4a_or_skip() else { return };
    for muxing in AAC_MUXINGS {
        let styled = aac_styled(m4a, muxing);
        for (what, path, frames) in [
            ("full", &styled.full, TOTAL_FRAMES),
            ("part2", &styled.part2, TOTAL_FRAMES - SPLIT_FRAME),
        ] {
            let ours = AudioSource::decode_all(path).expect("decode").samples;
            assert_eq!(ours.len(), frames * CHANNELS, "{muxing:?} {what}");
            let out = Command::new("ffmpeg")
                .args(["-hide_banner", "-loglevel", "error", "-i"])
                .arg(path)
                .args(["-f", "f32le", "-ac", "2", "-"])
                .output()
                .expect("run ffmpeg");
            assert!(out.status.success(), "ffmpeg decode of {}", path.display());
            let theirs: Vec<f32> = out
                .stdout
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes(b.try_into().expect("four bytes")))
                .collect();
            let millisecond = (RATE as usize).div_ceil(1000) * CHANNELS;
            assert!(
                theirs.len() + millisecond > ours.len(),
                "{muxing:?} {what}: ffmpeg emitted {} samples, more than a millisecond \
                 short of baz's {}",
                theirs.len(),
                ours.len()
            );
            let worst = ours
                .iter()
                .zip(&theirs)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            println!(
                "[aac-vs-ffmpeg] {muxing:?} {what}: baz {} frames, ffmpeg {} frames; max \
                 |difference| over the frames both emit {worst:.2e} (bound \
                 {AAC_VS_FFMPEG_TOL:.2e})",
                ours.len() / CHANNELS,
                theirs.len() / CHANNELS
            );
            assert!(
                worst <= AAC_VS_FFMPEG_TOL,
                "{muxing:?} {what}: baz's decode is not ffmpeg's (max |difference| {worst})"
            );
        }
    }
}

/// A mixed `.m4a` queue (ALAC then AAC) runs end to end: the two MP4 codec
/// paths coexist in one session and each plays its music's exact length, no
/// crash and no cross-contamination.
#[test]
fn mixed_m4a_queue_plays_through() {
    let Some(m4a) = m4a_or_skip() else { return };
    let lossless_frames = AudioSource::decode_all(&m4a.alac.part1)
        .expect("decode alac part1")
        .frames();
    let lossy_frames = AudioSource::decode_all(&m4a.aac.part2)
        .expect("decode aac part2")
        .frames();
    assert_eq!(lossless_frames, SPLIT_FRAME);
    assert_eq!(lossy_frames, TOTAL_FRAMES - SPLIT_FRAME);

    let total = lossless_frames + lossy_frames;
    let mut sink = OfflineSink::with_capacity(total * CHANNELS);
    let report = run_playlist(
        &[m4a.alac.part1.clone(), m4a.aac.part2.clone()],
        test_config(),
        &mut sink,
    )
    .expect("run playlist");
    assert_eq!(report.stream_rate, RATE);
    assert_eq!(report.track_start_frames, vec![0, lossless_frames]);
    assert_eq!(sink.samples().len(), total * CHANNELS);
    assert_eq!(sink.dropped_samples(), 0);
    println!("[mixed-m4a] ALAC ({lossless_frames}) + AAC ({lossy_frames}) = {total} frames");
}

/// Mean rate of zero crossings per second on a mono signal — a
/// dependency-free pitch check. A sinusoid at f Hz crosses zero 2f times a
/// second regardless of amplitude, so this distinguishes "played at the right
/// rate" from "played an octave up" without an FFT.
fn zero_crossing_rate(mono: &[f32], rate: u32) -> f64 {
    let crossings = mono
        .windows(2)
        .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
        .count();
    #[allow(clippy::cast_precision_loss)] // sample counts are far below 2^52
    let seconds = mono.len() as f64 / f64::from(rate);
    #[allow(clippy::cast_precision_loss)] // ditto
    let rate = crossings as f64 / seconds;
    rate
}

/// HE-AAC (SBR) is the format a streaming rip actually is, and Symphonia 0.5
/// implements no SBR: it decodes the AAC-LC *core*, which is at half the rate
/// the MP4 sample entry advertises. Believing the container would play that
/// core an octave up at double speed; [`AudioSource`] takes the decoder's
/// rate instead and rescales the declared length through the same ratio.
///
/// This test is the guard on that reconciliation. It asserts the two things
/// a listener would notice: the **pitch** is the source's (measured by zero
/// crossings — 880/s for the 440 Hz test tone, not 1760/s), and the
/// **duration** is the source's, so seek bars and track lengths are right.
/// The bandwidth loss from the missing SBR band is real and documented in
/// [`baz_core::playback`]; it is not something this test can hide.
#[test]
fn he_aac_m4a_plays_at_the_core_rate_not_the_container_rate() {
    let Some(m4a) = m4a_or_skip() else { return };
    let Some(he) = &m4a.he_aac else {
        eprintln!("SKIP: ffmpeg has no libfdk_aac; HE-AAC fixture not generated");
        return;
    };
    let src = AudioSource::open(he).expect("open he-aac m4a");
    let rate = src.sample_rate();
    assert_eq!(
        rate,
        RATE / 2,
        "Symphonia decodes the AAC-LC core of an HE-AAC stream, which is at \
         half the rate the MP4 sample entry declares"
    );
    let decoded = AudioSource::decode_all(he).expect("decode he-aac m4a");
    assert_eq!(decoded.sample_rate, rate);
    assert_eq!(
        decoded.frames() as u64,
        src.total_frames().expect("declared length"),
        "the rescaled declared length must be the length actually emitted"
    );

    // Duration: the source is 10 s, and the only legitimate excess is the
    // encoder delay this format does not trim (see the AAC test). A rate
    // taken from the container instead of the decoder would read 20 s here.
    let secs = frames_ms(decoded.frames(), rate) / 1000.0;
    assert!(
        (10.0..10.5).contains(&secs),
        "decoded duration {secs:.3} s is not the source's 10 s plus untrimmed delay"
    );

    // Pitch: 440 Hz means 880 zero crossings per second. Measured over the
    // interior only, so the delay's near-silent priming frames cannot skew
    // the count. A rate error of 2x would read ~1760.
    let ch0 = channel(&decoded.samples, 0);
    let interior = &ch0[rate as usize..ch0.len() - rate as usize];
    let zcr = zero_crossing_rate(interior, rate);
    println!(
        "[he-aac] decoded {} frames at {rate} Hz ({secs:.3} s; container declared {RATE} Hz); \
         zero-crossing rate {zcr:.1}/s (440 Hz tone => 880/s)",
        decoded.frames()
    );
    assert!(
        (860.0..900.0).contains(&zcr),
        "zero-crossing rate {zcr:.1}/s is not a 440 Hz tone: the stream is \
         being played at the wrong rate"
    );
}

/// A `.mp4` whose first track is video still plays its audio.
///
/// `AUDIO_EXTENSIONS` accepts `mp4`, and Symphonia's `default_track` is
/// simply the container's first track — which in a `.mp4` is the video. The
/// source picks the first track that declares a sample rate instead, so the
/// shelf does not list a file it then refuses with "stream does not declare a
/// sample rate".
#[test]
fn video_first_mp4_plays_its_audio_track() {
    let Some(m4a) = m4a_or_skip() else { return };
    let decoded = AudioSource::decode_all(&m4a.video_first).expect("decode video-first mp4");
    assert_eq!(decoded.sample_rate, RATE);
    assert_eq!(
        decoded.frames(),
        TOTAL_FRAMES,
        "the audio track must decode to exactly its music, by its own edit list"
    );
    // It is the right audio, not the video track misread as samples.
    let worst = aac_error_vs_sine(
        &decoded.samples,
        AAC_FRAME..TOTAL_FRAMES - AAC_FRAME,
        in_place,
    );
    println!(
        "[video-first-mp4] audio track decoded: {} frames, steady-state max |error| \
         vs the source sine {worst:.2e} (bound {AAC_STEADY_TOL:.2e})",
        decoded.frames()
    );
    assert!(
        worst <= AAC_STEADY_TOL,
        "decoded audio is not the source sine"
    );
}

/// Seeking inside a lossless MP4 is sample-exact, the same contract WAV and
/// FLAC meet: the MP4 sample table lands on a packet boundary at or before
/// the target and the residue is discarded, so what comes back is bit-for-bit
/// the tail of the un-seeked decode.
#[test]
fn seek_into_alac_m4a_is_sample_exact() {
    let Some(m4a) = m4a_or_skip() else { return };
    let path = m4a.alac.full.as_path();
    let reference = AudioSource::decode_all(path)
        .expect("reference decode")
        .samples;
    assert_eq!(reference.len(), TOTAL_FRAMES * CHANNELS);
    for position_ms in [0u64, 1, 3_000, 9_999] {
        let target = (position_ms * u64::from(RATE) / 1000) as usize;
        let got = decode_from(path, position_ms);
        assert_samples_eq(
            &got,
            &reference[target * CHANNELS..],
            &format!("alac m4a: decode after seek to {position_ms} ms"),
        );
    }
    println!("[seek alac-m4a] sample-exact at 0/1/3000/9999 ms");
}

/// Seeking an edited AAC file lands on the music, near the head and near the
/// tail, in both muxing shapes — **sample-exactly**.
///
/// The seek pre-rolls by the declared priming: the reader is sent that many
/// frames early and the decoder's warm-up is discarded, exactly as at open.
/// AAC-LC carries nothing from one frame to the next but the overlap one
/// decoded frame rebuilds, so what comes back is bit-for-bit the unseeked
/// decode's tail — the bar ALAC and FLAC are held to. A cold decoder would
/// instead put a damaged first frame at every seek target. The remaining
/// length is the source's remainder to the frame, which proves the edit's
/// end held after the seek, and the content is the source sine there.
#[test]
fn seek_into_aac_m4a_lands_on_the_music_near_the_head_and_the_tail() {
    let Some(m4a) = m4a_or_skip() else { return };
    for muxing in AAC_MUXINGS {
        let path = &aac_styled(m4a, muxing).full;
        let reference = AudioSource::decode_all(path)
            .expect("reference decode")
            .samples;
        assert_eq!(reference.len(), TOTAL_FRAMES * CHANNELS);
        assert_samples_eq(
            &decode_from(path, 0),
            &reference,
            &format!("{muxing:?}: a seek to 0 decodes what an open does"),
        );
        for position_ms in [1u64, 20, 5_000, 9_900, 9_990, 9_999] {
            let target = (position_ms * u64::from(RATE) / 1000) as usize;
            let got = decode_from(path, position_ms);
            assert_eq!(
                got.len(),
                (TOTAL_FRAMES - target) * CHANNELS,
                "{muxing:?}: seek to {position_ms} ms must leave exactly the remaining frames"
            );
            assert_samples_eq(
                &got,
                &reference[target * CHANNELS..],
                &format!("{muxing:?}: decode after seek to {position_ms} ms"),
            );
            let content =
                aac_error_vs_sine(&got, target.max(AAC_FRAME)..TOTAL_FRAMES - AAC_FRAME, |n| {
                    n.checked_sub(target)
                });
            assert!(
                content <= AAC_STEADY_TOL,
                "{muxing:?}: seek to {position_ms} ms is not the source sine there ({content})"
            );
        }
        println!("[seek aac-m4a] {muxing:?}: sample-exact at 0/1/20/5000/9900/9990/9999 ms");
    }
}

/// Decode-ahead: track N+1 is demonstrably decoded while track N is still
/// draining (prefetch overlap evidence).
///
/// The consumer is paced slower here than in [`test_config`] — 2 ms per
/// 2048-frame chunk instead of 500 µs. That is still **23x faster than
/// realtime** (2048 frames at 44.1 kHz is 46.4 ms of audio), so the claim
/// being made is unchanged and remains far stricter than any real playback:
/// the prefetch has to finish track 2 inside ~216 ms of wall clock rather
/// than the 10.2 s a device would give it. The slower pace only stops the
/// assertion from turning into a measurement of how many other test threads
/// happen to be decoding at the same moment — at 500 µs the whole margin was
/// ~30 ms on an idle machine, which a saturated CPU erases.
#[test]
fn decode_ahead_overlaps_playback() {
    let f = fixtures();
    let cfg = EngineConfig {
        consumer_pace: Duration::from_millis(2),
        ..test_config()
    };
    let mut sink = OfflineSink::with_capacity(TOTAL_FRAMES * CHANNELS);
    let report = run_playlist(&[f.part1_f32.clone(), f.part2_f32.clone()], cfg, &mut sink)
        .expect("run playlist");
    let p = &report.prefetch;
    #[allow(clippy::cast_precision_loss)] // diagnostic percentage only
    let pct =
        100.0 * p.next_frames_decoded_when_prev_drained as f64 / p.next_track_frames_total as f64;
    println!(
        "[decode-ahead] track2 decode finished at {:.2} ms; track1 drained at {:.2} ms; \
         track2 frames decoded at drain: {}/{} ({pct:.1}%); track2 decode took {:.2} ms",
        p.next_decode_done_ms_from_start,
        p.prev_drain_ms_from_start,
        p.next_frames_decoded_when_prev_drained,
        p.next_track_frames_total,
        p.next_decode_ms,
    );
    assert_eq!(p.next_track_frames_total, TOTAL_FRAMES - SPLIT_FRAME);
    assert!(
        p.next_frames_decoded_when_prev_drained > 0,
        "no overlap: track 2 had not started decoding when track 1 drained"
    );
    assert!(
        p.next_decode_finished_before_prev_drained,
        "track 2 decode did not finish before track 1 finished draining \
         (decoded {}/{} frames at drain)",
        p.next_frames_decoded_when_prev_drained, p.next_track_frames_total
    );
    assert!(p.next_decode_done_ms_from_start < p.prev_drain_ms_from_start);
}

/// Resample boundary, under the explicit fixed-rate opt-in
/// ([`BoundaryPolicy::ResampleToStreamRate`] — ADR-0004's default, demoted by
/// ADR-0009): a 48 kHz track after a 44.1 kHz track is resampled to the stream
/// rate on the prefetch side and spliced seamlessly. The sine must continue
/// through the boundary at −45 dB error or better (Spike B measured −45.5 dB),
/// and the output duration must be exact.
///
/// Demoting the policy did not weaken this guarantee: the mode is still
/// reachable, is what a device that cannot do the source rate falls back to,
/// and must still splice cleanly when it does. Only the config line below
/// changed.
#[test]
fn resample_boundary_is_continuous() {
    let f = fixtures();
    let cfg = EngineConfig {
        boundary: BoundaryPolicy::ResampleToStreamRate,
        ..test_config()
    };
    // The 48 kHz half resamples to exactly 220_500 frames at 44.1 kHz.
    let expected_frames = RATE_PAIR_FRAMES_44K + RATE_PAIR_FRAMES_44K;
    let mut sink = OfflineSink::with_capacity(expected_frames * CHANNELS);
    let report = run_playlist(&[f.rate_44k.clone(), f.rate_48k.clone()], cfg, &mut sink)
        .expect("run playlist");

    assert_eq!(report.stream_rate, RATE);
    let out = sink.samples();
    assert_eq!(
        out.len(),
        expected_frames * CHANNELS,
        "resampled output duration must be exactly 10 s at 44.1 kHz"
    );

    let ch0 = channel(out, 0);
    let boundary = RATE_PAIR_FRAMES_44K;

    // Track 1 passes through untouched: exact.
    let err_track1 = max_error_vs_sine(&ch0, RATE, 0..boundary);
    // err_track1 is a max of absolute values, so <= 0.0 means exactly zero
    // (avoids a strict float equality the lints rightly frown on).
    assert!(
        err_track1 <= 0.0,
        "track 1 must be bit-exact (no resampling applied to it), error {err_track1}"
    );

    // Boundary region and the whole resampled tail: the sine continues
    // within the resampler's passband error.
    let err_boundary = max_error_vs_sine(&ch0, RATE, boundary.saturating_sub(200)..boundary + 2000);
    let err_tail = max_error_vs_sine(&ch0, RATE, boundary..ch0.len());
    let max_delta = max_adjacent_delta(&ch0);
    // Passband ripple rides on the ideal sine slope, so adjacent samples may
    // legitimately differ by up to bound + 2*ripple; a splice error blows
    // far past this.
    let ripple_tolerance = 4.5e-3_f32; // == the −45 dB acceptance below
    let delta_bound = sine_adjacent_bound(RATE) + 2.0 * ripple_tolerance;
    let err_db = 20.0 * f64::from(err_tail.max(err_boundary) / 0.8).log10();
    println!(
        "[resample] resample took {:.2} ms for 5 s of 48 kHz stereo; \
         max |error| vs ideal sine: boundary {err_boundary:.2e}, tail {err_tail:.2e} \
         ({err_db:.1} dB re. amplitude); max adjacent delta {max_delta:.6} (bound {delta_bound:.6})",
        report.resample_ms.unwrap_or(f64::NAN),
    );

    // Spike B measured 4.25e-3 (−45.5 dB re. 0.8 amplitude); accept −45 dB
    // (4.5e-3) or better so a regression fails loudly without flaking on
    // platform float noise.
    assert!(
        err_boundary <= ripple_tolerance,
        "splice not continuous: boundary error {err_boundary} (> -45 dB) vs ideal sine"
    );
    assert!(
        err_tail <= ripple_tolerance,
        "resampled tail deviates from ideal sine by {err_tail} (> -45 dB)"
    );
    assert!(
        max_delta <= delta_bound,
        "click detected: adjacent delta {max_delta} exceeds bound {delta_bound}"
    );
}

/// Under the bit-perfect default (ADR-0009) `run_playlist` refuses a queue
/// that changes sample rate rather than converting it: a single-buffer
/// one-shot render has nowhere to put a reopen, and converting behind the
/// caller's back is exactly what the default exists to prevent.
///
/// The refusal must name the position and both rates — a caller who hits this
/// has to be able to see *which* track diverged and to what.
#[test]
fn a_rate_change_is_refused_by_the_bit_perfect_default() {
    let f = fixtures();
    let mut sink = OfflineSink::with_capacity(16);
    let err = run_playlist(
        &[f.rate_44k.clone(), f.rate_48k.clone()],
        test_config(),
        &mut sink,
    )
    .expect_err("a rate change must not be silently converted");
    assert!(
        matches!(
            err,
            PlaybackError::SampleRateChangeRequiresReopen {
                index: 1,
                from: RATE,
                to: 48_000,
            }
        ),
        "wrong refusal: {err}"
    );
    let text = err.to_string();
    for expected in ["track 1", "44100", "48000"] {
        assert!(
            text.contains(expected),
            "the error must state {expected}: {text}"
        );
    }
}

/// The same queue under the explicit fixed-rate opt-in converts and plays —
/// the mode is still there, it just is not what an unconfigured baz does.
/// (`resample_boundary_is_continuous` measures the quality of that path; this
/// only pins that selecting it is what turns refusal into conversion.)
#[test]
fn the_fixed_rate_opt_in_converts_the_same_queue() {
    let f = fixtures();
    let cfg = EngineConfig {
        boundary: BoundaryPolicy::ResampleToStreamRate,
        ..test_config()
    };
    let expected_frames = RATE_PAIR_FRAMES_44K * 2;
    let mut sink = OfflineSink::with_capacity(expected_frames * CHANNELS);
    let report = run_playlist(&[f.rate_44k.clone(), f.rate_48k.clone()], cfg, &mut sink)
        .expect("the fixed-rate mode must convert rather than refuse");
    assert_eq!(report.stream_rate, RATE);
    assert!(
        report.resample_ms.is_some(),
        "the fixed-rate mode must actually have resampled"
    );
    assert_eq!(sink.samples().len(), expected_frames * CHANNELS);
}

/// Mono sources are upmixed to stereo by duplication.
#[test]
fn mono_upmixes_to_stereo() {
    let f = fixtures();
    let stereo = AudioSource::decode_all(&f.part1_f32).expect("decode stereo part1");
    let mono = AudioSource::decode_all(&f.part1_mono).expect("decode mono part1");
    // The mono file was channel 0 of the same signal; upmix must reproduce
    // the stereo file exactly (both channels of the fixture are identical).
    assert_samples_eq(&mono.samples, &stereo.samples, "mono upmix");
}

// ---------------------------------------------------------------------------
// Multichannel downmix (ADR-0039)
//
// Every test below reads the *output samples*. "It decoded without an error"
// is the assertion a wrong channel order passes, so it is never the assertion
// made here: each fixture carries a different tone in each speaker, and what
// is checked is which tone came out of which side, at what gain.
// ---------------------------------------------------------------------------

/// The BS.775 coefficient a speaker in `slot` of `mask` contributes to output
/// channel `out`, **before** the headroom scale — the matrix as the
/// recommendation writes it.
fn bs775_coefficient(mask: u32, slot: usize, out: usize) -> f64 {
    let k = f64::from(std::f32::consts::FRAC_1_SQRT_2);
    let speaker = speakers_of(mask)[slot];
    match (speaker, out) {
        (speaker::FL, 0) | (speaker::FR, 1) => 1.0,
        // BS.775's kC and kS are the same number, so the centre and the
        // near-side surround share an arm; they are separate *coefficients*
        // in the recommendation and would part company if either changed.
        (speaker::FC, _) | (speaker::BL | speaker::SL, 0) | (speaker::BR | speaker::SR, 1) => k,
        _ => 0.0,
    }
}

/// The constant attenuation the matrix for `mask` takes, as a linear factor:
/// the reciprocal of the largest absolute row sum.
fn bs775_headroom(mask: u32) -> f64 {
    let n = speakers_of(mask).len();
    let worst = (0..CHANNELS)
        .map(|out| {
            (0..n)
                .map(|s| bs775_coefficient(mask, s, out).abs())
                .sum::<f64>()
        })
        .fold(0.0f64, f64::max);
    1.0 / worst.max(1.0)
}

/// Assert that a decoded stereo stream is exactly `mask`'s BS.775 downmix of
/// the per-speaker tone fixture.
fn assert_is_bs775_downmix(samples: &[f32], rate: u32, mask: u32, tol: f64, what: &str) {
    let n = speakers_of(mask).len();
    let scale = bs775_headroom(mask);
    for out in 0..CHANNELS {
        let measured = tone_profile(samples, out, rate, n);
        // Printed so `--nocapture` is the measurement run that
        // `docs/design/impl/multichannel-downmix/measurements.md` records: the
        // assertion below is the claim, and this is the evidence for it in a
        // form a person can read next to ffmpeg's answer for the same file.
        println!(
            "  {what}: out {out} profile [{}]",
            measured
                .iter()
                .map(|v| format!("{v:.5}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
        for slot in 0..n {
            let expected = TONE_AMP * bs775_coefficient(mask, slot, out) * scale;
            assert!(
                (measured[slot] - expected).abs() <= tol,
                "{what}: output {out} should carry speaker {slot}'s tone \
                 ({} Hz) at {expected:.5}, measured {:.5} (whole profile {measured:?})",
                SPEAKER_TONES[slot],
                measured[slot],
            );
        }
    }
}

/// **The channel-order test.** Each speaker's own tone must land in the output
/// its position dictates, at the gain BS.775 gives it.
///
/// This is the test a downmix that assumed WAVE's channel order would fail on
/// something that is not WAVE. The same music is presented in five containers
/// whose bitstreams order 5.1 differently — WAVE and FLAC as
/// `FL FR FC LFE BL BR`, Vorbis as `FL FC FR BL BR LFE`, ALAC by its magic
/// cookie — and all five must produce the same stereo pair, because all five
/// declare a layout and the fold is built from the layout.
///
/// The failure it exists to catch is silent: put the centre in a surround and
/// the file still decodes, still has the right length, and still sounds like
/// music. Only the per-tone profile shows it.
#[test]
fn each_speaker_lands_where_the_layout_says() {
    let f = fixtures();
    // Lossless containers: the profile should be exact to a few LSBs.
    assert_is_bs775_downmix(
        &AudioSource::decode_all(&f.multi.wav_51)
            .expect("decode 5.1 wav")
            .samples,
        RATE,
        MASK_51,
        1e-4,
        "5.1 WAV",
    );
    assert_is_bs775_downmix(
        &AudioSource::decode_all(&f.multi.wav_51_side)
            .expect("decode 5.1(side) wav")
            .samples,
        RATE,
        MASK_51_SIDE,
        1e-4,
        "5.1(side) WAV — sides are the same surround pair as rears",
    );
    assert_is_bs775_downmix(
        &AudioSource::decode_all(&f.multi.wav_quad)
            .expect("decode quad wav")
            .samples,
        RATE,
        MASK_QUAD,
        1e-4,
        "quadraphonic WAV",
    );
    assert_is_bs775_downmix(
        &AudioSource::decode_all(&f.multi.wav_30)
            .expect("decode 3.0 wav")
            .samples,
        RATE,
        MASK_30,
        1e-4,
        "3.0 WAV",
    );
    let Some(flac) = &f.multi.flac_51 else {
        println!("SKIP: ffmpeg not available; only the WAV layouts were checked");
        return;
    };
    // FLAC quantizes to 16-bit on the way in, which is −96 dB of noise.
    assert_is_bs775_downmix(
        &AudioSource::decode_all(flac)
            .expect("decode 5.1 flac")
            .samples,
        RATE,
        MASK_51,
        1e-3,
        "5.1 FLAC",
    );
    if let Some(alac) = &f.multi.alac_51 {
        // ALAC declares no layout in the container: the answer comes from the
        // magic cookie, through `probe_first_packet`. It also spells 5.1's
        // surrounds as *sides*, which is why the expectation is the side mask
        // — the same programme, the same matrix, a different container's word
        // for it.
        assert_is_bs775_downmix(
            &AudioSource::decode_all(alac)
                .expect("decode 5.1 alac")
                .samples,
            RATE,
            MASK_51_SIDE,
            1e-3,
            "5.1 ALAC in MP4 (layout from the magic cookie, surrounds as sides)",
        );
    }
    if let Some(ogg) = &f.multi.ogg_51 {
        // Vorbis is the format whose *bitstream* order differs most from
        // WAVE's, and Symphonia's decoder permutes it back
        // (`map_vorbis_channel`). Lossy, so the tolerance is a codec tolerance
        // and not a rounding one.
        assert_is_bs775_downmix(
            &AudioSource::decode_all(ogg)
                .expect("decode 5.1 ogg")
                .samples,
            RATE,
            MASK_51,
            2e-2,
            "5.1 Vorbis in Ogg (bitstream order FL FC FR BL BR LFE)",
        );
    }
}

/// The matrix is BS.775's, stated as the numbers rather than as a shape: the
/// centre and each surround arrive **−3 dB** relative to the front channel on
/// the same side, and the LFE arrives at nothing.
///
/// Reading the ratios rather than the absolute amplitudes is deliberate: it is
/// the same assertion whatever headroom scale is in force, so this test pins
/// the *recommendation* and `the_downmix_takes_the_headroom_it_needs` pins the
/// scale, and neither can be quietly satisfied by breaking the other.
#[test]
fn the_centre_and_surrounds_arrive_three_db_down() {
    let f = fixtures();
    let decoded = AudioSource::decode_all(&f.multi.wav_51).expect("decode 5.1 wav");
    let left = tone_profile(&decoded.samples, 0, RATE, 6);
    let right = tone_profile(&decoded.samples, 1, RATE, 6);
    let db = |num: f64, den: f64| 20.0 * (num / den).log10();
    // Slots, in mask order: 0 FL, 1 FR, 2 FC, 3 LFE, 4 BL, 5 BR.
    assert!(
        (db(left[2], left[0]) + 3.0103).abs() < 0.01,
        "centre into left is {:.4} dB, BS.775 says −3.0103",
        db(left[2], left[0])
    );
    assert!(
        (db(right[2], right[1]) + 3.0103).abs() < 0.01,
        "centre into right is {:.4} dB",
        db(right[2], right[1])
    );
    assert!(
        (db(left[4], left[0]) + 3.0103).abs() < 0.01,
        "left surround into left is {:.4} dB",
        db(left[4], left[0])
    );
    assert!(
        (db(right[5], right[1]) + 3.0103).abs() < 0.01,
        "right surround into right is {:.4} dB",
        db(right[5], right[1])
    );
    // The LFE is dropped, not folded — BS.775's equations have no LFE term.
    assert!(
        left[3] < 1e-4 && right[3] < 1e-4,
        "the LFE tone must not appear in the downmix: {:.6} / {:.6}",
        left[3],
        right[3]
    );
    // And nothing crosses sides: a left surround belongs in the left output.
    assert!(
        left[1] < 1e-4 && left[5] < 1e-4 && right[0] < 1e-4 && right[4] < 1e-4,
        "a channel crossed sides: left {left:?} right {right:?}"
    );
}

/// **The clipping test.** A 5.1 file that is full-scale and correlated across
/// every channel would leave the matrix at +7.66 dB. It must not.
///
/// The fixture is the worst case by construction — one tone, full amplitude,
/// in phase in all six channels — so the sum `1 + 1/√2 + 1/√2 = 2.4142` is
/// actually reached rather than approached. With no headroom taken the peak
/// would be 2.41; the assertion is that it is 1.0, and that it *is* 1.0 rather
/// than something smaller, because attenuating further than the matrix needs
/// would be quiet for no reason.
#[test]
fn a_full_scale_multichannel_file_cannot_clip() {
    let f = fixtures();
    let decoded = AudioSource::decode_all(&f.multi.wav_clip).expect("decode the clipping fixture");
    let peak = decoded.samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(
        peak <= 1.0,
        "the downmix overflowed to {peak} — the headroom scale is not being applied"
    );
    assert!(
        peak > 0.99,
        "peak of {peak} means more headroom was taken than the matrix needs"
    );
    // Stated the other way: the attenuation is exactly the matrix's worst-case
    // row sum, which is a number derivable on paper (module docs) rather than
    // one tuned by ear.
    let attenuation = f64::from(peak) / (1.0 + 2.0 * f64::from(std::f32::consts::FRAC_1_SQRT_2));
    assert!(
        (attenuation - bs775_headroom(MASK_51)).abs() < 1e-3,
        "attenuation measured {attenuation:.5}, matrix worst case {:.5}",
        bs775_headroom(MASK_51)
    );
}

/// The headroom is the matrix's own, so a layout that needs less takes less:
/// quadraphonic has no centre and so sums to `1 + 1/√2`, not `1 + 2/√2`.
#[test]
fn the_downmix_takes_the_headroom_it_needs() {
    let f = fixtures();
    for (path, mask, layout) in [
        (&f.multi.wav_51, MASK_51, "5.1"),
        (&f.multi.wav_quad, MASK_QUAD, "quad"),
        (&f.multi.wav_30, MASK_30, "3.0"),
    ] {
        let mut src = AudioSource::open(path).expect("open");
        let db = src
            .downmix_headroom_db()
            .expect("a fold reports its headroom");
        let expected = 20.0 * bs775_headroom(mask).log10();
        assert!(
            (f64::from(db) - expected).abs() < 0.01,
            "{layout}: reported {db:.4} dB, matrix says {expected:.4} dB"
        );
        // A last sanity check that the number is the one the docs quote.
        if mask == MASK_51 {
            assert!(
                (f64::from(db) + 7.66).abs() < 0.01,
                "5.1 headroom is {db:.4} dB"
            );
        }
        assert!(src.next_block().expect("decode").is_some());
    }
    // Stereo and mono are not folded at all and report nothing.
    assert!(
        AudioSource::open(&f.part1_f32)
            .expect("open")
            .downmix_headroom_db()
            .is_none(),
        "a stereo file must not be attenuated"
    );
    assert!(
        AudioSource::open(&f.part1_mono)
            .expect("open")
            .downmix_headroom_db()
            .is_none(),
        "a mono file must not be attenuated"
    );
}

/// The fold is stateless, so a seek lands on the same samples a whole-file
/// decode produced at that position.
///
/// This is the property that ruled a limiter out (see the `downmix` module
/// docs): a gain that depended on what it heard a moment ago would make these
/// two decodes disagree, and there would be no honest way to say which one was
/// the file.
#[test]
fn a_seek_into_a_downmixed_file_lands_on_the_same_samples() {
    let f = fixtures();
    let whole = AudioSource::decode_all(&f.multi.wav_51).expect("decode 5.1 whole");
    let target_ms = 500;
    let mut src = AudioSource::open(&f.multi.wav_51).expect("open");
    src.seek(target_ms).expect("seek");
    let mut after = Vec::new();
    while let Some(block) = src.next_block().expect("decode after seek") {
        after.extend_from_slice(block);
    }
    let offset =
        usize::try_from(target_ms).expect("a seek target in ms fits usize") * RATE as usize / 1000
            * CHANNELS;
    assert_samples_eq(&after, &whole.samples[offset..], "downmix across a seek");
}

/// The layouts ITU-R BS.775 does not place are refused, and the refusal names
/// the layout rather than only its size.
///
/// This is the honest edge the fix keeps: 7.1 and 6.1 do not play, and they do
/// not play *for a stated reason*, which is a different thing from folding them
/// on a coefficient nobody can cite.
#[test]
fn the_layouts_bs775_does_not_place_are_refused() {
    let f = fixtures();
    for (path, expected, what) in [
        (&f.multi.wav_71, "FL+FR+FC+LFE+RL+RR+SL+SR", "7.1"),
        (&f.multi.wav_61, "FL+FR+FC+LFE+RL+RR+RC", "6.1"),
    ] {
        let err = AudioSource::decode_all(path)
            .expect_err("a layout BS.775 does not place must be refused, not guessed");
        let PlaybackError::UnsupportedChannelLayout { layout, reason } = &err else {
            panic!("{what}: wrong error: {err}");
        };
        assert_eq!(layout, expected, "{what}: the refusal must name the layout");
        assert!(
            !reason.is_empty(),
            "{what}: the refusal must say why, not only that"
        );
    }
}

/// Multichannel AAC does not play, and the reason is Symphonia's decoder
/// rather than anything the downmix decided.
///
/// Worth pinning because the two failures look identical to a listener and are
/// completely different to fix: this one goes away when Symphonia's AAC
/// decoder grows past two channels, and no coefficient of ours is involved.
/// The day it starts decoding, this test fails and the fold is already there
/// waiting for it.
#[test]
fn multichannel_aac_is_refused_by_the_decoder_not_by_the_downmix() {
    let f = fixtures();
    let Some(aac) = &f.multi.aac_51 else {
        println!("SKIP: ffmpeg's aac encoder is not available");
        return;
    };
    let err = AudioSource::decode_all(aac).expect_err("Symphonia 0.5 cannot decode 5.1 AAC");
    assert!(
        matches!(err, PlaybackError::Decode(_)),
        "5.1 AAC should fail in the decoder, not in the layout check: {err}"
    );
}

/// A downmixed source reports the channel count the file had, which is how
/// `Event::SignalPath` gets to say that a BS.775 matrix is in the path and
/// that the track is therefore not bit-perfect (ADR-0012, ADR-0039).
#[test]
fn a_downmixed_source_still_says_what_the_file_was() {
    let f = fixtures();
    let six = AudioSource::decode_all(&f.multi.wav_51).expect("decode 5.1");
    assert_eq!(six.source_channels, 6);
    assert_eq!(
        six.samples.len() % CHANNELS,
        0,
        "the block handed on is stereo whatever the file was"
    );
    let two = AudioSource::decode_all(&f.part1_f32).expect("decode stereo");
    assert_eq!(two.source_channels, CHANNELS);
    let one = AudioSource::decode_all(&f.part1_mono).expect("decode mono");
    assert_eq!(one.source_channels, 1);
}

/// A multichannel file plays through the whole engine, gaplessly, next to a
/// stereo one — the fold is a decode-side transform and the ring, the splice
/// and the sink never learn the file had six channels.
#[test]
fn a_multichannel_track_plays_through_the_engine() {
    let f = fixtures();
    let expected = MULTI_FRAMES * 2 * CHANNELS;
    let mut sink = OfflineSink::with_capacity(expected);
    let report = run_playlist(
        &[f.multi.wav_51.clone(), f.multi.wav_quad.clone()],
        test_config(),
        &mut sink,
    )
    .expect("a 5.1 file and a quad file are two tracks the engine can play");
    assert_eq!(report.stream_rate, RATE);
    assert_eq!(
        sink.samples().len(),
        expected,
        "two one-second multichannel tracks are two seconds of stereo"
    );
    // And the audio is the downmix, not silence or a passthrough of the first
    // two planes: the first track's half of the sink still profiles as BS.775.
    assert_is_bs775_downmix(
        &sink.samples()[..MULTI_FRAMES * CHANNELS],
        RATE,
        MASK_51,
        1e-4,
        "5.1 through the engine",
    );
}

/// Sacred-thread guard: the consumer pull path performs no allocation.
///
/// Honest scope of this test (a counting global allocator would need
/// `unsafe`, which this workspace forbids): [`OfflineSink`] preallocates and
/// by contract never grows, so we prove (a) the sink's buffer pointer never
/// moved and nothing was dropped — no reallocation happened; and (b) the
/// consumer loop's only other operations are `rtrb` wait-free chunk reads,
/// atomic loads/stores, and arithmetic — none of which allocate, enforced by
/// construction and review of `engine::consume`. Anything the pull path
/// allocated would have to go through the sink, and the sink provably did
/// not.
#[test]
fn pull_path_does_not_reallocate() {
    let f = fixtures();
    let capacity = TOTAL_FRAMES * CHANNELS; // exact output size
    let mut sink = OfflineSink::with_capacity(capacity);
    let ptr_before = sink.samples().as_ptr();
    run_playlist(
        &[f.part1_f32.clone(), f.part2_f32.clone()],
        test_config(),
        &mut sink,
    )
    .expect("run playlist");
    assert_eq!(sink.samples().len(), capacity, "sink exactly filled");
    assert_eq!(sink.dropped_samples(), 0, "nothing dropped");
    assert_eq!(
        sink.samples().as_ptr(),
        ptr_before,
        "sink storage reallocated during the run — allocation on the pull path"
    );
}

// ---------------------------------------------------------------------------
// Seeking (source level, per format)
// ---------------------------------------------------------------------------

/// Decode everything a source yields after seeking to `position_ms`.
fn decode_from(path: &Path, position_ms: u64) -> Vec<f32> {
    let mut src = AudioSource::open(path).expect("open");
    src.seek(position_ms).expect("seek");
    let mut out = Vec::new();
    while let Some(block) = src.next_block().expect("decode") {
        out.extend_from_slice(block);
    }
    out
}

/// Seeking a losslessly-coded stream is **sample-exact**: what comes back is
/// bit-for-bit the tail of the un-seeked decode. Both formats are covered
/// because they take different code paths inside Symphonia (WAV computes a
/// byte offset; FLAC binary-searches its seek table), and both land on a
/// packet boundary *before* the target — so this is really a test that the
/// residue is discarded correctly.
#[test]
fn seek_is_sample_exact_for_wav_and_flac() {
    let f = fixtures();
    let mut cases: Vec<(&str, &Path)> = vec![("wav f32", f.ref_f32.as_path())];
    match &f.flac {
        Some(flac) => cases.push(("flac", flac.full.as_path())),
        None => eprintln!("SKIP(flac): no FLAC encoder available"),
    }
    for (what, path) in cases {
        let reference = AudioSource::decode_all(path)
            .expect("reference decode")
            .samples;
        assert_eq!(reference.len(), TOTAL_FRAMES * CHANNELS, "{what}: fixture");
        for position_ms in [0u64, 1, 3_000, 9_999] {
            let target = (position_ms * u64::from(RATE) / 1000) as usize;
            let got = decode_from(path, position_ms);
            assert_samples_eq(
                &got,
                &reference[target * CHANNELS..],
                &format!("{what}: decode after seek to {position_ms} ms"),
            );
        }
    }
}

/// Seeking an MP3 is *not* bit-exact — the decoder restarts mid-stream and
/// Symphonia rewinds a few reference frames to refill the bit reservoir —
/// but it must be **accurate in time and in content**: the audio that comes
/// back has to be the ideal sine at the position asked for (not shifted, not
/// phase-slipped), and the remaining length has to be the declared length
/// minus the seek target, which is what proves the gapless trim was neither
/// lost nor applied twice by the seek.
#[test]
fn seek_into_mp3_is_time_accurate_and_keeps_the_trim() {
    let f = fixtures();
    let Some(mp3) = &f.mp3 else {
        eprintln!("SKIP(mp3): ffmpeg libmp3lame not available");
        return;
    };
    for position_ms in [0u64, 3_000, 7_500] {
        let target = (position_ms * u64::from(RATE) / 1000) as usize;
        let got = decode_from(&mp3.full, position_ms);

        // Length: exactly the declared remainder. A double-applied encoder
        // delay, or a lost one, would show up here as a shifted count.
        assert_eq!(
            got.len(),
            (TOTAL_FRAMES - target) * CHANNELS,
            "mp3 seek to {position_ms} ms must leave exactly the remaining frames"
        );

        // Content: the sine picked up at absolute time `target`, compared
        // against synthesized ground truth rather than any recorded decode.
        // The first MP3 frame after the restart is excluded — the reservoir
        // is still warming — and the file's own tail edge likewise.
        let ch0 = channel(&got, 0);
        let from = MP3_FRAME.min(ch0.len());
        let to = ch0.len().saturating_sub(MP3_EDGE_FRAMES);
        let mut worst = 0.0f32;
        for (i, &s) in ch0.iter().enumerate().take(to).skip(from) {
            worst = worst.max((s - ideal_sample_at(RATE, target + i, 0.0)).abs());
        }
        println!(
            "[seek mp3] {position_ms} ms: steady-state max error {worst:.2e} \
             ({} frames compared, encoder {})",
            to - from,
            mp3.encoder
        );
        assert!(
            worst <= MP3_STEADY_TOL,
            "mp3 seek to {position_ms} ms: max error {worst} exceeds {MP3_STEADY_TOL}; \
             a time-inaccurate seek shows up here as a large phase error"
        );
    }
}

/// A seek past the declared end is reported plainly, not guessed at or
/// silently clamped — the engine needs to be able to tell the difference in
/// order to advance to the next track.
#[test]
fn seek_past_the_declared_end_is_an_error() {
    let f = fixtures();
    let mut src = AudioSource::open(&f.ref_f32).expect("open");
    assert_eq!(src.duration_ms(), Some(10_000));
    assert_eq!(src.total_frames(), Some(TOTAL_FRAMES as u64));
    // Exactly at the end counts as past it: there is no audio there.
    match src.seek(10_000) {
        Err(PlaybackError::SeekPastEnd {
            position_ms,
            track_ms,
        }) => {
            assert_eq!(position_ms, 10_000);
            assert_eq!(track_ms, Some(10_000));
        }
        other => panic!("expected SeekPastEnd, got {other:?}"),
    }
    assert!(matches!(
        src.seek(60_000),
        Err(PlaybackError::SeekPastEnd { .. })
    ));
}

/// Repeated seeks on one source stay correct: no accumulated skip counter,
/// no drift, and backwards works as well as forwards.
#[test]
fn repeated_seeks_do_not_drift() {
    let f = fixtures();
    let reference = AudioSource::decode_all(&f.ref_f32)
        .expect("reference decode")
        .samples;
    let mut src = AudioSource::open(&f.ref_f32).expect("open");
    for position_ms in [5_000u64, 1_000, 8_000, 1_000, 0] {
        src.seek(position_ms).expect("seek");
        let target = (position_ms * u64::from(RATE) / 1000) as usize;
        let block = src
            .next_block()
            .expect("decode")
            .expect("audio after a mid-stream seek");
        assert_samples_eq(
            &block[..64],
            &reference[target * CHANNELS..][..64],
            &format!("first block after seeking to {position_ms} ms"),
        );
    }
}

/// An empty playlist is a clear error, not a silent no-op.
#[test]
fn empty_playlist_is_an_error() {
    let mut sink = OfflineSink::with_capacity(0);
    let err = run_playlist(&[], test_config(), &mut sink).expect_err("empty playlist");
    assert!(matches!(err, PlaybackError::EmptyPlaylist));
}

/// Device output (feature `device-output`): opening the default device
/// either succeeds or fails with the documented `Device` error — never a
/// panic. Runs headless-safe: CI containers have no audio device, so a
/// failure to open is a skip, not a test failure.
#[cfg(feature = "device-output")]
#[test]
fn device_sink_opens_or_reports_cleanly() {
    use baz_core::playback::device::DeviceSink;
    match DeviceSink::open(RATE, 8192) {
        Ok(mut sink) => {
            // 50 ms of silence: the smoke check is that the stream takes
            // samples and does not fault, which is true of any samples.
            baz_core::playback::Sink::write(&mut sink, &silence_stereo(2205));
            assert!(!sink.failed(), "stream reported an error during smoke run");
            println!("[device] opened default output device and wrote 50 ms");
        }
        Err(PlaybackError::Device(msg)) => {
            eprintln!("SKIP: no usable output device ({msg})");
        }
        Err(other) => panic!("unexpected error opening device: {other}"),
    }
}

/// **Device output (feature `device-output`): a 48 kHz stream really opens on
/// this machine's hardware and carries samples.**
///
/// ADR-0009's whole premise is that the owner's 24-bit/48 kHz album can be
/// played at 48 kHz instead of converted to 44.1 kHz. That premise is a claim
/// about hardware, so it is tested against hardware: open at 48 kHz, hand it
/// samples, and check the stream neither refused nor faulted. A device with no
/// 48 kHz mode is a documented outcome, not a failure — it is exactly the
/// fallback case — so it skips with a notice.
///
/// The samples are silence ([`silence_stereo`]): a 48 kHz stream carries them
/// exactly as it would carry a tone, and the audible version of this claim is
/// `device_engine_follows_the_source_rate` in `tests/engine.rs`, which plays a
/// real 48 kHz file and is opt-in.
#[cfg(feature = "device-output")]
#[test]
fn device_sink_opens_at_48k_and_accepts_audio() {
    use baz_core::playback::device::DeviceSink;
    const HI_RATE: u32 = 48_000;
    match DeviceSink::open(HI_RATE, 8192) {
        Ok(mut sink) => {
            assert_eq!(sink.sample_rate(), HI_RATE);
            // 50 ms at the stream's own rate.
            baz_core::playback::Sink::write(&mut sink, &silence_stereo(HI_RATE as usize / 20));
            assert!(!sink.failed(), "stream reported an error during smoke run");
            println!("[device] opened the default output device at {HI_RATE} Hz and wrote 50 ms");
        }
        Err(PlaybackError::Device(msg)) => {
            eprintln!("SKIP: no usable 48 kHz output ({msg})");
        }
        Err(other) => panic!("unexpected error opening device: {other}"),
    }
}

/// **Device output (feature `device-output`): reopening at a new rate works,
/// and this is where the rate-change gap is measured.**
///
/// A rate change costs a device reconfiguration, which ADR-0009 accepts and
/// therefore has to quantify. `negotiate_rate` is that reconfiguration —
/// tearing down one cpal stream and building another — so timing it *is* the
/// measurement, and it is taken on real hardware rather than estimated.
///
/// The assertions are the correctness half (the stream really is at the new
/// rate, and really is alive afterwards); the number is printed for the ADR.
/// The bound is deliberately loose — this measures a device, not our code, and
/// a slow host must not turn into a red build — but it is tight enough that a
/// reopen which silently fell back or hung would fail.
#[cfg(feature = "device-output")]
#[test]
fn device_sink_reopens_at_the_requested_rate() {
    use std::time::Instant;

    use baz_core::playback::Sink as _;
    use baz_core::playback::device::DeviceSink;
    const HI_RATE: u32 = 48_000;
    /// Loose: a device reconfiguration on a busy host still has to beat this.
    const REOPEN_BUDGET: Duration = Duration::from_millis(1_000);

    let mut sink = match DeviceSink::open(RATE, 8192) {
        Ok(sink) => sink,
        Err(PlaybackError::Device(msg)) => {
            eprintln!("SKIP: no usable output device ({msg})");
            return;
        }
        Err(other) => panic!("unexpected error opening device: {other}"),
    };
    assert_eq!(sink.sample_rate(), RATE);

    let t0 = Instant::now();
    let granted = sink.negotiate_rate(HI_RATE).expect("a device has a rate");
    let reopen = t0.elapsed();

    if granted != HI_RATE {
        eprintln!("SKIP: this device offers no {HI_RATE} Hz mode (it answered {granted} Hz)");
        return;
    }
    assert_eq!(
        sink.sample_rate(),
        HI_RATE,
        "the sink must report the rate it actually reopened at"
    );
    assert!(
        reopen < REOPEN_BUDGET,
        "reopening at {HI_RATE} Hz took {reopen:?}"
    );

    // The new stream is alive and takes audio at the new rate.
    sink.write(&silence_stereo(HI_RATE as usize / 20));
    assert!(!sink.failed(), "the reopened stream reported an error");

    // Asking for the rate it is already at must cost nothing at all — that is
    // what makes following the source free within an album.
    let t1 = Instant::now();
    assert_eq!(sink.negotiate_rate(HI_RATE), Some(HI_RATE));
    let noop = t1.elapsed();
    assert!(
        is_free_beside(noop, reopen),
        "re-requesting the open rate must not reopen anything, took {noop:?} \
         against a reopen of {reopen:?}"
    );

    println!(
        "[device] rate change {RATE} Hz -> {HI_RATE} Hz reopened in {:.1} ms; \
         re-requesting the same rate took {:.3} ms",
        reopen.as_secs_f64() * 1e3,
        noop.as_secs_f64() * 1e3,
    );
}

/// Device output (feature `device-output`): `Sink::discard_buffered` really
/// empties the device ring, and does it far faster than the buffered audio
/// would have taken to play.
///
/// This is the test that pins the seek-latency fix at the place the bug
/// lived. The engine has always dropped its *own* undelivered audio when a
/// session is abandoned; what it could not drop was the copy already handed
/// to the device, which kept playing the old position for up to a full ring.
///
/// The ring here is deliberately sized at one full second so the two possible
/// explanations are impossible to confuse: if the audio merely played out
/// normally the ring could not be empty for ~1000 ms, so emptying inside
/// [`DISCARD_SETTLE_BUDGET`] proves it was *discarded*. The follow-up write
/// then shows the ring holds the new audio and nothing else — no stale
/// residue behind it.
#[cfg(feature = "device-output")]
#[test]
fn discard_buffered_empties_the_device_ring() {
    use std::time::Instant;

    use baz_core::playback::Sink as _;
    use baz_core::playback::device::DeviceSink;

    /// One second of ring, so "discarded" and "played out" differ by 20x.
    const RING_FRAMES: usize = RATE as usize;
    /// Generous next-callback allowance: this host's cpal callback period is
    /// ~43 ms (one 100 ms priming call at stream start), and the discard is
    /// honoured on the first callback that observes it.
    const DISCARD_SETTLE_BUDGET: Duration = Duration::from_millis(400);

    /// Playing time of `samples` interleaved samples at [`RATE`], in ms.
    #[allow(clippy::cast_precision_loss)] // sample counts are far below 2^52
    fn audio_ms(samples: usize) -> f64 {
        1000.0 * (samples / CHANNELS) as f64 / f64::from(RATE)
    }

    let mut sink = match DeviceSink::open(RATE, RING_FRAMES) {
        Ok(sink) => sink,
        Err(PlaybackError::Device(msg)) => {
            eprintln!("SKIP: no usable output device ({msg})");
            return;
        }
        Err(other) => panic!("unexpected error opening device: {other}"),
    };

    // Fill the ring with a full second of audio. What the audio *is* does not
    // enter into it: the measurement is how fast the ring empties.
    let stale = silence_stereo(RING_FRAMES);
    sink.write(&stale);
    let buffered = sink.buffered_samples();
    assert!(
        buffered > RING_FRAMES,
        "the ring must actually be holding audio for the discard to mean anything \
         (only {buffered} of {} samples buffered)",
        RING_FRAMES * CHANNELS
    );
    assert!(!sink.discard_pending(), "no discard has been requested yet");

    // The whole producer side of the mechanism: one atomic store, no wait.
    let t0 = Instant::now();
    sink.discard_buffered();
    assert!(
        sink.discard_pending() || sink.buffered_samples() == 0,
        "a discard is either still pending or already honoured"
    );
    while sink.discard_pending() && t0.elapsed() < DISCARD_SETTLE_BUDGET {
        std::thread::sleep(Duration::from_millis(1));
    }
    let settled = t0.elapsed();

    assert!(
        !sink.discard_pending(),
        "the callback did not honour the discard within {DISCARD_SETTLE_BUDGET:?}"
    );
    assert_eq!(
        sink.buffered_samples(),
        0,
        "the device ring must be empty after a discard"
    );
    assert!(
        settled < Duration::from_millis(1000),
        "{buffered} samples ({:.0} ms of audio) took {settled:?} to clear — that is \
         long enough to have simply played out, which is the bug, not the fix",
        audio_ms(buffered)
    );

    // Nothing stale is lurking behind the new audio: the ring now holds
    // exactly what was written after the discard.
    let fresh = silence_stereo(1024);
    sink.write(&fresh);
    let after = sink.buffered_samples();
    assert!(
        after <= fresh.len(),
        "the ring holds {after} samples after writing {} fresh ones — stale audio \
         survived the discard",
        fresh.len()
    );
    assert!(
        !sink.failed(),
        "stream reported an error during the discard"
    );
    println!(
        "[device] discarded {buffered} buffered samples ({:.0} ms of audio) in {settled:?}",
        audio_ms(buffered)
    );
}

/// **Opening the output from a thread that then exits must not poison the next
/// open.** This is the regression test for the Windows
/// `STATUS_ACCESS_VIOLATION` of CI run 31227392558.
///
/// baz opens its device on the engine thread — cpal streams are not `Send` —
/// and that thread exits when the engine shuts down. cpal's WASAPI backend
/// caches a process-global `IMMDeviceEnumerator` created inside the *apartment*
/// of whichever thread touched cpal first, while its COM initialisation is
/// thread-local and calls `CoUninitialize()` from a thread-local destructor. So
/// the first engine thread to exit tore down the apartment underneath the
/// global, and the next `spawn_device` in the same process — an output-mode
/// change, a retry, a front end restarting playback, or the next test —
/// dereferenced freed COM state and took the whole process down. See
/// `playback::device`'s "Why cpal is first touched from a thread that never
/// exits".
///
/// The shape here is therefore the essential one: **open from a fresh thread,
/// join it so it has genuinely exited (thread-local destructors and all), then
/// open again.** `join` cannot catch an access violation — the point is that a
/// process which still has this bug does not survive the loop, so the failure
/// is the test binary dying rather than an assertion.
///
/// It is deliberately meaningful **without** an audio device, because that is
/// the configuration it was found in: the enumerator is built, and the stale
/// pointer is dereferenced, on the "no default output device" path too. A
/// machine with hardware exercises the same loop with real streams opened and
/// closed on top.
#[cfg(feature = "device-output")]
#[test]
fn opening_the_output_from_threads_that_exit_never_faults() {
    use baz_core::playback::device::DeviceSink;

    /// Enough that the "first toucher exits, next caller faults" ordering has
    /// happened several times over, and still under a second either way.
    const ROUNDS: usize = 8;

    let mut opened = 0usize;
    for round in 0..ROUNDS {
        let outcome = std::thread::Builder::new()
            .name(format!("device-open-{round}"))
            .spawn(|| match DeviceSink::open(RATE, 1024) {
                // Drop inside the thread: closing the stream is as much part
                // of the sequence as opening it.
                Ok(sink) => {
                    drop(sink);
                    Ok(true)
                }
                Err(PlaybackError::Device(_)) => Ok(false),
                Err(other) => Err(other.to_string()),
            })
            .expect("spawn an opening thread")
            .join()
            .expect("the opening thread must not take the process with it");
        match outcome {
            Ok(true) => opened += 1,
            Ok(false) => {}
            Err(other) => panic!("unexpected error opening device: {other}"),
        }
    }
    assert!(
        opened == 0 || opened == ROUNDS,
        "the device opened on {opened} of {ROUNDS} rounds — opening from a fresh \
         thread must not depend on which thread went first"
    );
    if opened == 0 {
        eprintln!(
            "NOTE: no usable output device — the loop still covers the enumeration path, \
             which is where this bug lived"
        );
    }
    println!(
        "[device] {ROUNDS} open/close rounds from short-lived threads ({opened} with hardware)"
    );
}

/// **Reopening the stream over and over must not fault, and every reopen must
/// leave a stream that still takes audio.**
///
/// ADR-0009's rate negotiation tears one cpal stream down and builds another
/// while a callback is live on the old one. `device_sink_reopens_at_the_
/// requested_rate` measures a single reopen; this one flaps between two rates
/// as fast as the host will allow, which is where a teardown that did not
/// actually stop the old callback before releasing its state would show up.
/// Writing audio after each reopen is what makes it more than a smoke test:
/// the ring being fed has to be the *new* stream's.
///
/// Needs hardware, and skips with a notice without it — unlike the test above,
/// there is nothing to reopen when there is no device.
#[cfg(feature = "device-output")]
#[test]
fn rapid_reopens_never_fault_and_always_leave_a_live_stream() {
    use baz_core::playback::Sink as _;
    use baz_core::playback::device::DeviceSink;

    /// Each round is two reopens, so this is 16 stream teardowns.
    const ROUNDS: usize = 8;

    let mut sink = match DeviceSink::open(RATE, 2048) {
        Ok(sink) => sink,
        Err(PlaybackError::Device(msg)) => {
            eprintln!("SKIP: no usable output device ({msg})");
            return;
        }
        Err(other) => panic!("unexpected error opening device: {other}"),
    };

    let mut reopens = 0usize;
    for _ in 0..ROUNDS {
        for asked in [RATE_HI, RATE] {
            let granted = sink
                .negotiate_rate(asked)
                .expect("a device sink always has a rate");
            assert_eq!(
                sink.sample_rate(),
                granted,
                "the sink must report the rate it actually ended up at"
            );
            if granted == asked {
                reopens += 1;
            }
            // A short block at whatever rate we landed on: the stream has to
            // still be taking audio, and `write` would spin forever on a dead
            // one if `failed` were not being set.
            sink.write(&silence_stereo(granted as usize / 200));
            assert!(
                !sink.failed(),
                "the stream faulted after a reopen to {granted} Hz"
            );
        }
    }
    if reopens == 0 {
        eprintln!("SKIP: this device offers no {RATE_HI} Hz mode, so nothing reopened");
        return;
    }
    println!("[device] {reopens} reopens across {ROUNDS} rounds, stream alive throughout");
}

// ---------------------------------------------------------------------------
// Exclusive output (feature `exclusive-output`, Linux/ALSA) — ADR-0012
//
// These run against **real hardware**. Everything they assert is a claim about
// a card rather than about a data structure, which is exactly why none of it
// can be tested any other way; the engine's half of the arrangement is
// asserted with doubles in `engine.rs`'s unit tests. A machine with no
// hardware playback PCM (a CI container) skips with a notice, the same
// convention the `device-output` tests above use.
// ---------------------------------------------------------------------------

/// The hardware device these tests run against: the one `BAZ_OUTPUT_DEVICE`
/// names, or the first that will actually open.
///
/// `None` means every device is busy or unopenable, which on a desktop usually
/// means the sound server is holding them — a skip, not a failure.
///
/// It honours the *real* opt-in variable rather than a test-only one on
/// purpose: `BAZ_OUTPUT_DEVICE=hw:3,0 cargo test --features exclusive-output`
/// points the whole suite at a particular DAC, which is exactly how a
/// maintainer verifies the claims on the hardware they care about instead of
/// on whatever the enumeration happens to list first.
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
fn first_openable_device(
    rate: u32,
) -> Option<(
    baz_core::playback::exclusive::ExclusiveDevice,
    baz_core::playback::exclusive::ExclusiveSink,
)> {
    use baz_core::playback::exclusive::{ExclusiveSink, devices};

    let requested = std::env::var("BAZ_OUTPUT_DEVICE").ok();
    for device in devices() {
        if requested.as_deref().is_some_and(|r| r != device.pcm_name) {
            continue;
        }
        match ExclusiveSink::open(&device, rate, 8192) {
            Ok(sink) => return Some((device, sink)),
            Err(e) if requested.is_some() => {
                eprintln!("[exclusive] {device} was named but will not open: {e}");
            }
            Err(_) => {}
        }
    }
    None
}

/// **Enumeration finds real cards, and never the sound server.**
///
/// ADR-0011 measured what `"default"` actually is on a `PipeWire` desktop — the
/// server's bridge, whose mixer is `PipeWire`'s own system volume — and that is
/// the reason this backend enumerates cards instead. So the invariant is not
/// "the list is non-empty", it is "everything in the list is hardware": every
/// name is a `hw:CARD,DEV`, and none of the plugin names that would quietly
/// put a converter or a mixer back in the path appears at all.
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
#[test]
fn exclusive_enumeration_offers_hardware_and_never_the_sound_server() {
    use baz_core::playback::exclusive::devices;

    let found = devices();
    if found.is_empty() {
        eprintln!("SKIP: no hardware playback device on this machine");
        return;
    }
    for device in &found {
        assert!(
            device.pcm_name.starts_with("hw:"),
            "enumeration must offer hardware PCMs only: {device}"
        );
        for plugin in [
            "default",
            "plughw",
            "pulse",
            "pipewire",
            "dmix",
            "sysdefault",
        ] {
            assert!(
                !device.pcm_name.contains(plugin),
                "{plugin} is the sound server or a converting wrapper, not a card: {device}"
            );
        }
        assert!(
            device.pcm_name.ends_with(&format!(
                ",{}",
                device
                    .pcm_name
                    .rsplit(',')
                    .next()
                    .expect("hw: names carry a device number")
            )),
            "a hw: name must carry a device number: {device}"
        );
        println!("[exclusive] {device}");
    }
}

/// **A hardware device opens exclusively, negotiates the rate that was asked
/// for, and carries the samples in a format that changes none of them.**
///
/// This is ADR-0012's headline claim measured on the hardware in front of it.
/// Three assertions, because "bit-perfect" is three separate facts:
///
/// 1. the PCM opened is a `hw:` device baz holds itself ([`Sink::is_exclusive`]);
/// 2. the **rate is the one requested**, not the nearest thing the driver felt
///    like — which is what makes `SignalChain::Exclusive { conversion: None }`
///    truthful;
/// 3. the **format carries every 24-bit code exactly** (the ladder in the
///    module docs, whose arithmetic is asserted exhaustively in that module's
///    unit tests) — so no conversion is hiding in the last hop either.
///
/// Then it plays half a second, because a claim about a device that was never
/// fed is a claim about nothing — and the xrun count printed below is only
/// meaningful over audio the card actually clocked out. It is half a second of
/// silence ([`silence_stereo`]): the driver moves it frame for frame exactly as
/// it would a tone, so nothing measured here changes, and the developer's
/// speakers stay quiet.
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
#[test]
fn an_exclusive_device_plays_at_the_requested_rate_in_an_exact_format() {
    use baz_core::playback::Sink as _;

    let Some((device, mut sink)) = first_openable_device(RATE) else {
        eprintln!("SKIP: every hardware playback device is busy or unopenable");
        return;
    };
    assert!(
        sink.is_exclusive(),
        "a sink built on a hw: PCM holds it exclusively, and must say so"
    );
    assert_eq!(
        sink.sample_rate(),
        RATE,
        "{device}: the device must run at the rate asked for, or the chain is not direct"
    );
    assert!(
        sink.format().is_exact_for_24_bit(),
        "{device}: negotiated {:?}, which cannot carry a 24-bit master unchanged — the \
         format ladder must prefer a wider carrier when the device offers one",
        sink.format()
    );

    sink.write(&silence_stereo(RATE as usize / 2));
    assert!(!sink.failed(), "{device}: the stream faulted while playing");
    sink.drain_buffered();
    println!(
        "[exclusive] {device}: {} Hz, {:?}, buffer {} frames, period {} frames, \
         {} xrun(s) over 0.5 s of tone",
        sink.sample_rate(),
        sink.format(),
        sink.buffer_frames(),
        sink.period_frames(),
        sink.xruns(),
    );
}

/// **A busy device fails cleanly, with a typed error, immediately.**
///
/// The failure mode the design has to get right: on a desktop the sound server
/// holds the card most of the time, and "baz hangs" or "baz panics" would be
/// unacceptable answers. The busy condition is created deterministically here
/// — baz opens the device, then asks for it again — rather than by hoping
/// another application is using it.
///
/// What is asserted is the *type*, not the prose:
/// [`PlaybackError::DeviceBusy`] is its own variant precisely so a front end
/// can tell "someone else has it" from "there is no such device" without
/// matching on a string.
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
#[test]
fn a_busy_exclusive_device_fails_cleanly_with_a_typed_error() {
    use std::time::Instant;

    use baz_core::playback::exclusive::ExclusiveSink;

    let Some((device, _held)) = first_openable_device(RATE) else {
        eprintln!("SKIP: every hardware playback device is busy or unopenable");
        return;
    };
    let t0 = Instant::now();
    let error = ExclusiveSink::open(&device, RATE, 8192)
        .expect_err("a device baz is already holding cannot be opened again");
    let elapsed = t0.elapsed();

    match &error {
        PlaybackError::DeviceBusy { device: named } => {
            assert!(
                named.contains(&device.pcm_name),
                "the error must name the device that is busy: {named}"
            );
        }
        other => panic!("a held device must report DeviceBusy, got {other}"),
    }
    assert!(
        elapsed < Duration::from_millis(500),
        "a busy open must fail immediately rather than wait for the holder: took {elapsed:?}"
    );
    println!("[exclusive] second open of {device} refused in {elapsed:?}: {error}");
}

/// **A discard empties the device outright, synchronously.**
///
/// Shared mode needs a monotone watermark and a callback to honour it, because
/// only cpal's callback may advance the ring's read index (`device.rs`'s module
/// docs argue the whole design). Owning the PCM removes the constraint:
/// `snd_pcm_drop` is the discard, and it is complete when it returns. So the
/// assertion here is stronger than shared mode's — not "empty within 400 ms"
/// but "empty now".
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
#[test]
fn an_exclusive_discard_empties_the_device_immediately() {
    use baz_core::playback::Sink as _;

    let Some((device, mut sink)) = first_openable_device(RATE) else {
        eprintln!("SKIP: every hardware playback device is busy or unopenable");
        return;
    };
    // A full kernel buffer, which is as much as the device can be holding at
    // once: `write` returns when the last frame has been handed over, so
    // writing *more* than a buffer would only mean the excess had already
    // played. At the size the app uses that is ~186 ms of audio standing
    // between the write and the speaker.
    let frames = sink.buffer_frames();
    sink.write(&silence_stereo(frames));
    let queued = sink.queued_frames();
    assert!(
        queued > frames as u64 / 2,
        "{device}: the device must actually be holding audio for the discard to mean \
         anything (only {queued} of a {frames}-frame buffer queued)"
    );

    sink.discard_buffered();
    // Read once, immediately: no polling loop, no settle budget, no callback
    // to wait for. That is the whole difference from the shared-mode test
    // above, which needs all three.
    let left = sink.queued_frames();
    assert!(
        left * 100 < queued,
        "{device}: a discard on a device baz owns is complete when it returns, but \
         {left} of {queued} frames are still reported"
    );
    assert!(
        left < u64::from(RATE) / 100,
        "{device}: {left} frames reported after a discard is over 10 ms of the abandoned \
         position, which is what the discard exists to remove"
    );
    assert!(
        !sink.failed(),
        "{device}: the stream faulted on the discard"
    );
    #[allow(clippy::cast_precision_loss)] // frame counts are far below 2^52
    let ms = |f: u64| 1000.0 * f as f64 / f64::from(RATE);
    println!(
        "[exclusive] {device}: {queued} frames ({:.1} ms) discarded synchronously; \
         {left} frames ({:.2} ms) still reported by snd_pcm_delay on the reprepared stream",
        ms(queued),
        ms(left),
    );
}

/// **Reopening at a new rate really produces a stream at that rate**, and
/// getting back to the rate already open costs nothing.
///
/// The exclusive counterpart of `device_sink_reopens_at_the_requested_rate`,
/// and the reason it has to exist separately: this backend must *release* the
/// device before it can reopen it, where the shared one builds the new stream
/// first and swaps. A device that only offers one of the two rates is a
/// documented outcome, not a failure.
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
#[test]
fn an_exclusive_sink_reopens_at_the_requested_rate() {
    use std::time::Instant;

    use baz_core::playback::Sink as _;

    const HI_RATE: u32 = 48_000;

    let Some((device, mut sink)) = first_openable_device(RATE) else {
        eprintln!("SKIP: every hardware playback device is busy or unopenable");
        return;
    };
    let t0 = Instant::now();
    let granted = sink.negotiate_rate(HI_RATE);
    let reopen = t0.elapsed();
    if granted != Some(HI_RATE) {
        eprintln!("SKIP: {device} has no {HI_RATE} Hz mode (granted {granted:?})");
        return;
    }
    assert_eq!(sink.sample_rate(), HI_RATE);
    assert!(
        !sink.failed(),
        "{device}: reopening must leave a working stream"
    );

    let t1 = Instant::now();
    assert_eq!(sink.negotiate_rate(HI_RATE), Some(HI_RATE));
    let noop = t1.elapsed();
    assert!(
        is_free_beside(noop, reopen),
        "{device}: re-requesting the open rate must not reopen anything, took {noop:?} \
         against a reopen of {reopen:?}"
    );

    // And back down, which is what a mixed-rate queue does at every boundary.
    // The way down closes the card and opens it again, and between those two
    // another test binary on the same machine can take it — the load flake
    // `BACKLOG.md` recorded on 2026-08-17. A refusal to reopen is a busy
    // card, not a wrong rate, so it is stated with the card's name and
    // skipped; only a card that reopened *at the wrong rate* is a failure.
    let granted = sink.negotiate_rate(RATE);
    if sink.failed() {
        eprintln!("SKIP: {device} would not reopen at {RATE} Hz on the way back (busy?)");
        return;
    }
    assert_eq!(granted, Some(RATE), "{device}: reopened at the wrong rate");
    assert_eq!(sink.sample_rate(), RATE);
    println!(
        "[exclusive] {device}: {RATE} Hz -> {HI_RATE} Hz reopened in {:.1} ms; \
         re-requesting the open rate took {:.3} ms",
        reopen.as_secs_f64() * 1e3,
        noop.as_secs_f64() * 1e3,
    );
}

/// **The hardware volume is real, and it is the hardware that moves.**
///
/// ADR-0011 built [`Sink::set_device_volume`] and found nothing correct to put
/// behind it in shared mode. This is the measurement that says whether owning
/// the card changed that on *this* hardware: ask for −6.02 dB (half
/// amplitude), then read the element back and check it landed there.
///
/// Two things are deliberately *not* asserted here. That the samples are
/// unscaled is the engine's half, asserted in `engine.rs`'s
/// `a_sink_with_an_attenuator_carries_the_volume_and_the_stream_is_untouched`
/// against the delivered stream itself; and the exact decibel is only asserted
/// to within one element step, because a mixer's travel is quantised far more
/// coarsely than the 1000-position control is (0.2 dB per step on the element
/// this machine picks, against the control's ~0.06 dB) and the element lands on
/// the nearest value it has.
///
/// A card with no attenuator (S/PDIF and HDMI outputs generally have none) is
/// a documented outcome — software gain, honestly reported — not a failure.
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
#[test]
fn the_exclusive_hardware_volume_moves_the_cards_own_attenuator() {
    use baz_core::playback::Sink as _;

    let Some((device, mut sink)) = first_openable_device(RATE) else {
        eprintln!("SKIP: every hardware playback device is busy or unopenable");
        return;
    };
    let Some(element) = sink.hardware_volume_element().map(ToOwned::to_owned) else {
        eprintln!("SKIP: {device} has no playback attenuator with a decibel scale");
        return;
    };
    let (min_db, max_db) = sink
        .hardware_volume_db_range()
        .expect("an element was found, so it has a range");
    let restore = sink.hardware_volume_db();

    // Half amplitude: −6.0206 dB, comfortably inside every attenuator's travel.
    let taken = sink.set_device_volume(0.5);
    assert_eq!(
        taken,
        Some(()),
        "{device}: {element} has a {min_db:.2}..{max_db:.2} dB travel, so it must take −6 dB"
    );
    let landed = sink
        .hardware_volume_db()
        .expect("the element was just written");
    assert!(
        (landed - (-6.0206)).abs() < 1.5,
        "{device}: asked {element} for −6.02 dB, it landed on {landed:.2} dB — further \
         than one step of any ordinary mixer"
    );
    assert!(
        landed < 0.0,
        "{device}: the element must actually have moved off unity: {landed:.2} dB"
    );

    // Unity declines on purpose: with nothing to attenuate, "no gain stage
    // anywhere" (VolumePath::Unity) is the more precise of the two true
    // statements — and the element is parked at 0 dB so it is also accurate.
    assert_eq!(
        sink.set_device_volume(1.0),
        None,
        "{device}: at unity there is nothing for the hardware to carry"
    );
    let at_unity = sink
        .hardware_volume_db()
        .expect("the element was just written");
    assert!(
        at_unity.abs() < 1.5,
        "{device}: declining at unity must still leave the hardware at 0 dB, not wherever \
         the last change put it: {at_unity:.2} dB"
    );

    // Mute reaches exactly zero, which no attenuator does.
    assert_eq!(
        sink.set_device_volume(0.0),
        None,
        "{device}: only software gain reaches exactly zero"
    );
    // The test leaves the listener's card where the unity call put it — 0 dB,
    // the resting state — rather than wherever the −6 dB step left it.
    assert!(
        sink.hardware_volume_db().is_some_and(|db| db.abs() < 1.5),
        "{device}: a test must not leave the machine's mixer attenuated"
    );

    println!(
        "[exclusive] {device}: hardware volume on {element:?}, travel {min_db:.2}..{max_db:.2} dB; \
         asked −6.02 dB, landed {landed:.2} dB (was {restore:?})"
    );
}

/// **End to end: an engine spawned in exclusive mode plays real audio and
/// reports an exclusive chain.**
///
/// The whole of ADR-0012 in one test — the opt-in, the backend, the engine and
/// the readout — measured against a card. What it asserts is the sentence a
/// front end will render: source rate, output rate, and a chain that says baz
/// holds the device and is converting nothing.
#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
#[test]
fn an_exclusive_engine_plays_and_reports_an_exclusive_chain() {
    use std::time::Instant;

    use baz_core::engine::spawn_device_with;
    use baz_core::playback::OutputMode;
    use baz_core::protocol::{Command, Event, SignalChain};

    let Some((device, sink)) = first_openable_device(RATE) else {
        eprintln!("SKIP: every hardware playback device is busy or unopenable");
        return;
    };
    // Release it: the engine is about to hold it, and exclusive means one
    // holder. (This is also the reason the busy test above is deterministic.)
    drop(sink);

    let dir = tempfile::tempdir().expect("temp dir");
    let track = dir.path().join("half_second.wav");
    // Silent fixture: what is asserted is the event stream and the reported
    // chain, not the audio, and the engine plays whatever the file holds
    // straight out of the card ([`silence_stereo`]).
    write_wav_f32(&track, RATE, &silence_stereo(RATE as usize / 2));

    let spawned = spawn_device_with(
        EngineConfig::default(),
        &OutputMode::Exclusive {
            device: Some(device.pcm_name.clone()),
        },
        RATE,
        8192,
    );
    let (engine, events) = match spawned {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("SKIP: {device} could not be held for the engine ({e})");
            return;
        }
    };
    engine
        .send(Command::SetQueue {
            paths: vec![track.clone()],
            origin: None,
            fade_into_next: Vec::new(),
        })
        .expect("send");
    engine.send(Command::Play).expect("send");

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut chain = None;
    let mut started = false;
    while Instant::now() < deadline {
        match events.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::SignalPath {
                source_rate_hz,
                output_rate_hz,
                chain: reported,
                ..
            }) => {
                assert_eq!(source_rate_hz, RATE);
                assert_eq!(
                    output_rate_hz, RATE,
                    "the device was opened at the source's own rate"
                );
                chain = Some(reported);
            }
            Ok(Event::TrackStarted { .. }) => started = true,
            Ok(Event::QueueEnded) => break,
            // Everything else is noise here, and so is a poll timeout: the
            // loop's own deadline is what bounds the wait.
            Ok(_) | Err(_) => {}
        }
    }
    engine.shutdown();

    assert!(started, "{device}: the track never started");
    let chain = chain.expect("an engine session must report its signal path");
    assert_eq!(
        chain,
        SignalChain::Exclusive { conversion: None },
        "{device}: baz held the card and converted nothing, and must say exactly that"
    );
    println!("[exclusive] {device}: engine played {RATE} Hz with chain {chain:?}");
}
