# Item 22 — Align sticky section headers with their grouped content

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

22. **Done 2026-08-14 — Align sticky section headers with their grouped content.** Remove the
    excess left inset in the shared sticky bar without changing its full-width
    field; its visible heading edge must stay aligned before and after it sticks
    across Artists and every other consumer. The pinned layer was centered in
    the outer wall while the ordinary grid was centered after the 112 px
    rail/scrollbar reservation, producing an exact 56 px rightward jump. The
    full-width pinned field now reserves that same right lane before centering
    its block. All six group keys, 900/1280/1920 widths and every density share
    the corrected edge and unchanged vertical hand-over.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 — Sticky section bars sit too far right.** Recorded 2026-08-14 from the
  owner's live use and queued as item 22. Measure the shared sticky-header
  component's visible heading edge against the content it labels rather than
  assuming the container edge is the ink edge. Audit Artists and every other
  grouped wall using it at all density and responsive breakpoints, in both its
  ordinary and stuck positions; scrolling into the sticky state must not create
  a horizontal jump. Preserve the intended full-width background, clipping and
  interaction geometry. Fix the shared alignment token/composition rather than
  introducing a page-specific negative margin. Acceptance is same-viewport
  captures with measured content and heading edges for every consumer in both
  states. The ordinary header lived inside the scrollable's content measure,
  which excludes `WALL_RESERVE` (108 px rail plus 4 px scrollbar), while its
  full-width pinned twin centered against the outer wall. The sticky state
  therefore shifted right by exactly half that reservation: 56 px. The pinned
  band still paints the complete wall but now spends the same 112 px as right
  padding before centering its header block. A geometry regression sweeps the
  696/900/1280/1920/2560 widths at all four density steps; real 900, 1280 and
  1920 renders exercised A–Z, Artist, Year, Genre, Added and Played. Ordinary
  and stuck ink now retain one left edge, with no page-specific offset and no
  change to the vertical hand-over. Evidence:
  `docs/design/impl/sticky-header-alignment/`.
