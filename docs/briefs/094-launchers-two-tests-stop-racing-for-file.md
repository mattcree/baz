# Item 94 — the launcher's two tests stop racing for the file they exec

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

94. **Done 2026-09-02 — the launcher's two tests stop racing for the file they
    exec.** The recurrence `BACKLOG.md` asked for before chasing either CI
    flake. `ETXTBSY`: both tests copy `baz-boot` and execute the copy
    concurrently in one process, and a fork holds the other test's open write
    descriptor across its own exec. Serialising copy-through-to-exit closes the
    window; eight consecutive full-workspace runs, clean.
