# Item 1 — Unify selection and activation

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

1. **Done 2026-08-12 — Unify selection and activation.** One shared content
   selection now covers album, playlist and implicit-list tiles plus album,
   search, playlist and queue rows: one click highlights, a second matching
   click activates, and labelled Play/Open controls remain direct. Enter
   activates the current selection outside search; Space remains transport.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Single click selects; double click plays.** Recorded from the owner's live
  review on 2026-08-12 as a product-wide content interaction rule. One ordinary
  click must only select and visibly highlight the album, playlist or playable
  row; activation requires a double click. This reverses the present mix of
  one-click navigation and one-click row playback, as well as the earlier
  removal of wall double-click-to-play. Build one selection/activation state
  machine rather than per-view timers. The explicit `Play album` ask above
  suggests labelled Play controls remain one-click commands; confirm that when
  this is designed. *Needs later: priority and a complete surface matrix—what
  single-click selection does to detail navigation; album/playlist/implicit
  tiles; album, saved-list and unsaved-run rows; keyboard activation; touch;
  queue jump semantics; and existing explicit hover Play controls.*
