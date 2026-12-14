# Item 12 — Fix Windows GUI launch packaging

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

12. **Done 2026-08-13 — Fix Windows GUI launch packaging.** Release/package
    builds open only baz, no companion console; debug builds retain the console
    and its diagnostics. `crates/baz/src/main.rs` carries the crate-root gate
    `#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem =
    "windows")]`. The final acceptance launch of the actual packaged `.exe` on
    Windows is the owner's.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **The packaged Windows app must not open a companion command window.**
  Recorded from the owner's live review on 2026-08-12. `crates/baz/src/main.rs`
  currently declares no Windows GUI subsystem, so the executable is linked as
  a console application. Apply the GUI subsystem to packaged/release Windows
  builds while retaining the console in debug builds for developer stderr.
  User-facing failures must continue through the health/event UI; decide on an
  intentional file or Windows-native diagnostic sink before relying on release
  console output that will no longer exist. *Needs later: priority and a test
  of the actual packaged `.exe` from Explorer and Start—no terminal flash or
  persistent console—plus confirmation that debug launches retain useful
  diagnostics.*
