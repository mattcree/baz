# Item 80 — search folds case and nothing else, so `and` never finds `&`

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

80. **Done 2026-08-17 — search folds case and nothing else, so `and` never
    finds `&`.** *(The owner, 2026-08-17: "can we make sure our search treats 'and'
    as & or and… because I searched for a song which used the ampersand which
    wasn't found by searching with the word.")*

    `Index::ranked` builds its needle with `query.to_lowercase()` and matches
    titles folded the same way, so `Day & Night` and `day and night` are
    different strings — and so is every `Simon & Garfunkel` and `Earth, Wind &
    Fire` spelled the way the sleeve does.

    **`Index::search_fold` is the one fold now**, applied to a haystack when
    it is built and to a query when it arrives: case, and `&` written out as
    `and`. In that direction rather than the other, because folding `and` *to*
    `&` would make `Sand` into `S&` and take a real word off the shelf. It
    runs on the haystack and never on the sort keys built from the same
    lowercased text a line above — what a record is *called* must not change
    because of how it is *found*.

    **The two neighbours are deliberately not done**: punctuation between
    words (`R.E.M.` against `REM`) and accents (`Beyoncé` against `Beyonce`).
    Each widens what matches, and each wants its own measurement of what it
    lets in.
