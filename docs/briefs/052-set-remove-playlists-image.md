# Item 52 — set and remove a playlist's image

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

52. **Done 2026-08-15 — set and remove a playlist's image.** *"lets allow setting
    an image/removing the image for a playlist."*

    A playlist's sleeve is a **generated collage** of the records it holds
    (ADR-0024 §A1), which is why it can never disagree with the tiles it
    quotes. An authored image is a second kind of sleeve, and the fork is
    where the bytes live: a sibling file beside the `.m3u8` (visible in the
    listener's own folder, survives a reinstall, and is a file baz writes into
    a directory it otherwise only reads playlists from), or a row in baz's
    database (invisible to everything else, lost with the cache). The format
    itself has no cover field to use.

    **The sibling file won, and it was not close.** A picture in baz's database
    would be invisible to every other program, absent from a copy of the
    playlists folder, and lost on a reinstall — for a product whose first
    promise is *your files are the truth*, that is not a real option. The bytes
    are **copied** rather than referenced (a path into somebody's pictures
    folder breaks the day they tidy it) and keep the source's extension, so
    nothing is re-encoded and no image encoder enters the tree. The picture
    follows a rename and goes to the trash with a delete; removal restores the
    collage, which is what a playlist's sleeve *is* when nobody has said
    otherwise, and it goes to the trash too.

    One decode at `art::THUMB_PX` — exactly `theme::ART_MAX`, the largest a
    sleeve is drawn — serves the wall's tile, the lane's row and the page,
    through the one function all three call. Cover-cropped to the square hole
    every sleeve occupies, never enlarged past its own pixels.

    **What it cost elsewhere**: the page gained two acts, and four do not fit
    an aside that does not grow — the fourth word drew half off the edge, which
    the capture caught. `page::view` now lays acts two to a line, which leaves
    every page with one or two of them pixel-identical.
    `docs/design/impl/playlist-image/`

    Also decide what removal restores — the collage, or a blank tile — and
    whether an authored image replaces the collage everywhere or only on the
    wall.
