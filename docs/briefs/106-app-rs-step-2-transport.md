# Item 106 — `app.rs` step 2, first slice: the transport family is `app/transport.rs`

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

106. **Done 2026-09-03 — `app.rs` step 2, first slice: the transport family
    is `app/transport.rs`.** `update_transport`, `update_needle`,
    `update_volume`, `update_replay_gain`, their four `send_*` seams,
    `persist_volume`, `VOLUME_WHEEL_SETTLE` and `command_for` — 224 lines,
    verified verbatim against the previous revision by extracting the same
    five spans from `HEAD` and finding each unchanged in the new file; the
    `pub(super)` on each method and the module path on one doc link are the
    whole diff. `app.rs`: 13 048 → 12 806 lines. Frames were not re-taken
    for this step: a textual move of non-view code, proven byte-identical,
    is a stronger statement than pixels about a change that touches no
    drawing. The remaining sub-machines keep the order in `BACKLOG.md`.
