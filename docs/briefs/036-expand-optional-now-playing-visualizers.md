# Item 36 — Expand optional Now Playing visualizers

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

36. **Done 2026-08-14 — Expand optional Now Playing visualizers.** The
    independent audio-field mark now cycles Off, Spectrum, a 32-frame rolling
    Waveform and a 32 × 24-cell Spectrogram. History is a fixed 3,200-byte ring;
    sampling, transforms and the continuous clock remain gated by visible Now
    Playing, a sounding record and an active mode. The displays are direct
    signal readings with no autonomous transition motion. A stereo-vector
    Oscilloscope was prototyped against the feed and rejected: the established
    engine handoff is mono, so drawing stereo phase from it would be false.
    VU, particles and fake vinyl remain excluded. Evidence:
    `docs/design/impl/now-playing-visualizers/`.
