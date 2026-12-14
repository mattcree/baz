# Item 86 — every fitted line in the product was measured 23 % narrow

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

86. **Done 2026-09-02 — every fitted line in the product was measured 23 % narrow.**
    `views::text_width` scaled with `PxScale::from(size)`. `ab_glyph` inherited
    rusttype's `Scale`, where that number is the face's *height* — ascent to
    descent — not its em square, which is what `text.size(n)` means. The
    bundled Plex faces carry `unitsPerEm` 1000 against a height of 1300, so
    every advance came back at 0.769 of its drawn width.

    The wall drew `Now That I've Found You: A Collecti` — cut mid-glyph, no
    ellipsis, over the tile's own edge — which is the exact failure
    `fitted_line`'s doc comment names the exact album for. The returns lane's
    `upbeat energetic danc …` was the same arithmetic one step on. The check
    that would have caught it is arithmetic `.interface-design/system.md` §8
    already published: eight Plex digits at `SIZE_META` are 57.60 px and this
    said 44.31, and §8.1's HarfBuzz-measured `STAMP_W` is 50.21 where this said
    38.62. Both ratios are exactly 1000/1300.

    Fixing it exposed the defect underneath: the ellipsis waited at the lane's
    far edge while the words stopped where they stopped, and a gap reads as a
    space *in the title*. The prefix is its own words now and the dots follow
    it.
