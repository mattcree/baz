# Item 3 — Make deliberate playback land correctly

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

3. **Done 2026-08-12 — Make deliberate playback land correctly.** Every
   explicit or double-click album start uses one start-and-show path. It arms
   the destination only after both queue and Play commands are accepted, then
   opens Now Playing on a matching `TrackStarted`; empty, exhausted, refused
   and closed-engine starts stay put.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **`Play album` should open Now playing after playback starts.** Recorded from
  the owner's live review on 2026-08-12. This reverses the current source-level
  rule and test that Resume is the only play gesture which navigates. The
  transition must follow a successful start—not an empty queue, refused command
  or closed engine—and should be expressed as a shared start-and-show path so
  the playback request and destination cannot disagree. **Done 2026-08-12:**
  command acceptance arms the destination and a matching `TrackStarted` spends
  it. `QueueEnded` and engine closure cancel it; explicit Play, search album
  Play and item 1's album activation all share the route.
