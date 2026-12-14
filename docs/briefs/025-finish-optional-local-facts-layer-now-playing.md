# Item 25 — Finish the optional local facts layer on Now Playing

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

25. **Done 2026-08-14 — Finish the optional local facts layer on Now Playing.**
    A fourth independent persisted visual control enables a one-line local
    feed. It cycles in the design's fixed value order through only facts the
    sounding file actually has, resets on track change, advances on press or
    every 20 seconds, and owns no clock outside visible Now Playing. History,
    artist collection count, full engine-reported signal path, encoding/size,
    playlist provenance, release tags and track position are eligible; missing
    analysis is absent rather than guessed. `PlayRecorded` refreshes the
    ledger snapshot so the same session's count is current. The feed remains a
    flat archivist's note—no streaks, rankings, congratulations or totals.
