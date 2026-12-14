//! The gapless playback engine.
//!
//! Architecture (proven in Spike B, `git show dc13d7e -- spikes/audio-gapless`,
//! and ratified in ADR-0003/ADR-0004):
//!
//! - [`AudioSource`] decodes one file via Symphonia into interleaved stereo
//!   f32 blocks. Mono is upmixed by duplication; a multichannel source is
//!   folded to stereo with the ITU-R BS.775 matrix (`downmix`, ADR-0039),
//!   which is a **decode-side** transform — the ring, the resampler and the
//!   gapless machinery never learn that the file had six channels.
//! - [`engine::run_playlist`] streams the current track through an `rtrb`
//!   lock-free SPSC ring buffer on a decode thread while a prefetch thread
//!   decodes track N+1, so track boundaries are bookkeeping, not audio
//!   events — gapless by construction.
//! - The consumer pull path (the stand-in for the audio callback) is
//!   realtime-disciplined **by construction**: wait-free ring reads, writes
//!   into a preallocated [`Sink`], no locking, no allocation, no I/O, no
//!   panics. See `docs/ENGINEERING.md`, "the audio thread is sacred".
//! - Sample-rate handling follows ADR-0009 (which inverted ADR-0004's
//!   default): the output **follows the source** and baz resamples nothing.
//!   A session opens the device at the rate of the track that starts it, and a
//!   track at a different rate reopens it ([`BoundaryPolicy::BitPerfectReopen`],
//!   the default) — gapless within a rate, a short reconfiguration gap
//!   between rates. Converting to one fixed rate is still available as an
//!   explicit opt-in ([`BoundaryPolicy::ResampleToStreamRate`]), and the one
//!   case where conversion happens without being asked for — hardware that
//!   cannot do the source rate at all — is reported through
//!   [`Event::SignalPath`](crate::protocol::Event::SignalPath) rather than
//!   done silently.
//!
//! # Gapless status by format
//!
//! Every format the library scanner accepts ([`crate::library::AUDIO_EXTENSIONS`])
//! plays. Gapless quality varies by format and the differences are stated
//! here as measurements, not adjectives; each number below is pinned by a
//! test in `crates/baz-core/tests/playback.rs`, so a claim that stops being
//! true fails the build rather than aging quietly in a comment.
//!
//! | Format | Gapless | Cost at a track boundary |
//! |---|---|---|
//! | WAV, FLAC | exact | none (bit-exact) |
//! | ALAC in MP4 (`.m4a`) | exact | none (bit-exact) |
//! | Vorbis in Ogg (`.ogg`) | exact | no edge artifact: the joint measures 1.07x the file's own steady-state error |
//! | MP3 with LAME header | exact | ~3 ms MDCT edge artifact, ≈ −25 dB peak |
//! | MP3 without LAME header | none available | untrimmed delay + padding |
//! | AAC in MP4 (`.m4a`, `.mp4`), with an edit list | exact | an encoder onset at each file's head, the same as an unsplit file's |
//! | AAC in MP4 without an edit list | none available | untrimmed priming (~23 ms) |
//!
//! Opus is not in the table because it is not in the library: Symphonia has
//! no Opus decoder in any released version, so `.opus` is deliberately absent
//! from [`crate::library::AUDIO_EXTENSIONS`] rather than listed and skipped
//! (`docs/BACKLOG.md`).
//!
//! - **WAV, FLAC**: exact sample counts in the container; gapless is exact
//!   concatenation, verified bit-for-bit in the integration tests.
//! - **ALAC** (lossless, in MP4): the same standard, met. The MP4 media
//!   header carries an exact frame count and ALAC has no encoder delay or
//!   padding to trim, so there is nothing for a gapless mode to do:
//!   `codec_params.n_frames` is the exact stream length, decode is bit-exact
//!   against the PCM the file was encoded from, and two consecutive tracks
//!   concatenate to the original sample-for-sample. Seeking is sample-exact
//!   too. (Symphonia's ISO-MP4 reader is not gapless-capable — see AAC below
//!   — but for ALAC that is a distinction without a difference.)
//! - **Vorbis** (lossy, in Ogg): **exact**, and the best-behaved lossy format
//!   here. Ogg carries an absolute granule position on every page, which is a
//!   sample count, not an estimate; with `FormatOptions::enable_gapless` the
//!   Ogg reader derives the stream's start delay (the lapped block the first
//!   page cannot yet render) and its end trim from those numbers and trims
//!   the packets itself. **Measured** on the test fixture (ffmpeg
//!   `libvorbis -q:a 6`): decoding a 441 000-frame source yields exactly
//!   441 000 frames, and the two halves of the split reference decode to
//!   exactly 220 513 and 220 487 — the source lengths to the sample. Because
//!   the trim is exact, the splice between two independently encoded Vorbis
//!   files shows **no MDCT edge artifact at all**: peak error at the joint is
//!   1.37e-2 (−35.3 dB re. full amplitude) against 1.28e-2 (−35.9 dB) in the
//!   steady state elsewhere in the same file — a ratio of **1.07**, where the
//!   same ratio for MP3 is **75** — and the largest adjacent-sample step
//!   across the joint is 5.11e-2 against the continuous-sine bound of
//!   5.01e-2, i.e. 2% over it, which is the lossy noise riding on the sine's
//!   own slope and not a click. (MP3 needs that bound widened by twice its
//!   edge tolerance before it passes the same check.)
//!   The comparison that matters is the ratio, not the absolute figure: this
//!   fixture is a steady 440 Hz sine, which libvorbis handles far less
//!   accurately than LAME does (as ffmpeg's native AAC encoder also does), so
//!   −36 dB describes the tone, not the codec on music. What it does show is
//!   that the joint is not a special place, which is the difference an
//!   exactly-trimmed lapped transform makes.
//!
//!   One thing Vorbis does **not** do exactly is *seek*. Symphonia's Vorbis
//!   decoder needs two packets before it can overlap-add, so the first packet
//!   after a mid-stream reset returns an empty buffer and its audio is lost:
//!   playback resumes exactly one lapped block late. **Measured**: 1024
//!   frames — **23.2 ms** at 44.1 kHz — of content offset, and the same 1024
//!   frames missing from the remaining length, at every seek target tried.
//!   (The size is the encoder's long block ÷ 2; 1024 is libvorbis's default.)
//!   Seeking is exact for WAV, FLAC and ALAC and time-accurate for MP3;
//!   Vorbis is the one format where it costs audio, and
//!   `seek_into_vorbis_ogg_costs_one_lapped_block` pins the number.
//! - **FLAC in Ogg** (`.ogg` carrying FLAC rather than Vorbis): plays, with
//!   FLAC's own exact frame count and lossless decode. It arrives free with
//!   the Ogg demuxer and is tested by the extension/decoder invariant test,
//!   not separately — it is the same FLAC decoder behind a different
//!   container.
//! - **MP3**: Symphonia's gapless trim is active
//!   (`FormatOptions::enable_gapless`). Files with a Xing/Info + LAME header
//!   (LAME, and ffmpeg's `libmp3lame`) decode to *exactly* the encoded
//!   sample count — encoder delay and padding are trimmed — so consecutive
//!   tracks concatenate without a gap and with continuous phase. The joint
//!   is lossy-accurate, not bit-exact: independently encoded files have an
//!   MDCT edge artifact at the splice (measured on a 320 kbps pure-tone
//!   fixture: peak ≈ −25 dB re. full amplitude at the joint, decaying to
//!   steady-state ≈ −70 dB within ~3 ms). Files without a LAME header carry
//!   no trim metadata and play with their delay/padding intact. Exact
//!   numbers and methodology: `tests/playback.rs` and the [`source`] module
//!   docs.
//! - **AAC** (lossy, in MP4): **exact**, by the file's own edit list
//!   (ADR-0047). An MP4 says where the music is in its edit list (`elst`):
//!   *start this far into the decoded media, and play this much of it* —
//!   which is how an encoder declares its priming and its padding. Symphonia
//!   0.5's ISO-MP4 reader parses `elst` and never applies it, so baz reads it
//!   itself ([`edit_list`]) and trims both ends in [`AudioSource`]. **Measured**,
//!   in both shapes ffmpeg has written it (up to 8: a millisecond segment and
//!   the padding cut from the last packet; 9: an exact segment and the padding
//!   left to the edit): a 441,000-frame source decodes to exactly 441,000
//!   frames, two halves join to exactly the source with the music continuing
//!   on the one sine across the joint, and the decode matches ffmpeg's own
//!   decode of the same file to within 7e-7. Seeking pre-rolls by the declared
//!   priming and is sample-exact. The joint is lossy-accurate, not bit-exact:
//!   each file was encoded alone, and the second file's encoder renders its
//!   own onset imperfectly — the same artifact an unsplit file has at its
//!   head, and in the file rather than in the decode. A file with **no**
//!   usable edit list — including one that declares its priming only in
//!   iTunes' `iTunSMPB` tag, which baz does not read — plays its whole media,
//!   priming included (~23 ms at each joint for ffmpeg's encoder), exactly as
//!   before.
//! - **HE-AAC** (AAC-LC + SBR — what most streaming rips are): plays, with
//!   two caveats beyond AAC's. Symphonia 0.5
//!   implements no SBR, so it decodes the AAC-LC *core*, which sits at half
//!   the sample rate the MP4 sample entry advertises. [`AudioSource`] takes
//!   the rate from the decoder rather than the container and rescales the
//!   declared length through the same ratio, so pitch, tempo and duration
//!   are right — a 224.072562 s file reports 224.072562 s, agreeing with
//!   `ffprobe` to the microsecond. What is missing is the SBR band: the top
//!   octave is not reconstructed, so the track sounds duller than it should.
//!   Trusting the container's rate instead would play the core an octave up
//!   at double speed, which is why we do not. The other caveat: the edit
//!   list is in the container's frames and the decoder is not, so HE-AAC is
//!   **not trimmed** — it plays its whole media, priming included, as every
//!   AAC file did before ADR-0047.
//!
//! # Multichannel, and what it does to the bit-perfect claim
//!
//! A source with more than two channels is folded to stereo by `downmix`
//! before it reaches the ring (ADR-0039). Three consequences are worth having
//! here rather than one module down:
//!
//! - **Nothing downstream changes.** The fold happens inside
//!   [`AudioSource::next_block`], in the same place mono has always been
//!   upmixed, so every block leaving a source is still [`CHANNELS`]-interleaved
//!   f32 and the ring, the resampler, the splice and [`Sink`] are untouched.
//!   The output device is opened stereo in every mode — including the
//!   exclusive backend, which negotiates [`CHANNELS`] — so a multichannel file
//!   was never going to reach a converter as six channels whatever happened
//!   here.
//! - **A downmixed track is not bit-perfect, and baz says so.** ADR-0009 and
//!   ADR-0012 promise that baz converts nothing and that in exclusive mode
//!   nothing else does either. A matrix fold is a conversion by any reading, so
//!   the guarantee has to be *narrowed honestly* rather than quietly kept:
//!   [`Event::SignalPath`](crate::protocol::Event::SignalPath) carries
//!   `source_channels`, and a value above [`CHANNELS`] means the BS.775 matrix
//!   is in the path. `SignalChain::Exclusive { conversion: None }` continues to
//!   mean exactly what it always meant — the *device* is held and the *rate* is
//!   the source's — and it no longer has to carry a channel claim it was never
//!   making.
//! - **Multichannel AAC does not play**, and not because of this fold:
//!   Symphonia 0.5's AAC decoder rejects a 5.1 stream outright
//!   (`Unsupported("aac: aac too complex")`) before a single frame is decoded,
//!   so no layout ever reaches the matrix. Reported as the decode error it is.
//!   Multichannel FLAC, WAV, Vorbis and ALAC all decode and all play.
//!
//! Which layouts fold and which are still refused is `downmix`'s to state.

