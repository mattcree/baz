# The ordering of the queue — the public beta and phases A–K

> Moved verbatim from `docs/WORK.md` on 2026-12-14: the public-beta scope that
> ordered the work, the *Next* section's preamble, and each phase's heading and
> introduction. The items themselves are one brief each in this folder.

> ## The public beta remains a goal; the 2026-08-12 review now orders the work
>
> The owner, 2026-08-10: *"can we start to hone in on what a public beta would
> look like? can we trim anything ongoing/in the backlog so we can focus on
> getting that ready?"*
>
> **The bar he chose: the core loop feels complete.** Not *"it won't break"*
> (which would have cut the interface work) and not *"it looks finished"*
> (which would have pulled in the ambient surface and become a 1.0). So the
> beta promises: **you can find your music, play it, make lists of it, and
> nothing baz does loses or corrupts anything** — and the few things it cannot
> do are stated on the front page rather than discovered.
>
> The beta argument above still defines the quality bar, but the owner's live
> review on 2026-08-12 supersedes the former interface freeze. He asked to work
> through the **critical usability** issues first, then tackle **Home through
> vibe/generated playlists**. `## Next` is therefore a phased execution queue,
> not a list containing only beta blockers. Its order is authoritative after a
> context reset.
>
> **What is deliberately outside the critical-usability tranche**, recorded so
> the phases do not blur together:
>
> - ~~**The remainder of ambient `Now playing`.**~~ Completed as items 25–26:
>   the local fixed-cycle facts feed and honest single-window F11 kiosk now join
>   the cover-derived field, rotating jewel case and independently toggled
>   spectrum. The VU experiment remains explicitly removed by the owner.
> - **Vibe- or prompt-generated playlists** — the opt-in conventional sonic
>   baseline and model-swappable semantic evaluation path are now built, but the
>   owned listening evaluation and product interaction remain a whole feature
>   rather than a finish. On 2026-08-12 the owner placed
>   Home/vibe work immediately after the critical-usability tranche; that makes
>   it the next feature area, not a beta blocker ahead of those fixes.
> - **Borderless window chrome and the iced migration.** This was deliberately
>   ordered after usability and Home, and shipped as item 16 on 2026-08-14.
> - **Opus.** Closed rather than deferred: the owner's library was scanned on
>   2026-08-10 and holds **zero** `.opus`, `.ogg` or `.oga` files across
>   `~/Music` and both NAS shares. The refusal in *Known gaps* stands on its
>   own evidence and becomes a documented limitation, not a dependency
>   decision. It reopens only if a beta tester asks.
> - **Resize smoothness** — the owner's own *"lower priority"*, measured and
>   left with its numbers.
> - **An individual-record forget control.** Explicitly rejected by the owner
>   on 2026-08-10 when it was shown: deleting or moving the files is the removal
>   gesture, and baz's index should follow the filesystem. The internal
>   `forget_paths` mechanism is not permission to add a second UI workflow.
> - **The engine's remaining known gaps** — sample-accurate splices, the
>   Symphonia 0.6 upgrade, the density cache's decode size, FLAC-in-MP4's ALAC
>   label, AAC's missing gapless trim. Each is real, none is a reason a
>   listener would put baz down, and **each must appear in the README's known
>   limitations** — which is the item that converts a gap from a defect into an
>   honest promise.
>
> **The one thing that outranks this list** is unchanged: a defect the owner is
> looking at. A beta scope is not a reason to tell him his own product is fine.

## Next — authoritative execution order

When the owner says *"work through the backlog"*, begin at the first unfinished
number below. Do not ask him to reconstruct the review or choose an item. Read
the matching detailed brief later in this file, its row in `BACKLOG.md`, and
the ADR/design it names; settle ordinary implementation details from those
constraints. Complete one coherent numbered item, verify it in the dev
container, update both queue and backlog, then continue to the next safe item.
Ask only when a genuinely unrecorded choice would materially change the
product.

### Phase A — critical usability

Phase A is complete only when all twelve items are implemented and verified;
“critical usability” does not need to be redefined in a future conversation.

### Phase B — Home is the next feature area

### Phase C — make releases sustainable, then ship

### Phase D — accepted follow-on work

### Phase E — playlist creation and the 2026-08-14 UX review

### Phase F — a stated memory budget for artwork, and honest queue semantics

### Phase G — the 2026-08-14 second review pass

Ten asks, logged in one run while the owner read a running build, and recorded
before any of them was reproduced (that is the standing rule for a run of short
UI observations: capture first, diagnose second). **Each carries the diagnosis a
code read supports and nothing more** — nothing in this phase has been rendered,
measured on screen or run. Where an entry says "measured", the measurement is of
the source (a glyph's outline, a declared constant), not of a frame.

The order below is by cost and dependency, not the order he said them: 43–45 are
one file each and 44 depends on 43's strip surviving; 46–48 are contained
geometry; 49 needs a case from him before anything can be built; 50 and 51 are
reviews whose output is a design decision rather than a diff. His asks are in
`BACKLOG.md` in the order he made them.

### Phase H — the 2026-08-15 asks, recorded while Phase G was being built

Three asks arrived during the pass and are **recorded rather than started**;
each is a decision with a real fork in it rather than an edit. Their rows are
in `BACKLOG.md`.

### Phase I — the 2026-08-15 parity run

`docs/design/18-feature-parity.md` is the analysis; these are its queue, in the
order it argues for. Item 2.1 (repeat the list) shipped inside the run itself,
because a player without it is missing a floor rather than a feature.

### Phase J — the 2026-09-02 interface and quality pass

The owner asked for a review of code structure and quality with a plan and its
execution, for the backlog's remainder to be proposed on and worked, and — the
part he pressed — for the interface to be judged against the established
heuristics and improved, *"even just proportion, how things are laid out."*

**The method was the frames, not the reading.** Every item below was found by
rendering the real binary at 1600 × 900 through `docs/screenshots/capture.sh`
in the isolated harness, against the owner's own library, and measuring
pixels — and three of them had a doc comment or a passing test saying they were
already right. That is the 2026-08-23 audit's own theme (*prose standing in for
a guard*) reaching the one area that audit put out of scope: **UI/UX**.

### Phase K — the 2026-09-03 quality pass

The owner asked for the project to be made *"tight in terms of the quality and
execution … absolutely world class"*, and for the assessment to be methodical.
It was run as four independent read-only audits — baz-core against
`ENGINEERING.md`, the interface crate's health, the test suite's honesty, and
every document's claims against the files they point at — over a baseline of
the full gate, then executed in ranked order, one commit per item, each with
the full gate. What the pass found and deliberately did **not** build is in
`BACKLOG.md` under *Findings of the 2026-09-03 quality pass, not built*.

### Preamble of *Detailed briefs, later work, and genuine unresolved choices*

This section preserves the evidence and acceptance detail behind `## Next`,
plus lower-priority and truly owner-blocked work. It is **not execution order**
and a brief repeated in `## Next` is ready—not waiting for the owner. Search by
its bold title from the numbered item above.
