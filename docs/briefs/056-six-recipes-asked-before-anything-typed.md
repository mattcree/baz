# Item 56 — six recipes, asked before anything is typed

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

56. **Done 2026-08-15 — six recipes, asked before anything is typed.** *"we should have like 5-6
    standard recipes -- as part of the wizard we should be asking users if
    they want to make a preset one."*

    A recipe is a named mood carrying **words + a contour + a length** —
    `Late-night drive`, `Sunday morning`, `Focus`, `Workout`, `Wind down`,
    `Party` — offered *before* the fork, filling the whole form and remaining
    editable. Item 55 shipped the shapes as pictures, which is the machinery a
    recipe's contour half needs; what is left is the words, the naming, and
    where they live (a `const` table, or data beside the themes so a listener
    can write their own without a build).

    The honesty question is the interesting one: a recipe promises a result
    from *your* library, and `Workout` over a library of chamber music must
    degrade to something rather than to nothing. The pool note already tells
    that truth (`N of M tracks analysed`), and item 55's field behind the line
    now shows it before the press.

    **What shipped.** `Recipe` is words + a shape + a length — the whole of a
    request — offered in a `Start from` block above the words. Pressing one
    fills the form and touches nothing else, so what it leaves behind is the
    form a listener would have filled in themselves; the row lights the recipe
    the request currently matches and stops the moment a word, a point or the
    length changes, because from then on the request is theirs. The six are
    `Late-night drive`, `Sunday morning`, `Focus`, `Workout`, `Wind down` and
    `Party`.

    They live as a `const` table in the source for now. The *"data beside the
    themes"* option is still the better end state — a listener writing their
    own without a build — and it is a small follow-on once the shape of a
    recipe has been lived with.
