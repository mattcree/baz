# Item 21 — Contain scrolling artwork beneath the resident chrome

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

21. **Done 2026-08-14 — Contain scrolling artwork beneath the resident chrome.** Reproduce the
    intermittent state—currently cleared by a reset—and repair the shared
    invalidation, clipping or paint-order fault that lets sleeves cross over
    the app bar or bottom transport. Off-viewport content must neither draw nor
    receive input through either bar. iced 0.14's inactive-scrollbar draw path
    supplied only a logical child viewport, which image widgets do not obey;
    the shared body now owns an unconditional renderer layer plus the matching
    input/overlay viewport. A transition/resize/density stress run remained
    contained at both resident boundaries without a reset.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 — Scrolling artwork escapes over the app and bottom bars.** Recorded
  2026-08-14 from the owner's live use and queued as item 21. Treat “z-index”
  as the observed effect, not a predetermined implementation: first establish
  whether the shared collection viewport fails to clip, whether nested scroll
  content is painted after resident chrome, or whether a renderer-specific
  layer escapes its bounds. The fault disappeared after a reset, making it an
  intermittent state/invalidation investigation rather than a static layout
  correction. Establish exactly what “reset” rebuilt, then preserve the
  preceding navigation, resize, density/display changes, scrolling, artwork
  load/cache churn, renderer and chrome state in a repeatable reproducer. Cover
  every scrolling surface that can draw album or playlist sleeves,
  fast/inertial movement, all density and responsive breakpoints, and both
  native-titlebar and Baz-owned-chrome arrangements.
  Content outside the viewport between the two bars must not paint or accept
  pointer input through them. Fix the shared viewport/chrome composition rather
  than hiding the symptom with tile padding. Acceptance is same-frame evidence
  at the top and bottom boundaries plus a structural regression check that the
  clip and resident paint order remain intact across the triggering state
  transition and supported renderers. A fresh launch alone cannot close it.
  iced 0.14's `scrollable::draw` opens a physical renderer layer only while
  its cached scrollbars are active; otherwise it merely passes a viewport to
  children, and `Image::draw` ignores that logical viewport. That explains why
  widget-tree/layout transitions could expose translated sleeves and why a
  reset repaired the state. `window_frame::body_clip` now physically scissors
  the one body between both resident bars on every frame and hands the same
  intersection to update, interaction and body overlays. Search, status and
  menu dropovers are composed later and intentionally remain whole-window.
  Source regressions hold that ordering and layer call. A 39-album isolated
  run stressed dense scrolling, playlist-panel churn, Home/Library routing,
  1280→900→1280 resizing and density changes; its final top and bottom edges
  remained clean without resetting the process. Implementation evidence:
  `docs/design/impl/body-artwork-clip/`.
