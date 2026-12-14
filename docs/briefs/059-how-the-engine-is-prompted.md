# Item 59 — how the engine is prompted

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

59. **Partly answered 2026-08-15 — how the engine is prompted.** *"part of how this will work
    is in how we prompt the underlying engine here."*

    Measurable rather than a matter of taste: `crates/baz-vibe/src/bin/vibe-baseline.rs`
    exists to score retrieval against a corpus of requests. Two threads.
    **The template** — `semantic::embed_text` embeds the listener's words
    verbatim, and CLAP-family text towers answer natural-sentence framing
    differently from the bare noun phrases baz's own examples are. **The arc** —
    the baseline corpus already describes `arc: [{ at, query }]`, a different
    text at different positions interpolated in embedding space, which is the
    honest version of the semantic waypoints item 55 deleted: the contour
    steers energy by position, and this would steer *meaning* by position.

    Neither ships without a scored run against the corpus. A prompt change that
    cannot be measured is a superstition.

    **Partly answered 2026-08-15 by item 72's Phase 0.** The scored run exists
    and the harness that does it is
    `crates/baz-vibe/src/bin/vibe-eligibility.rs`, over a real 5 076-track
    analysed library — `docs/design/impl/vibe-eligibility/`. What it settled:

    - **The template thread has its answer, and it is not the one this entry
      expected.** Twenty-seven candidate words were scored on how far
      appending them moves a real request's pool *towards their own meaning*.
      Instrumentation words do it — *acoustic guitar* 0.142, *synthesizers*
      0.092, *piano* 0.091, the last two also concentrating genre by 3.5–4.1×.
      Mood and movement adjectives mostly do not: they displace the pool
      heavily (0.45–0.83 Jaccard) and pull it almost nowhere. **Appending an
      adjective to a five-word request scrambles the embedding rather than
      steering it**, which is a fact about the template that no amount of
      phrasing fixes, and it is why design 21's third chip row does not ship.
    - **The arc thread is untouched**, and remains the honest version of the
      semantic waypoints item 55 deleted.

    **What none of it answers** is whether the retrieval is any *good*. Every
    number above is comparative. That is `docs/design/22-vibe-implementation-plan.md`
    §0.1's blind listening ballot, it needs the owner's ears, and note 16's own
    gate says that if the semantic system does not beat the diversity-matched
    random control then the next work is engine quality rather than prompting.
