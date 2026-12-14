# Item 7 — Stop the Recent-row sounding pip from reflowing text

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

7. **Done 2026-08-12 — Stop the Recent-row sounding pip from reflowing text.**
   Every expanded row now reserves a far-trailing lamp slot and the same fixed
   146 px measure for both lines. Long album and playlist strings use measured
   end ellipses; playback changes ink without moving row geometry.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **The sounding pip must trail a Recent row without reflowing its text.**
  **Done 2026-08-12.** Every expanded row now carries the same six-pixel slot
  at its far trailing edge whether it is sounding or quiet. Both title and
  metadata share the exact 146 px boundary left by the existing sleeve,
  padding and gaps; each is fitted with its actual bundled face and ends in an
  ellipsis when necessary. The sleeve/text origins and 64 px row pitch are
  unchanged, and the collapsed lane keeps its existing card treatment.
