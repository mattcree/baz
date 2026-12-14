# Item 85 — two more background visualisations, and they ask about the record rather than about the music

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

85. **Done 2026-08-22 — two more background visualisations, and they ask
    about the record rather than about the music.** *(The owner, 2026-08-22:
    "we have nice visualizers in the background. Firstly, let's get more of
    those because those are great here.")*

    The bar the four existing ones set is that each is a different **question**
    rather than a different skin — spectrum asks *what frequencies*, the
    rolling waveform *how loud lately*, the spectrogram *both over time*, the
    oscilloscope *what shape is the air making*. Two more clear it, and both
    ask about the **master** rather than about the music, which is a whole
    class none of the four could reach:

    - **Stereo image** (`crate::stereo`) — how wide is this, and do the two
      channels agree? A goniometer: mono is a vertical line, an ordinary mix a
      fat upright cloud, and an out-of-phase record lies *flat* — the one fault
      in a mastering chain that is invisible until you look at exactly this.
    - **Peak and average** (`crate::headroom`) — what is left of the dynamics.
      Two figures a frame and the reading is the **gap**: a thick band is a
      record with its transients intact, a thin ribbon riding the top is one
      squashed flat. Drawn as the filled band between them rather than as two
      lines, because the thing to look at is the space.

    **The engine gained one fact for the first of them.** Every visualisation
    until now read the mono fold, which costs the other four nothing — a
    spectrum of the left channel and a spectrum of the right are two pictures
    of the same music. It costs a stereo image everything, so
    `VisualizationFrame` now carries `side` beside `samples`: mid and side,
    from which `left = mid + side` and `right = mid - side` exactly, rather
    than two arrays that mostly repeat each other.

    **A chromagram was considered and refused**, and the reason is item 79's:
    the tap is 256 samples, which at 44.1 kHz is 5.8 ms and about 172 Hz of
    frequency resolution. That cannot separate semitones anywhere a listener
    would care about, so a pitch-class wheel drawn from it would be a confident
    picture of noise. Wide log bands survive that resolution; twelve narrow
    ones do not.

    Frames of all six are at `docs/design/impl/liquid-glass/`.
