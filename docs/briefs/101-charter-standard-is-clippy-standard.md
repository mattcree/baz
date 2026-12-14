# Item 101 — the standard the charter states is the standard clippy enforces

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

101. **Done 2026-09-03 — the standard the charter states is the standard
    clippy enforces.** `expect_used` joins `unwrap_used`, with
    `allow-expect-in-tests`; the fourteen library `expect`s left carry
    `#[expect(clippy::expect_used, reason = ..)]`, and one — the menu's
    press handler re-proving `is_some()` by panicking — is gone. Twenty-six
    `#[allow]` escapes in baz-core became `#[expect(.., reason)]`, so an
    escape cannot outlive its cause. `history/format.rs`'s copy of the path
    codec imports `playlist/format.rs`'s; the three ring budgets declared in
    both backends are one rule in `playback/mod.rs`.
