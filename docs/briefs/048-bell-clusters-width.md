# Item 48 — the bell is its cluster's width

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

48. **Done 2026-08-15 — the bell is its cluster's width.** *"the bell
    icon is a little bit narrow/skinny."*

    Item 40's shape, hours old, and the complaint is measurable off the sheet:
    `BELL`'s widest point is its rim at `0.160 → 0.840` = **0.68** of the em box,
    over a 0.30 dome, against a total height of 0.79 (`0.105` crown to `0.895`
    clapper). Its neighbours in the identical `ICON_PX` 20 box are all wider —
    `GEAR` 0.84, `HOME` and `NOW_PLAYING` 0.88 — so the bell lays about 13.6 px
    of ink where the gear one seam away lays 16.8.

    Widening is not a scale: the badge sits **on** the rim by design, and the
    crown and clapper own the height, so rim, flare and dome re-proportion
    together. 0.76–0.80 at the rim is the obvious target because it puts the
    bell inside its neighbours' range without reaching `HOME`'s 0.88, which a
    bell cannot fill without losing its waist.

    **What shipped.** 0.78 at the mouth, by a 1.147 scale about the vertical
    axis — the profile was right and only its width was wrong, so the dome, the
    flare's shoulders and the rim keep their proportions to each other exactly.
    The height is untouched at 0.79. `the_bell_is_as_wide_as_the_cluster_it_stands_in`
    holds it in its neighbours' range from below and against its own height
    from above.
