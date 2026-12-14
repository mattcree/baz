# Item 84 — the background visualiser away from Now playing, heavily veiled

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

84. **Done 2026-08-22 — the background visualiser away from Now playing,
    heavily veiled.** *(The owner, 2026-08-22: "can you make sure when we
    switch to other screens and the visualizer stays in the background that it
    continues animating, but it should be heavily blurred or opaque? … almost
    that liquid glass look, then I might like it.")*

    **It was not animating at all**, which is the first thing the ask found.
    The backdrop is drawn behind every place and its clock existed in exactly
    one — so every other screen showed a frozen last frame, and *continues
    animating* was a request to fix a bug neither of us had named. There is a
    clock everywhere a record is sounding now, at 100 ms rather than 33 ms:
    **the veil is what buys the cheaper clock**, because nothing about a soft
    ground behind frosted glass is legible at thirty frames that is not
    legible at ten. `Mode::Off` is still no clock at all, anywhere.

    **All four visualisations become one ground away from the place that owns
    them** (`crate::glass`). At this blur a spectrum and a spectrogram are the
    same picture; four constructions would be four things to maintain for one
    appearance, and it would put a mode switch behind a surface where its
    effect cannot be seen. The ground is seven soft blobs, each a stack of
    twenty-four nested capsules whose alphas add into a falloff with no edge —
    iced has no blur pass and `canvas` is priced deliberately, so accumulated
    alpha is what a blur looks like from the outside.

    **Two numbers were chosen by looking**, and the frames that chose them are
    at `docs/design/impl/liquid-glass/`. `RINGS` was nine and the first capture
    came back with visible contour rings — a topographic map of a blur;
    twenty-four reads as continuous. `FROST` was 0.72 and erased the thing
    entirely; 0.40 leaves weather behind the glass while every contrast floor
    over it stays the floor over the bare wall.

    **The decision is still his.** He was not sure he wants the background
    visualiser at all and asked to see this state before saying — so this item
    is done and the question it was raised to answer is open.
