# Item 44 — the playlist wall groups, with the Library's own machinery

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

44. **Done 2026-08-15 — the playlist wall groups, with the Library's own
    machinery.** *"a-z playlists should group alphabetically -- use the exact
    same pattern as the library please."*

    Half of it is already built and none of it is visible. `views::playlists::rail`
    computes `GroupHeaderVm::Initial` runs and hands the shared `Spine` each
    group's first row, so the rail already jumps to boundaries that are drawn
    nowhere: the wall is a flat virtualized grid under one
    `section_rule("All playlists")`. The Library's pattern is `shelf::Shelves`
    — runs, `header_h`, `run_at` — with the ordinary heading in the flow and
    `Shelves::sticky` painting the pinned copy as a second layer, over the same
    `GroupHeaderVm` vocabulary the rail is already speaking. *"The exact same
    pattern"* means reusing that, not writing a second grouper for tiles.

    Two things to settle rather than assume. **The pinned Favourites row**:
    `ordered_rows` puts it first unconditionally, so under letter groups it
    would either be misfiled under `F` or stand outside the groups; its own
    unlettered group above the letters is the honest form, because it is not
    alphabetically placed. **The other two orders**: the rail already projects
    `Date created` and `Played` into the Library's recency buckets, so their
    headings are the same work and leaving them ungrouped would make the wall
    disagree with its own rail in two of three orders.

    **What shipped.** `playlists::Playlists::wall` — cells, one header per run,
    a count per run — laid out by `shelf::Shelves`, drawn with
    `views::shelf::group_band` and `pinned_band`, which were **extracted from
    the Library's private ones in this change** so there is one band rather
    than two that agree. All three orderings group. The lead run holds the
    create tile and `Favourites` under no heading and may never be pinned
    (`Wall::pinned`). `App::request_playlist_art` reads the same projection,
    which is not tidiness: the flat `scroll / row_h` arithmetic would have
    decoded the collages of tiles a screen away while the ones on screen stayed
    gradients. Frames 02 and 03 in `docs/design/impl/second-review-pass/`.
