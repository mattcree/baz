# Item 2 — Build the app-bar search dropover

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

2. **Done 2026-08-12 — Build the app-bar search dropover.** The sole full well
   now lives in the app bar and type-anywhere opens ranked Tracks and Albums
   over the unchanged place in one virtualized scroll/selection surface.
   Up/Down clamp and reveal, Left/Right choose track `Play | Enqueue`, Enter
   confirms, and Esc/click-outside clears and dismisses. The lane, narrow
   strip and Library-body search presentations are gone.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Typing should reveal a keyboard-navigable search result/action chooser.**
  Recorded and refined during the owner's 2026-08-12 live review. A
  type-anywhere query opens a bounded dropover from the app-bar well over the
  current place; it does not navigate to Library or alter history. Tracks and
  Albums are the primary sections in one continuous, optionally virtualized
  scroll surface—no eight-track cap, separate wall scroller or nested trap.
  Up/Down select, reveal and highlight a result across the section boundary;
  Left/Right select `Play` or `Enqueue` for that track, and Enter executes the
  selected action. Merely moving selection cannot play or enqueue anything;
  enqueue means append to the current run without replacing it or starting
  playback. This mode contextually owns the arrows that currently control
  volume vertically and seek horizontally, while those transport bindings stay
  unchanged outside result selection. Do not steal Left/Right caret movement
  while the query field itself is active: define an explicit handoff between
  editing and result navigation. Share the pending click-selection highlight
  model rather than creating a search-only visual state. *Needs later:
  priority; dropover geometry/virtualization; default track action; album
  activation; Enter/Esc/click-outside and post-action behavior; clamp/wrap;
  selection reset/auto-scroll as ranking changes; no-result handling; and
  whether any result type beyond Tracks/Albums earns admission.* **Done
  2026-08-12:** Play is the default; movement clamps; reranking selects the
  first answer; selected rows auto-scroll; Enqueue keeps the chooser open;
  Play and Open complete it; Esc/click-outside clear rather than hiding a live
  query; Albums retain Play/Open and the shared selection/double-activation
  grammar. No secondary result type was admitted.

- **Move the one full search well into the app bar.** The owner settled the
  earlier maybe on 2026-08-12: *"I think we should move the search up into the
  top bar"*. Remove the lane well and narrow Library-strip copy rather than
  adding another road. The former layout blocker no longer exists: resting
  library totals now live on Home and the live match count sits inside the
  field, so the 232 px well plus seam fits the bar's measured 304 px slack.
  Type-anywhere focuses this resident `Search library` field without changing
  place; its non-empty state anchors the scrollable Tracks/Albums dropover over
  whatever page remains beneath it. This supersedes the current
  `reach_the_well` navigation to Library while retaining library-wide scope.
  *Needs later: priority and a minimum-width
  app-bar composition with Back/Forward, density marks, notification bell,
  Settings and conditional window controls; sufficient borderless drag region;
  responsive behavior that never duplicates/hides a standing query; and tests
  that place/width changes preserve query, selection, count and clear action.*
