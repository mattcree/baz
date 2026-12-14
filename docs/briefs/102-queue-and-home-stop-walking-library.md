# Item 102 — the queue and Home stop walking the whole library for every row, every frame

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

102. **Done 2026-09-03 — the queue and Home stop walking the whole library
    for every row, every frame.** `views::queue::album_of` scanned every
    track of every edition of every record per visible row per frame, and
    Home's continue band made the same walk. `Shelf` carries a path-to-record
    index built on the rebuild pass the counts already make; both are one
    lookup, with the title-and-artist comparison kept only as the fallback
    for a file the wall no longer holds. Also: `views::search::rows` was a
    copy of `search::rows`; `jewel_case::text_width` was `views::text_width`
    written twice (one `advance` now, over whichever scale the caller means);
    `theme::system_appearance` was a constant behind a dead-code escape.