pub(crate) mod downmix;
pub mod edit_list;
pub mod engine;
pub(crate) mod resample;
pub mod sink;
pub mod source;

#[cfg(feature = "device-output")]
pub mod device;

#[cfg(all(target_os = "linux", feature = "exclusive-output"))]
pub mod exclusive;

pub use engine::{BoundaryPolicy, EngineConfig, PlayReport, PrefetchEvidence, run_playlist};
pub use resample::resample_interleaved;
pub use sink::{OfflineSink, Sink};
pub use source::{AudioSource, DecodedAudio};

/// Which arrangement the output device is opened under (ADR-0012).
///
/// ADR-0009 made baz follow the source rate and convert nothing, and was
/// explicit that the guarantee stopped at baz's own process boundary: in
/// shared mode the system mixer may still resample downstream, and it mixes
/// baz with every other application. Exclusive mode closes that last hop by
/// holding the hardware device itself.
///
/// # Opting in
///
/// Shared mode is the default and stays the default: it is what plays
/// alongside a video call, survives the listener changing outputs in their
/// desktop settings, and never takes a card away from anything else.
/// Exclusive mode is a deliberate choice with real consequences — other
/// applications cannot play while baz holds the device, and baz cannot start
/// while they hold it — so it is opted into, never inferred.
///
/// The mechanism is the smallest one that works with no front end at all:
/// **two environment variables**, read once by [`Self::from_env`] at the
/// moment the engine's output is opened.
///
/// ```text
/// BAZ_OUTPUT=exclusive BAZ_OUTPUT_DEVICE=hw:3,0 baz
/// ```
///
/// A settings UI, a config key, or a `--output` flag are all front-end
/// surfaces over the same value, and a front end that has one calls
/// `baz_core::engine::spawn_device_with` (feature `device-output`) with an
/// explicit mode instead. What this type refuses to be is *implicit*: an unrecognised
/// `BAZ_OUTPUT` is an error rather than a silent fall back to shared, because
/// a listener who typed `BAZ_OUTPUT=exlcusive` and got shared mode without
/// being told would have been lied to in exactly the way ADR-0009 exists to
/// prevent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum OutputMode {
    /// Play through the system's audio server, mixed with everything else.
    /// The default.
    #[default]
    Shared,
    /// Play through one named device via the system's shared-mode audio path.
    ///
    /// cpal does not expose a stable cross-platform device id, so the name is
    /// the same one returned by [`shared_output_devices`]. Front ends should
    /// keep a system-default option alongside these names: it follows the
    /// operating system when headphones, docks, or displays come and go.
    SharedDevice {
        /// The cpal output-device name, matched exactly.
        device: String,
    },
    /// Hold a hardware device exclusively for as long as baz runs.
    Exclusive {
        /// Which device, as an ALSA `hw:CARD,DEV` name. `None` asks baz to
        /// choose, which it will do only when the machine offers exactly one
        /// — see `exclusive::choose` (feature `exclusive-output`).
        device: Option<String>,
    },
}

