# Item 100 — five faults on the audio path

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

100. **Done 2026-09-03 — five faults on the audio path.** The equaliser
    re-designed its sections into a `Vec` from `Session::pump`, an allocation
    on the realtime path under a doc that said there was none; the sections
    are a fixed array with a live count. A container's declared sample rate
    reached the fader unbounded (`rate * 20` overflows `u32` above 214 MHz);
    `AudioSource::open` refuses zero and above 768 kHz by name, the hostile
    suite carries the 4 GHz WAV, and the fader multiplies saturating.
    `frames_to_ms` overflowed on the `u64::MAX` MP4 atom the hostile suite
    already had, on the producer thread outside its panic guard; `ms_to_frames`
    overflowed on a large `Seek` inside the guard and blamed the decoder. Both
    are `u128` and saturate. And `computed_for` called a public trait under
    its mutex; the handle is cloned out first.
