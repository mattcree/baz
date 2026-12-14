# Item 73 — one section-header treatment

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

73. **Done 2026-08-15 — one section-header treatment.** *"the home page
    section headers and this pages section does not match the library and
    playlist. i prefer the library and homepage."*

    Two treatments existed for one job: `views::section_rule` drew the scale's
    smallest tracked caps over a hairline (Home, the album and artist pages,
    the shared page's `Tracks`), and `shelf::group_band` drew 15 px tracked
    caps with no rule (Library, Playlists). **The band won**, which is the
    proposal doc 19 §5 recorded, and it converted all nine call sites by
    changing one function — the hairline went with the size, because it was
    there to separate a tiny caption from the body under it and a 15 px band
    separates itself.

    `shelf::group_band` stays a separate function rather than calling the
    shared one: it carries the wall's own geometry — a fixed header height
    from the grid, and an optional door on the word — which a heading inside a
    document does not have and should not pay for.

    **The sentence still reads two ways** and this took the recorded reading.
    If he meant the other one, it is the same one function to change back.
