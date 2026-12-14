# Item 38 — Make controls chunkier and restyle the returns lane

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

38. **Done 2026-08-14 — Make controls chunkier and restyle the returns lane.**
    The owner's live reading of the built lane: controls *"a bit larger,
    chunkier… help people click stuff and not miss"*; *"the padding on hover is
    above and below the item… it should be a square around them"*; *"make the
    icons a little bit smaller, as long as the outer box for them is the same
    size as a thumbnail"*; and *"the full row with icon and text should appear
    highlighted together and when selected the highlight should be together"*.
    One control pass across the sheet — `ICON_PX` 16 → 20, `TRANSPORT_HIT`
    32 → 40, `STEPPER_HIT` 24 → 32 — with every band, budget and breakpoint
    that derives from them re-derived rather than renumbered, and the bars'
    historical seams pinned with literals so the pass cannot retroactively
    cheapen a past day's work. The lane collapses its two gutters, seam and
    list inset into one `SIDEBAR_PAD` 8, taking `SIDEBAR_W` 280 → 232,
    `SIDEBAR_RAIL_W` 96 → 64 and `SIDEBAR_FLOOR` 1000 → 940; a destination
    becomes a 48 px tile — the `RECENT` sleeve's twin — holding a centred 32 px
    glyph, and the row is the control, so one card highlights tile and word
    together and fills the lane's content box in both states. The glyph sheet's
    even-odd cast moved onto an exact integer grid so mirror pairs decide
    identically, with the vertices converted once per glyph rather than once
    per sample. Recorded in ADR-0030's 2026-08-14 amendment.
    **This regressed item 35 and the owner asked for it back**; item 39 restored
    it, along with seven other consequences of this pass.