/// The environment variable naming the output arrangement.
pub const OUTPUT_MODE_ENV: &str = "BAZ_OUTPUT";
/// The environment variable naming the exclusive device.
pub const OUTPUT_DEVICE_ENV: &str = "BAZ_OUTPUT_DEVICE";

impl OutputMode {
    /// Read the mode a listener configured from the environment.
    ///
    /// `BAZ_OUTPUT` is `shared` (or absent — the default) or `exclusive`;
    /// `BAZ_OUTPUT_DEVICE` names the device for the latter and is ignored by
    /// the former. Both are matched case-insensitively after trimming, because
    /// the difference between `Exclusive` and `exclusive` is not a thing worth
    /// failing over — but a value that is neither *is*.
    ///
    /// # Errors
    ///
    /// [`PlaybackError::Device`] if `BAZ_OUTPUT` holds anything else. Silently
    /// ignoring it would mean playing in shared mode while the listener
    /// believed otherwise, which is the failure this whole design is against.
    pub fn from_env() -> Result<Self, PlaybackError> {
        Self::from_values(
            std::env::var(OUTPUT_MODE_ENV).ok().as_deref(),
            std::env::var(OUTPUT_DEVICE_ENV).ok().as_deref(),
        )
    }

    /// [`Self::from_env`] over the two values themselves, so the rule —
    /// and its refusal — can be tested without touching the process
    /// environment (this crate forbids the `unsafe` that would take).
    ///
    /// # Errors
    ///
    /// As [`Self::from_env`].
    pub fn from_values(mode: Option<&str>, device: Option<&str>) -> Result<Self, PlaybackError> {
        let raw = mode.unwrap_or_default();
        let requested = raw.trim().to_ascii_lowercase();
        match requested.as_str() {
            "" | "shared" => Ok(Self::Shared),
            "exclusive" => Ok(Self::Exclusive {
                device: device
                    .map(|d| d.trim().to_string())
                    .filter(|d| !d.is_empty()),
            }),
            _ => Err(PlaybackError::Device(format!(
                "{OUTPUT_MODE_ENV}={raw:?} is not an output mode: expected \"shared\" or \
                 \"exclusive\""
            ))),
        }
    }

