# Item 9 — Converge the Playlists root with Library

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

9. **Done 2026-08-13 — Converge the Playlists root with Library.** Library and
   Playlists now draw through one collection scaffold: the same right-hand
   rail stack, edge scrollbar, rail lane, grid/density geometry and tile
   selection grammar. The playlist rail projects `A–Z` under alphabetical
   order and elapsed `Date created` / `Played` buckets under chronological
   orders, with unavailable creation dates and never-played lists stated
   separately and inert absent buckets retained.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **The Playlists collection should be the Library wall with playlist data,
  including its right-hand rail.** Recorded from the owner's live review on
  2026-08-12; “Playlists page” here means the saved-playlist root. It currently
  borrows `shelf::Grid` but owns a separate top-level scroll/virtualization/tile
  composition and has no index rail, so visual similarity is convention rather
  than structure. Later extract/use one collection scaffold for viewport,
  gutters, density, virtualization, scrollbar, selection/hover grammar and the
  right rail, parameterized by album versus playlist items and their grouping.
  This decides ADR-0024's deferred playlist-rail question in favor of having
  one. *Needs later: priority and rail semantics for `Date created` and `Played`
  ordering—date/recency buckets, or a rail present only for `A–Z`; never an
  alphabetical rail whose jumps disagree with the visible order.*
