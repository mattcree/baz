# Item 10 — Add browser-style place history

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

10. **Done 2026-08-13 — Add browser-style place history.** Top-left Back and
    Forward arrows, with Alt+Left/Right accelerators, walk an in-session
    `Place`-identity history; normal branch semantics, duplicate suppression,
    safe missing-subject fallback and stable disabled states are covered by
    tests. They are explicitly page navigation, not track transport; opening
    or dismissing search creates no entry.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Browser-style Back and Forward in the app bar.** Recorded from the owner's
  live review on 2026-08-12, with Spotify's top-left navigation arrows as the
  interaction reference. These navigate places/subjects, never playback
  tracks. This is a deliberate reversal of `place.rs`'s current model: places
  replace each other, no history exists, and Back is a total function that
  always returns Library. It also reopens ADR-0040's closed app-bar tenancy and
  its identity-only top-left zone. Begin later from ordinary browser semantics:
  Back/Forward walk visited entries, a new branch after Back drops the forward
  branch, revisiting the current identity creates no duplicate, and each arrow
  has a stable disabled state. *Needs later: priority; whether an entry stores
  only `Place` or query/scroll/local state too; how Esc, breadcrumbs and resident
  destinations interact with history; placement beside or instead of the baz
  mark; and whether Alt+Left/Right plus mouse navigation buttons ship with the
  visible controls.*