    /// Whether this mode asks for exclusive access.
    #[must_use]
    pub fn is_exclusive(&self) -> bool {
        matches!(self, Self::Exclusive { .. })
    }
}

#[cfg(feature = "device-output")]
pub use device::shared_output_devices;

/// The engine's fixed interleaved channel count. Every [`AudioSource`] block,
/// ring-buffer slot, and [`Sink`] write is stereo-interleaved f32.
pub const CHANNELS: usize = 2;

/// How long a [`sink::Sink::write`] keeps offering frames to a device
/// accepting none before it gives up and fails the stream.
///
/// One number for both backends on purpose: `device.rs` and `exclusive.rs`
/// implement one rule from [`sink`] — *a stalled device that will never drain
/// must not wedge the engine* — and two budgets would be two rules. Far past
/// any legitimate backpressure, since the whole device ring is milliseconds,
/// and short enough that a listener reads it as a fault rather than a hang.
pub(crate) const WRITE_STALL_BUDGET: std::time::Duration = std::time::Duration::from_secs(5);

/// How long [`sink::Sink::drain_buffered`] waits for the device to empty what
/// it holds before giving up. Ten times the ~186 ms either backend buffers,
/// so a healthy device always finishes and a stalled one cannot wedge a rate
/// change.
pub(crate) const DRAIN_BUDGET: std::time::Duration = std::time::Duration::from_millis(2_000);

