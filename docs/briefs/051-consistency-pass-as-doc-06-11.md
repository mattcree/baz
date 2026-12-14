# Item 51 — the consistency pass, as doc 06 §11

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

51. **Done 2026-08-15 — the consistency pass, as doc 06 §11.** *"Can we do a pass for
    consistency of design across the app."*

    The umbrella over items 43–50, and this pass produced its first inventory
    without going looking: place strips that do and do not name their place
    (`top_bar` vs `place_header_with` vs `place_header_led`); a note slot
    documented for statements about a place and spent on tallies in two places;
    row controls drawn three ways (`page::icon_slot`, `word_button`, New
    playlist's bare `Up | Down | Remove`); reserved empty slots that read as
    holes on both bars; and identical 32 px control boxes at `GAP_XS` in one
    cluster and `GAP_LG` in the next.

    Doc 06 (`design/06-composition-audit.md`) is the existing home for exactly
    this and should be extended rather than joined by a second document. The
    output is an inventory with a verdict per divergence — *one of these is
    right, and here is which* — because an audit that only lists differences
    hands the decisions back to him, and several of these (the tile caption in
    43, the reserved slots in 47) are decisions the audit is the right place to
    settle.

    **What shipped.** Doc 06 §11: eight divergences closed by items 43–50 and
    three left open with reasons — the bar naming no album, the app bar's
    160 px reservation, and `place_header_with`/`place_header_led` being two
    functions over one geometry. The verdict column is the point: an audit that
    only lists differences hands the decisions back.
