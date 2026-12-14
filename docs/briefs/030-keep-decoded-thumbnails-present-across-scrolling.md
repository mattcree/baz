# Item 30 — Keep decoded thumbnails present across scrolling

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

30. **Done 2026-08-14 — Keep decoded thumbnails present across scrolling.**
    Artwork that reached a visible target is retained for the session rather
    than falling into the 64-entry speculative LRU, so scroll-away/return never
    turns it back into a gradient. One complete wall/page/chrome target snapshot
    now feeds the scheduler; panel-open, Home Continue and stale-density retry
    gaps are closed. The transition regression traverses 810 displayed covers
    and returns intact. On the owner's 393-album / 8,602-track index, full Dense
    session retention is capped at 60.0 MiB CPU RGBA; iced trims device textures
    to current renderer hits. Balanced/Spacious and the 800-album synthetic
    ceilings are recorded in the implementation evidence.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 — Keep thumbnails present while scrolling away and back.** Recorded
  2026-08-14 after the owner reported that thumbnails still unload themselves
  while moving around the collection and queued as item 30. Item 20's cache split
  is locally correct but its acceptance test is too static: it pins one wall,
  chrome and page set, churns unrelated IDs, and never scrolls a displayed
  record out of and back into the target set. `ThumbCache::reconcile` moves a
  departing handle into a 64-entry recent LRU immediately. In Dense, a few
  rows can displace it; returning then exposes the gradient while the
  two-worker scheduler reads and decodes the prepared image again. Rapid
  scrolling continually replaces queued foreground work while the two old
  blocking decodes cannot be cancelled, increasing that visible interval.

  Three related lifecycle holes are confirmed and belong in the same repair:
  opening the floating playlist panel is absent from `art_mark`, so its
  collages may remain unpinned until another scroll invalidates the mark;
  Home's Continue band reads `shelf.thumb` but its resumed album is absent from
  `home_art`; and a too-small decode completing after density grows calls
  `ThumbJobs::focus([id])`, replacing the rest of the visible foreground queue
  with one retry. Centralize the complete current-target snapshot rather than
  relying on three independently replaced sets and incidental invalidation.

  Acceptance must exercise transitions, not a static cache: display set A,
  travel through more than 64 distinct covers, and return to A at ordinary and
  fling speed; open and close the panel without changing place/lane stamps;
  restore Home with a silent Continue record; change to a looser density with
  both decode slots occupied; and repeat on the Library, Playlists, saved and
  unsaved playlist pages, Artist, Home, lane, bottom bar and panel. Artwork
  already shown during the process must never be replaced by a gradient solely
  because of scrolling. Newly encountered artwork may retain its honest
  in-flight placeholder. Record peak decoded CPU memory, renderer allocations,
  reload count and time-to-first-present at Dense/Balanced/Spacious on the
  owner's 8,602-track library plus the existing 800-album synthetic sweep;
  use those measurements to choose session retention or an equivalent stable
  renderer-backed design. The regression must fail the current 64-entry
  scroll-return implementation and cover every missing nomination above.
  The shipped lifecycle retains only handles that reached a current target;
  speculative completions remain in the 64-entry LRU. One scheduler snapshot
  covers wall/page/chrome targets, including the panel and Home Continue, and
  density retry prepends without replacement. The 810-cover transition test
  returns to its first 18 without a reload. The owner's 393 real albums cost at
  most 60.0 / 124.3 / 153.5 MiB at Dense/Balanced/Spacious; iced trims device
  textures to current renderer hits. Evidence:
  `docs/design/impl/scrolling-thumbnail-retention/`.