/// Poll interval while draining: a twentieth of a callback period, so
/// fine-grained relative to what is being waited for, and ~200 wake-ups for
/// a full ring.
pub(crate) const DRAIN_POLL: std::time::Duration = std::time::Duration::from_millis(1);

/// The highest sample rate a container may declare and be played.
///
/// 768 kHz is the top of what any shipping DAC advertises, twice the highest
/// rate a commercial release is mastered at; nothing a listener owns is above
/// it. The bound exists because the rate is read from the file and then
/// multiplied — by the fader's slew length, by a millisecond count, by the
/// resampler — and the arithmetic is written for real rates, not for the
/// `u32` the header field can hold. See
/// [`PlaybackError::UnsupportedSampleRate`].
pub const MAX_SAMPLE_RATE: u32 = 768_000;

/// Errors from the playback engine.
///
/// Worker-thread failures are joined and surfaced through the same type; the
/// realtime pull path itself has no error channel because it has no fallible
/// operations (see module docs).
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PlaybackError {
    /// Opening or reading the media file failed.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),

    /// Symphonia could not probe or decode the stream.
    #[error("decode error: {0}")]
    Decode(#[from] symphonia::core::errors::Error),

    /// A decoder **panicked** on this file rather than returning an error
    /// (ADR-0046).
    ///
    /// Distinct from [`Self::Decode`] on purpose, and the distinction is the
    /// whole point of the variant: `Decode` is a parser saying *these bytes
    /// are not a stream I can read*, which is a fact about the file. This one
    /// is a parser **failing to say anything** — an index, an overflow or an
    /// assertion inside third-party code, caught at baz's boundary so that a
    /// corrupt file in a scanned folder cannot take the decode thread with it.
    /// A file that produces it is a bug report waiting to be written, and the
    /// panic's own message is on stderr; a file that produces `Decode` is
    /// simply not music.
    #[error("the decoder panicked while {doing} this file")]
    DecoderPanicked {
        /// What was being attempted — `"opening"`, `"decoding"`, `"seeking"`.
        doing: &'static str,
    },

    /// The container has no default audio track.
    #[error("no default audio track in container")]
    NoDefaultTrack,

    /// The codec parameters omit the sample rate.
    #[error("stream does not declare a sample rate")]
    UnknownSampleRate,

    /// The container declares a sample rate baz will not run at: zero, or
    /// above [`MAX_SAMPLE_RATE`]. A rate is read straight out of the file's
    /// header and every downstream sum — fader slew, resampler ratio,
    /// millisecond arithmetic — is sized by it, so an absurd one is refused
    /// at the door rather than trusted everywhere after it.
    #[error("stream declares a sample rate of {rate} Hz, outside 1..={MAX_SAMPLE_RATE}")]
    UnsupportedSampleRate {
        /// What the header said.
        rate: u32,
    },

    /// The codec parameters omit the channel layout.
    #[error("stream does not declare a channel layout")]
    UnknownChannelLayout,

    /// The stream declares no channels at all.
    ///
    /// A layout of zero speakers is a broken header rather than an
    /// arrangement baz declines to play, which is why it is not
    /// [`Self::UnsupportedChannelLayout`]: there is nothing to describe.
    #[error("unsupported channel count {channels}: the stream declares no channels")]
    UnsupportedChannelCount {
        /// Channel count found in the stream.
        channels: usize,
    },

    /// The stream's channel layout is not one ITU-R BS.775's two-channel
    /// downmix places, so baz will not fold it (ADR-0039).
    ///
    /// More than two channels *do* play — 3.0, 4.0, 5.0 and 5.1 are downmixed
    /// with the BS.775 matrix in `downmix`. This variant is what is left over
    /// afterwards: 7.1, 6.1, height and wide channels, and layouts with only
    /// half a surround pair. Refusing them is the same choice the blanket
    /// refusal made and for the same reason — a fold with an invented
    /// coefficient sounds wrong rather than failing — narrowed to the layouts
    /// that still need it.
    #[error("unsupported channel layout {layout}: {reason}")]
    UnsupportedChannelLayout {
        /// The layout found, named speaker by speaker (`FL+FR+FC+LFE+RL+RR`).
        layout: String,
        /// Why this layout is not one the downmix describes.
        reason: &'static str,
    },

    /// The playlist was empty.
    #[error("empty playlist")]
    EmptyPlaylist,

    /// A seek target lies at or past the end of the track.
    ///
    /// Not a failure of the file: the engine turns this into "advance to the
    /// next queue position" (see [`crate::protocol::Command::Seek`]), so it
    /// travels as an error only between [`AudioSource::seek`] and its caller.
    #[error("seek to {position_ms} ms is past the end of the track")]
    SeekPastEnd {
        /// The requested position in milliseconds.
        position_ms: u64,
        /// The track's declared length in milliseconds, when it has one.
        track_ms: Option<u64>,
    },

    /// Constructing or running the resampler failed.
    #[error("resampler error: {0}")]
    Resample(String),

    /// The track is too short to resample with splice-exact alignment.
    #[error("track too short to resample: {frames} frames, need more than {min_frames}")]
    TrackTooShortToResample {
        /// Frames in the track.
        frames: usize,
        /// Minimum frame count the alignment padding requires.
        min_frames: usize,
    },

    /// A queue changes sample rate part-way through and the caller asked for
    /// the bit-perfect default, which answers a rate change by reopening the
    /// output — something [`run_playlist`] has no output to do.
    ///
    /// Produced only by [`run_playlist`], never by the interactive engine
    /// ([`crate::engine`]), which *does* reopen and for which a mixed-rate
    /// queue is ordinary. Callers who want a single buffer at a single rate
    /// select [`BoundaryPolicy::ResampleToStreamRate`] and accept the
    /// conversion knowingly.
    #[error(
        "track {index} changes the sample rate from {from} Hz to {to} Hz: the \
         bit-perfect default reopens the output at the new rate, which an \
         offline one-shot render cannot do (ADR-0009). Use the interactive \
         engine, or BoundaryPolicy::ResampleToStreamRate to convert instead"
    )]
    SampleRateChangeRequiresReopen {
        /// Queue index of the track whose rate differs.
        index: usize,
        /// Rate the render is running at, in Hz.
        from: u32,
        /// Rate the track declares, in Hz.
        to: u32,
    },

    /// A decode or prefetch worker thread panicked. Panics are a bug
    /// (`docs/ENGINEERING.md`); this variant reports them instead of
    /// poisoning the caller.
    #[error("worker thread panicked: {0}")]
    WorkerPanicked(&'static str),

    /// The audio device could not be opened or started.
    ///
    /// Only produced by the `device-output` feature's `device` module; the
    /// variant is unconditional so enabling the feature never changes the
    /// error API.
    #[error("audio device error: {0}")]
    Device(String),

    /// An **exclusive** output device is held by another application.
    ///
    /// The ordinary answer on a desktop: the sound server has the card, so
    /// `snd_pcm_open` returns `EBUSY` immediately. It is its own variant rather
    /// than a [`Self::Device`] string because it is the one device failure a
    /// front end can act on — "close the other player, or pick another
    /// device" — and because a caller must be able to tell it apart without
    /// matching on prose.
    ///
    /// Reported, never waited on: nothing in the exclusive backend retries an
    /// open in a loop or blocks hoping the holder goes away (ADR-0012).
    #[error("audio device {device} is in use by another application")]
    DeviceBusy {
        /// The device that is busy, as it would be offered to a listener.
        device: String,
    },
}

