# Item 96 — the playlists list view stands in the Library's own columns

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

96. **Done 2026-09-02 — the playlists list view stands in the Library's own
    columns.** *(The owner: "you have not properly implemented the list view in
    playlists…")* Three edges for one column, measured at 1600 × 900: the
    Library's album title at x **351**, a playlist's name at **325**, a making
    verb's word at **321**. A Library list row is `cover · GAP_MD · lamp lane ·
    GAP_MD · title` and neither playlist row reserved the lamp's lane. Both do
    now, through one `lamp_slot` and `views::shelf::lamp_dot`; the three are
    351, 349, 349, the difference being glyph side-bearing. **And a sounding
    list is marked** — `theme::list_row` had a hardcoded `false` for `playing`,
    so the one row actually running looked like every other.
