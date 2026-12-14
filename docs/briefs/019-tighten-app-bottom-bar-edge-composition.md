# Item 19 — Tighten the app and bottom-bar edge composition

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

19. **Done 2026-08-14 — Tighten the app and bottom-bar edge composition.** Re-measure and reduce
    their gutters without compromising hit targets or the rail/scrollbar law;
    enlarge and correctly hang the app mark, and equalize the bottom-left
    artwork block's x/y padding.
    Resident chrome now uses its own compact edges: 16 px app-bar ink with a
    24 px mark and resize-safe trailing targets, and a derived 14 px bottom
    edge that equals the centred 52 px sleeve's vertical inset. The 696 px
    floor retains 96 px of app-bar slack; collection rail/scrollbar geometry
    is unchanged. Isolated 1280 and 1920 renders verified both ordinary and
    playing states; ADR-0040 and the implementation record carry measurements.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 — Tighten the top and bottom bars' edge composition.** Recorded 2026-08-13.
  The Settings cog still reads too far in from the right, and the application
  mark is both too small and too far from the left edge. The bottom bar's
  left-hand artwork also has unequal padding: its x inset visibly exceeds its
  y inset. Treat these as one measured edge-composition pass, not three local
  nudges: preserve control hit targets, the app bar's conditional window
  controls, and the wall rail/scrollbar relationship. The resulting bar
  gutters should be deliberately shared or deliberately different with the
  reason and measurements recorded; the artwork block must have equal x/y
  padding. See item 19 and ADR-0040's existing gutter amendment.
  The app bar now places ink 16 px from each edge, grows the application mark
  to 24 px and keeps trailing hit targets clear of the six-pixel resize band.
  The bottom bar spends the centred 52 px sleeve's exact 14 px vertical inset
  horizontally too. The two-pixel difference is deliberate and documented;
  collection geometry is unchanged, and isolated same-size renders verified
  both widths plus the playing state.