impl From<rubato::ResamplerConstructionError> for PlaybackError {
    fn from(e: rubato::ResamplerConstructionError) -> Self {
        Self::Resample(e.to_string())
    }
}

impl From<rubato::ResampleError> for PlaybackError {
    fn from(e: rubato::ResampleError) -> Self {
        Self::Resample(e.to_string())
    }
}

#[cfg(test)]
mod output_mode_tests {
    use super::{OutputMode, PlaybackError};

    /// **The listener's word is taken as written, and a word that is neither
    /// is refused.** Absent and `shared` are shared; `exclusive` in any case
    /// or padding is exclusive, with the device trimmed and an empty device
    /// meaning "choose"; anything else is the error branch that exists so
    /// baz never plays in shared mode while the listener believes otherwise.
    #[test]
    fn the_output_mode_is_read_as_written_and_refused_otherwise() {
        assert!(matches!(
            OutputMode::from_values(None, None),
            Ok(OutputMode::Shared)
        ));
        assert!(matches!(
            OutputMode::from_values(Some("shared"), Some("hw:0,0")),
            Ok(OutputMode::Shared)
        ));
        assert!(matches!(
            OutputMode::from_values(Some("  Exclusive "), Some(" hw:CARD,0 ")),
            Ok(OutputMode::Exclusive { device: Some(d) }) if d == "hw:CARD,0"
        ));
        assert!(matches!(
            OutputMode::from_values(Some("exclusive"), Some("   ")),
            Ok(OutputMode::Exclusive { device: None })
        ));
        assert!(matches!(
            OutputMode::from_values(Some("exclusive"), None),
            Ok(OutputMode::Exclusive { device: None })
        ));
        let refused = OutputMode::from_values(Some("bitperfect"), None);
        assert!(
            matches!(refused, Err(PlaybackError::Device(ref why)) if why.contains("bitperfect")),
            "{refused:?}"
        );
    }
}
