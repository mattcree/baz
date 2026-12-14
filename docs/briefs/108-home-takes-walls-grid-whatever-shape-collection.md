# Item 108 — Home takes the wall's grid whatever shape the collection is hung in

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

108. **Done 2026-09-03 — Home takes the wall's grid whatever shape the
    collection is hung in.** *(The owner: "the list view of Home is not
    good.")* Home draws tiles and was handed `Shelf::grid()`, which under the
    list layout is one 44 px column: `All songs` shrank to a thumbnail with
    its caption cut to `All song` / `374 reco`, and `RECENTLY ADDED` collapsed
    to a 44 × 12 sliver with no sleeves and no names. And `home_art` counted
    its nominations from the same grid, so once the tiles were back at size
    four of the five recent records drew as gradients — art nobody had asked
    for. Both take `Shelf::wall_grid()`; the one-grid scan test accepts it by
    name and says why. Frames in `docs/design/impl/2026-09-03-owner-observations/`.

    **Corrected the same day by item 112**: the owner's point was not that
    Home's tiles were the wrong size but that Home should *become a list*
    — so Home is back on the collection's grid and hangs its records as
    rows under the list layout; only the *count* of recent records still
    comes from the wall's columns.
