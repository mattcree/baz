# Item 43 — the Playlists strip says what the Library's says

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

43. **Done 2026-08-15 — the Playlists strip says what the Library's says.**
    Two asks, one file, one edit: *"the playlists page does not need the word
    'playlists' at the top"* and *"no need for the playlist count and another
    noise."*

    The Library's strip (`views::top_bar`) carries arrangement keys and
    transient scan status — no place name, no tally. `views::playlists` leads
    `place_header_led` with `place_name("Playlists")` and hands its `note` slot
    `"13 playlists"`. That note slot's own doc says it is *"for a statement
    about the place, never a keyboard hint"*, naming Settings' *"Kept in
    config.toml…"* as its only customer; a tally is neither. The third is per
    tile — `PanelRow::counts()` captions every sleeve `Playlist · 12 · 41:03`,
    spending a word on `Playlist` under a wall of playlists.

    The genuine choice is the tile caption: the Library's tiles caption artist
    and year, so a playlist tile that captions nothing is its own divergence.
    Dropping the leading word and keeping `12 · 41:03` is the reading that
    satisfies *"no need for the count and another noise"* without inventing a
    silent tile. The Artist page's `counts(&records)` note is the same slot used
    the same way and should move with this or be kept on the record.

    **What shipped.** The word, the tally and the per-tile `Playlist · 12 ·
    41:03` line are gone; the note slot survives for the deletion confirmation,
    which *is* a statement about the place. `PanelRow::counts` is untouched —
    ADR-0024 §A3.1's leading noun earns its place in the returns lane and the
    picker panel, where a made thing's line sits beside a found thing's. The
    caption lane stays, empty, because `theme::CAPTION_H` is the grid's. The
    Artist page's count **stands**, and the distinction is written down in doc
    06 §11 rather than left to the next reader: a record count is a fact about
    that artist; a count of the tiles in front of you is a fact about your own
    scroll position.
