# Item 37 — a stated memory budget for artwork, and the scheduler repair beside it

> Moved verbatim from `docs/WORK.md` (*Next*, Phase F — a stated memory budget for artwork, and honest queue semantics) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

37. **Done 2026-08-14 — a stated memory budget for artwork, and the scheduler
    repair beside it.** Two halves, in one change because they are one
    subject: how much decoded artwork baz holds, and why the artwork it holds
    does not reach the screen.

    **The repair.** `ThumbJobs::focus` drains the foreground queue and re-adds
    only its argument — that is what a re-aim is, and it is right.
    `request_target_thumbs` was handing it a **delta**, the targets neither
    cached nor already queued, so a re-aim over an unchanged viewport passed
    the empty set and the replace threw the queue away and put nothing back.
    On an untouched cold start that happens twice (iced emits `Scrolled` when
    the scrollable measures its real bounds, and `WindowResized` when the first
    resize lands) and nothing re-queues afterwards. Measured on a fresh
    25-album library at 1280 × 860 with no interaction at all: **2** decodes
    completed in 15 seconds and four frames pixel-identical with every cover a
    gradient; after, **8** — the whole visible wall. A warm resize shows no
    gradient flash and re-decodes nothing.

    **The budget.** The owner: the tiered art machinery *"was introduced to try
    to keep RAM usage down but we never specified a sensible limit."* The gap
    was specific — the **retained** tier was a `HashMap` with no bound at all
    except the size of the indexed collection, so every figure this project
    published was a measurement of what that came to on his 393 albums, and a
    5,000-album library retained over two gigabytes with nothing saying so.
    `THUMB_BUDGET_BYTES` is **160 MiB**, chosen against the collection the
    feature exists for (393 albums at Spacious is 153.5 MiB, so his whole
    collection stays retained at every density) and the smallest 32 MiB step
    that clears it. `SPECULATIVE_BUDGET_BYTES` **25 MiB** is what the tier's
    long-standing 64 entries already cost at the largest edge, and
    `THUMB_CACHE_ENTRIES` is **derived** from it back to 64 — the decision
    moved to the side of the equation that can be argued with, and no
    behaviour changed. With the hero and artist tiers, **170 MiB is all of
    baz's decoded artwork**, which item 39's Debug readout now lets a listener
    check against the real resident set.

    `retained` is an LRU now, so "least recently visited" is a real ordering;
    `trim_to_budget` drops speculative art first, then the least recently
    visited retained art. The **resident tier is exempt** — a visible sleeve
    turning back into a gradient is what the tier exists to prevent — and that
    hole is stated rather than assumed: the widest supported window pins
    51 MiB at its worst density, a third of the budget, asserted at a 2×
    margin. An earlier draft of that assertion claimed two orders of magnitude
    and was wrong, which is why the figure is a measured table.

    Evidence and both harnesses: `docs/design/impl/art-memory-budget/`.

    **The brief it was built from**, kept because its diagnosis was exact and
    its reproduction is the harness that shipped: recorded 2026-08-14 from the
    owner's
    clarification that the tiered art machinery was introduced to keep RAM
    usage down — with **no sensible limit ever specified** — and from the
    headless audit that reproduced his *"images do not load until an
    interaction"* symptom. The published budgets (60.0 / 124.3 / 153.5 MiB
    CPU RGBA at Dense/Balanced/Spacious on his 393-album index) are
    **measurements** of the current shape, not a budget that shape was chosen
    to meet. The audit's concrete defect: `App::request_target_thumbs`
    (`app.rs:9467`) hands `ThumbJobs::focus` (`app.rs:7338`) only a *delta* —
    ids that are neither cached, queued, nor in flight — while `focus` drains
    the whole foreground queue and re-adds only its argument. iced reliably
    emits `Scrolled` (and `WindowResized` on resize) once the scrollable
    measures real bounds after the first layout, so at cold start the visible
    batch queued by the scan drain is **discarded before the two-worker
    trickle can consume it**; only the ≤2 in-flight decodes survive, and the
    wall idles with gradients until a scroll re-queues the dropped ids. Fix:
    feed `focus` the complete current target snapshot — drop only the
    `thumb_jobs.contains(id)` exclusion (keep `touch` and `no_art`), since
    `focus` already skips in-flight ids and `queued.insert` is idempotent —
    and in the same change specify the memory budget and derive the LRU depth,
    densities and retention from it rather than the reverse. Evidence:
    headless `BAZ_MSG_LOG`/`BAZ_PERF_LOG` run — second 1 shows `Scrolled 2 ·
    ThumbLoaded 2` then silence; `BAZ_PERF_LOG` stops at `queued=0 in-flight=0
    completed=2`; six frames over 12 s are pixel-identical (`AE=0`); the first
    wheel-click re-queues and decodes 3→8.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 as item 37 — state a real memory budget for decoded artwork
  and repair the thumbnail scheduler's replace semantics.** The brief is kept
  below because its diagnosis was exact and its reproduction is the harness
  that shipped (`docs/design/impl/art-memory-budget/`); both halves and both
  acceptance criteria are met. Recorded 2026-08-14. The owner's words: the
  tiered art machinery — the resident wall/page/chrome union, the 64-entry
  speculative LRU, the two-worker `ThumbJobs` queue and the density-aware decode
  edge — *"was introduced to try to keep RAM usage down but we never specified a
  sensible limit."* Every published figure (60.0 / 124.3 / 153.5 MiB CPU RGBA
  at Dense/Balanced/Spacious on his 393-album index) is a **measurement of the
  resulting shape**, not a budget the shape was designed to meet. Item 37 must
  therefore do two things in one coherent change.
  1. **State the budget.** A chosen product limit (e.g. decoded RGBA resident +
     speculative bytes, proportional to the visible wall with a hard cap) from
     which the LRU depth, density decode edges and retention policy are
     **derived**, with the derivation asserted in `theme.rs` or the art module
     as existing measurements are. The owner's 393-album collection at full
     Dense retention measures 60.0 MiB; the budget line should be an explicit
     decision the owner can see, not an emergent property of `lru 0.18.2`'s
     capacity constant.
  2. **Repair the scheduler's replace semantics.** `App::request_target_thumbs`
     (`app.rs:9467`) collects `wanted` as ids that are *neither* cached
     (`touch`) *nor* queued/in flight (`thumb_jobs.contains`) *nor* known
     artless (`no_art`), then hands that delta to `ThumbJobs::focus`
     (`app.rs:7338`), which **drains the entire foreground queue and re-adds
     only its argument**. So every re-aim that runs while jobs are merely
     queued discards them. That is exactly what iced does at cold start: once
     the scrollable measures its real bounds it emits `Scrolled` (and
     `WindowResized` when a resize lands), each handler recomputes the visible
     range, and the last one flushes the freshly-queued batch before the
     two-worker trickle can consume it. Only the ≤2 already-in-flight decodes
     finish; the wall idles with gradients until an interaction re-aims a range
     that now includes ids that were dropped, at which point they are queued
     again and decode. **The fix** is to feed `focus` the complete current
     target snapshot rather than the delta: remove only the
     `thumb_jobs.contains(id)` exclusion in `request_target_thumbs` (keep
     `touch` and `no_art`), because `focus` already skips in-flight ids and
     `queued.insert` is idempotent — drain-then-re-add then preserves queued
     work. `request_thumbs` (page) and `request_thumbs_for` (chrome) flow
     through the same function and receive the same repair; the
     `last_requested` range guard stays as the dedupe for identical re-aims.
     The density retry that prepends one id must not regress to replacing the
     queue — item 30's shipped contract.
  **Evidence of the defect** (headless, no interaction, 1280×860, Balanced,
  fresh 25-album fixture, `BAZ_MSG_LOG=1 BAZ_PERF_LOG=1`): second 1 carries
  `FirstFrame 2 · Scrolled 2 · ThumbLoaded 2 · ScanTick 1 · …` and then **zero
  messages for 8+ seconds**; `[art] thumb … cache=2 resident=2 … queued=0
  in-flight=0 completed=2 peak=2` and nothing further; six screenshots at
  2…12 s are pixel-identical (`AE=0`) with bright cover pixels constant at
  1625; the first wheel-click re-aims the dropped ids and decodes rise to 8
  with the covers appearing. The reproduction method is fully scriptable; keep
  the harness in the implementation record `docs/design/impl/art-memory-budget/`.
  **Acceptance:** a cold start on a fresh library decodes the whole visible
  wall without any interaction within the time the existing concurrency bounds
  imply; a warm resize emits no gradient flash; the 810-cover transition
  regression still holds; and the budget is a stated, asserted, documented
  number rather than a measured coincidence.
