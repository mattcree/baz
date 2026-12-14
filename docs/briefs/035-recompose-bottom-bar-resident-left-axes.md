# Item 35 — Recompose the bottom bar and resident left axes

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

35. **Done 2026-08-14 — Recompose the bottom bar and resident left axes.** Right-justify
    all bottom-bar controls in one trailing cluster and group `elapsed / total`
    beside transport instead of floating two stamps in track metadata. Hold
    the app mark and expanded/collapsed lane glyphs to one immutable centre,
    and replace the app bar's bare history chevrons with unmistakable browser
    arrows. Preserve hit targets and narrow-width priority.
    The bottom band now has one trailing cluster in relationship order:
    `elapsed / total`, Previous/Play/Next, Repeat/Shuffle, signal status, mute
    and volume. Track identity alone consumes the flexible leading space; the
    paired tabular time readout has one fixed measure beside transport. The
    app mark and expanded/collapsed lane glyphs now resolve to the same global
    40 px optical centre, with collapse removing only label width to its right.
    History glyphs gained short shafts and arrowheads while keeping their
    boxes, disabled state and Alt+Left/Right behavior.
