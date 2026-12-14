# Item 88 — the wall stops moving sideways when the collection outgrows the window

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

88. **Done 2026-09-02 — the wall stops moving sideways when the collection
    outgrows the window.** The rail's lane was reserved as the scrollbar's
    `spacing`, and iced spends a bar's spacing only while the bar is visible.
    So the columns moved 56 px — half the reservation — on whether the wall
    currently held more than a screenful: Library at x 266 with 374 records,
    Playlists at x 321 with four tiles, one identical 1 190 px block, its last
    column under its own index rail. The reservation is the content's now, in
    one place both collections take their x from (`views::shelf::hung_body`).
