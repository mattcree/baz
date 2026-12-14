# Item 114 — a crossfade crosses every seam

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

114. **Done 2026-09-03 — a crossfade crosses every seam.** *(The owner:
    "does crossfade even work? I have it enabled and it doesn't seem to do
    anything … surely it should take effect between all tracks.")* It
    worked exactly as ADR-0044 §2 decided — between records, never inside
    one — which is why an album gave him nothing to hear. His call: the
    setting means every seam, a record's own included; `vm::fade_seams`
    answers `true` at every seam but the last, the ADR carries the
    amendment and what it costs (a live record's continuous seams fade
    too), and the three sentences that said *between records* say so. The
    engine is untouched and its overlap tests stand. *"Probably this needs
    to be toggled on somewhere near controls"* is recorded in `BACKLOG.md`:
    the transport has no mark for it in the sheet, and that is a drawing.
