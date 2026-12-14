# Item 112 — the list shape is the whole product's

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

112. **Done 2026-09-03 — the list shape is the whole product's.** *(The
    owner: "the artist page is also not working properly in list view. home
    does not seem to switch to list view at all...")* The artist's page and
    Home's `RECENTLY ADDED` both called `views::shelf::tile` with whatever
    grid they were handed, and as a list that is one 44 px column of
    thumbnails with cut captions. One function, `views::shelf::hang_records`,
    hangs any set of records as the grid says — tiles in rows on the wall,
    the Library's rows as a list — and both pages draw through it; the
    implicit `All songs` list gains a row form beside its tile
    (`views::list_tile::row`). The recent count stays the wall's column
    count in either shape. Frames 08 and 09 in the observations directory.
