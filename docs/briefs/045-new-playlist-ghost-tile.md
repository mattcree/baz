# Item 45 — New playlist is a ghost tile

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

45. **Done 2026-08-15 — New playlist is a ghost tile.** *"the new playlist
    should be like a ghost playlist with a + in the middle called 'New
    Playlist' on the playlist page, not a button."*

    Today it is a `word_button` in the strip beside the arrangement keys — a
    control about the collection standing in the row that says how the
    collection is *arranged*. In the grid it is a tile at the wall's edge, mat
    and caption slot, its sleeve a ghost field carrying `Glyph::Plus` (already
    on the sheet) and captioned `New Playlist`.

    Settle: it takes the **first** cell, before the pinned Favourites — the last
    cell moves every time a list is saved, and a control that walks is a control
    you hunt for. It must not be selectable `Content`, must not enter the rail's
    index, and must not join item 44's grouping. Open: whether its hover veil
    offers Manual and Vibe directly, which would remove one screen from item
    50's flow — decide that **with** 50, not before it.

    **What shipped.** The first cell, before `Favourites`, in the lead run;
    `theme::ghost_sleeve` with `Glyph::Plus` at `theme::GHOST_MARK_PX` (the
    sprite's own raster edge, so it is pixel-exact); not selectable `Content`,
    not in the rail, not in a letter run. The hover veil was **not** given
    Manual/Vibe shortcuts: the fork is one press away and two ways to choose a
    route is what item 50 was clearing up. Frame 04 is the tile opening the
    place.
