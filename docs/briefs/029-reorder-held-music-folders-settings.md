# Item 29 — Reorder held music folders in Settings

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

29. **Done 2026-08-14 — Reorder held music folders in Settings.** Every root
    row now has bounded Up/Down controls beside Remove. End controls are
    visibly disabled, all movement stands down during a scan or removal
    confirmation, and a successful adjacent swap persists the exact ordered
    `music_dirs` list immediately. It starts no scan and touches no files or
    indexed rows; the next scheduled/manual scan consumes the new order.
