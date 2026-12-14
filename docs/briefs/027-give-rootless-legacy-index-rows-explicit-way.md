# Item 27 — Give rootless legacy index rows an explicit way out

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

27. **Done 2026-08-14 — Give rootless legacy index rows an explicit way out.**
    Settings' existing `Outside held folders` reading now offers `Review
    unheld paths`, shows every exact rootless path and requires `Remove from
    index | Keep`. Confirm uses the same transactional `forget_paths` and v9
    first-seen tombstones as folder removal; audio files, playlists, listening
    history and the current run stay untouched. The wall and artwork state
    rebuild after removal. A new read-only core projection keeps count and
    preview over one definition.
