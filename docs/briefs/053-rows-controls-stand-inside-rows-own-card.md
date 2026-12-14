# Item 53 — the row's controls stand inside the row's own card

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

53. **Done 2026-08-15 — the row's controls stand inside the row's own card.**
    *"can we make sure the playlist row controls are inside the highlighted
    row as well."*

    The hover/selection card is `views::page::track_row`'s button; the
    Favourites heart and the ▲▼✕/`+` slots are its **siblings** in the
    enclosing `row!`, so the paint stops short of controls that belong to the
    row. **Do not fix it by nesting them in the button**: iced runs the inner
    control's press first, so a control inside the row's button is how one
    press comes to mean two things depending on which pixel it lands on —
    `views::bottom_bar`'s Favourites slot carries the same note, and it is
    there because that bug shipped once. The card is what should widen; the
    press targets stay separate.

    **That is how it went in.** `theme::track_row_card` is
    `selectable_track_row` in container form — one function decides the
    background, and a test asserts the two agree for every
    hovered/playing/selected combination — while `theme::track_row_body` paints
    nothing, so the two cannot drift. `page::row_card` wraps the assembled
    `row![body, slots…]`. **No press moved.**

    The obvious future mistake is silent (a surface that forgets the wrapper
    draws a row that never lights), so it is asserted over the source:
    `every_track_row_is_wrapped_in_its_card`, five surfaces in the walk.

    **Two surfaces had no idea where the pointer was** and gained one apiece —
    `hovered_favourite_row`, `CreationDraft::hovered_row` — and the first
    version of both got the shape wrong. A single `Hovered(Option<usize>)`
    message unlights the row the pointer is on, because moving from row 3 to
    row 4 delivers row 4's enter *before* row 3's exit. The existing three
    surfaces already guarded this; the two new ones now do, and so does the
    vibe preview's own hover, which carried the same latent crossing and would
    have dropped the contour's highlight.

    Photographed at 1280 × 860 in `docs/design/impl/row-card/`, with the
    measurement rather than the impression: at x = 1200 — in the controls' own
    lane — the hovered row reads `srgb(20,21,23)` against `srgb(12,13,14)`.

    Open: whether the trailing slots need their own hover treatment adjusted
    once they light *inside* a lit card.
