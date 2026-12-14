# Item 24 — Split live-run insertion into Next and End

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

24. **Done 2026-08-14 — Split live-run insertion into Next and End.** Search and every matching
    live-run route must offer insertion immediately after the cursor or at the
    run's end, preserve order under repeated insertions, start no playback, and
    collapse to one honest action when no run makes the distinction real. An
    existing run exposes `Play | Next | End`; an empty run exposes
    `Play | Enqueue`, and saved playlists retain `Play | Add to playlist`.
    Consecutive Next presses keep press order. A new absolute
    `UpdateQueueNext` edit forces one successor even under shuffle while
    preserving the remaining pass and never starting or interrupting audio.
