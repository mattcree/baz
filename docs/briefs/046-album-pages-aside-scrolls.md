# Item 46 — the album page's aside scrolls

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

46. **Done 2026-08-15 — the album page's aside scrolls.** *"the details on the
    album view is not scrollable."*

    Two-column form only, and that asymmetry is the diagnosis.
    `views::page::view`'s desktop branch scrolls the track table alone —
    deliberate, and the reason `TRACKS` is a sticky head — while the column
    beside it is a plain `container(aside).width(theme::ALBUM_ASIDE_W)` in a
    `height(Fill)` row: no scroller, no clip of its own. That column carries the
    320 px sleeve, `Play album`, `Add to playlist…`, the edition selector and
    the whole `DETAILS` block, so a short window or a multi-edition record runs
    its foot past the body, where the body clip cuts it and nothing scrolls it.
    The stacked form under `page::is_two_column` is one document and one scroll,
    which is why the same record reads correctly when the window is narrow.

    Three answers, and the choice is his kind of choice rather than an
    implementation detail: an independent scroller on the aside (two scrollbars
    on one page); folding the aside into the table's scroll (costs the sticky
    head and the standing record); or `DETAILS` behind a disclosure (hides a
    fact to fit a box). Whichever wins, state the window height at which the
    overflow begins — the sleeve alone is `ALBUM_ASIDE_W` 320.

    **What shipped.** A scroller of its own — the stacked form is already the
    one-document reading, and folding the aside into the table's scroll would
    cost the standing record and the sticky `TRACKS` head. **The render then
    caught two things the fix got wrong that no passing test could.** iced
    *clips* a scrollable's content at the viewport edge rather than painting
    the bar over it, so at the aside's own 320 the sleeve lost nine pixels:
    `theme::ALBUM_ASIDE_LANE` declares the column's lane (the aside, a 2 px
    inset, the bar) and the measure beside it yields, which costs nothing at
    any width where the list has reached `LIST_MEASURE`. And a `Length::Fill`
    child in a `Shrink` column resolves against the *parent*, so `Play album`
    stretched past the sleeve to the clip and lost its right border — three
    sides of a rounded rectangle on the page's one commitment. The column
    states its width now, and the border is at x = 591 in frame 06. Frames 07
    and 08 are `DETAILS` unreachable and then reached at a 620 px window.
