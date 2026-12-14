# Item 72 — composing a playlist, rebuilt

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

72. **Built 2026-08-15 — composing a playlist, rebuilt.** The specification is
    `docs/design/21-vibe-the-design.md` and the build plan is
    `docs/design/22-vibe-implementation-plan.md`; what shipped, and where it
    departs from the design, is recorded in doc 21's own header note.

    **What the audit found before anything was built, and what it cost.**
    Design 21 §3 claimed its which/where/how-many table was *"a description of
    the implementation rather than a metaphor for it."* It was a metaphor.
    Selection was one blended cost over every analysed track, so a poor
    word-match could win a slot at the right height; a shaped request
    retrieved per position, so dragging the curve re-selected rather than
    reordered; and a +2.0 freshness penalty plus a seed that advanced on every
    press meant an unchanged request returned a changed list. Three readouts
    the design asks for — the count, the cloud, the why-line — all presuppose
    an eligible set that did not exist. So the engine moved first.

    **Phase 0 — measured before building.** `crates/baz-vibe/src/bin/`
    gained two probes and both answered:
    - `vibe-eligibility` swept the eligibility policy over a **real
      5 076-track analysed library**. Fixed cosine floors are unusable (the
      distribution moves wholesale with the phrase: a 0.20 floor keeps 3 749
      tracks for one request and **one** for another); distribution-relative
      floors are worse (short right tails empty the pool for eleven of
      eighteen prompts); largest-gap is a trap that pins every request to its
      smallest allowed pool. **The knee of the ranked curve** ships: at
      matched pool size its relevance equals top-K per cent's, and it is the
      only policy whose size responds to the words, which is what makes the
      live count worth drawing. The same sweep fixed the tick buckets (the
      pool's own terciles) and scored the vocabulary — and **refused one of
      design 21's three chip rows**: *moves like* displaced the pool heavily
      and pulled it almost nowhere. Full table in
      `docs/design/impl/vibe-eligibility/`.
    - `vibe-rate` measured what design 21 §10 admitted nobody had:
      **4 490 tracks an hour at four workers** on a real library over a
      network mount. A 9 412-track library is 2 h 06 m, so §7's *"roughly two
      hours"* was right and is now measured. Recorded in
      `docs/design/impl/vibe-memory/`.

    **Phase 1 — the engine.** `baz_vibe::eligible()` draws the pool; the walk
    runs inside it; relevance leaves the blended cost and becomes a within-pool
    tiebreak. Rank axes are pool-relative. The default line is five lanes
    holding one curve, weighted with energy dominant, which makes design 21
    §5's consistency claim structural rather than arithmetic. Five invariants
    run in CI: the words let it in; the same request twice is the same list;
    moving the line leaves the pool identical; a pool no bigger than the list
    only reorders; a result never outgrows its pool.

    **Phases 2–3 — the services and the page.** `views::compose` is a place of
    its own — ask / shape / result — with the four readouts, the nine states,
    and the fork deleted so the strip sentence dies with its reason.

    **What did not survive, deliberately.** The `−`/`+` turn stepper is gone
    (design 21 §5), so multi-turn lines come from the presets; the `LINES` row
    is gone, replaced by the expander, which reveals all five rather than
    letting you add up to three. If turns by gesture are wanted back, the
    thing to design is a gesture on the line, not a stepper beside it.

    **Still open, and it is the one thing no agent can do:** plan 22 §0.1's
    blind listening ballot. The harness, the consented 72-track corpus and the
    materialized candidates are ready; the ratings need the owner's ears, and
    note 16's own gate says that if the semantic system does not beat the
    diversity-matched random control, the next work is engine quality rather
    than more interface.

    *The original entry follows, because its diagnosis is what was built
    against.* The specification is **`docs/design/21-vibe-the-design.md`**,
    which is the
    current thinking written as one document rather than as the chain of
    reviews that produced it; `19` is that chain, and the notes below are how
    each piece got there. Three decisions remain open (doc 21 §11), one of them
    consent rather than design.

    *Formerly: the Vibe page becomes a place.* *"the ui
    layout for the vibe playlist isn't great… we have to scroll to see the
    playlist. it should work on both wide and narrow layouts."*

    Eight defects in doc 19 §3, six of them the same one: the page is a form
    and should be a place. Three layouts drawn (§4); **A** — ask on the left,
    list on the right, stacking below ~1180 px, with a mood press composing
    immediately — is recommended. Carries with it: the strip sentence removed,
    the hero collapsed into the breadcrumb, chips that look pressable, words
    with a rule and two example chips, **one blended shape line** with *Tune
    each dimension separately* as a disclosure seeded from the blend, and the
    `−`/`+` stepper deleted.

    Photographed before anything moves:
    `docs/design/impl/vibe-next-phase/` at 1600 × 900 and 1000 × 700.

    **A quorum then found nine things this proposal had missed** — doc 19 §6,
    transcript in `docs/design/quorum/2026-08-15-vibe.jsonl`. The ones that
    change what gets built: the **cold start is the primary state** (a mood
    press cannot compose immediately on a library baz has never listened to,
    and most first visits are exactly that); the blend must be a **weighted**
    mean with energy dominant, because an unweighted mean of rank axes is
    degenerate and reproduces the *"dots aren't following my line"* failure;
    the words need a **vocabulary of chips**, not a rule and two examples; the
    curve is **pointer-only** and needs keys, bigger targets and a sentence
    that states its shape; the row-to-dot pairing must not rest on hue;
    **length goes on the commitment in minutes**; the **Manual/Vibe fork
    dies**, which deletes the top-right sentence by deleting its reason; the
    result must be an **editable playlist** with a warned Recompose and a
    variation press; and a selected row must **explain itself** as a rank, not
    a score. Two corrections: a request the library cannot fill has to say so,
    and the narrow layout needs its Compose pinned.

    **The whole feature is now drawn state by state** — doc 19 §7, note 21:
    nine states, of which the shipping build designs one, and five have no
    design at all. **And the model defect the owner found on those drawings**
    (doc 19 §8, note 21a): *"I don't really get the 'mood' and 'words' and how
    they interact… this will probably confuse people."* A mood is not a second
    input — it is a shortcut that writes into the only input there is — but the
    page draws two bands of equal weight, so it reads as two things that
    combine, and after a press a lit chip and a filled field state the request
    twice with nothing saying which one the engine reads. The page now asks
    **two questions in the listener's words**: *what do you want to hear?* (the
    field at the head of the band, with the starting points and the vocabulary
    beneath it as ways of filling it, and one sentence under it — *this is
    exactly what Baz searches for*) and *how should it move?* (the curve). A
    starting point sets the curve and the length **only while the listener has
    not set them themselves**. This also retires the word `Vibe` from the
    surface without a separate decision: the place is *New playlist › From a
    mood*.

    **And the relationship between the controls and the list, made visible**
    (doc 19 §9, note 21b): *"I'm hoping we have a very clear relationship
    between what they configure and the playlist."* Each control owns a
    different half of the outcome — the words decide **which** songs are
    eligible, the line decides **where** each goes, the length decides **how
    many** — which is what the engine does rather than a metaphor for it. Four
    readouts show it: a live match count under the field (one debounced text
    embedding; its real cost is loading the text tower on page open, ~350 MB
    measured); the cloud behind the line becoming the *eligible* songs rather
    than the whole library (free, and the clearest picture of cause and effect
    in the feature); three ticks of match strength per row, which retrieval
    already computes and discards; and **new/kept after a recompose with a
    sentence naming the cause**, which is the cheapest item here and teaches
    the entire model in one use. The list deliberately does **not** update
    while the line is dragged.
