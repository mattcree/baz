# Item 113 — the lane keeps what it heard live across a regroup

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

113. **Done 2026-09-03 — the lane keeps what it heard live across a
    regroup.** *(The owner: "I play a song from an album and then it goes
    to the top of the recent list at the side. then I go to the library and
    select a different grouping … and suddenly the recent album disappears
    from the list at the side.")* The history snapshot is read once at
    launch; a play made since reaches the lane by event. A regroup rebuilds
    the fold from the snapshot, which dropped the live entries. They are
    folded back in, newest stamp winning, for records still on the wall; and
    the event's own lookup goes through the path index instead of walking
    every edition.
