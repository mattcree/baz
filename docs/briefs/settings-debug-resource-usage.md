# Show baz's own RAM and CPU usage in Settings → Debug

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices* on 2026-12-14.

- **Show the app's own RAM and CPU usage in Settings → Debug.** Recorded from
  the owner 2026-08-14, who asked it be **backlogged** as a resource-usage
  feature: show how much RAM/CPU baz is using, in the debug menu. The natural
  home is the Debug section item 23 built, which already carries the bounded
  256-line session log and is unambiguously a developer surface. What "how much
  RAM/CPU" means needs the two readings kept apart: **memory** is the process's
  resident set size (and, where cheap and honest, the decoded-art share — the
  very number item 37's budget decision is about), and **CPU** is a sampled
  figure (e.g. process CPU time over a wall-clock interval) rather than a raw
  instantaneous percentage that cannot be trusted. Both should be sampled only
  while the Debug place is visible and should read like measurements, not
  listener-facing health facts; there is no room for a live plot or a
  continuously ticking redraw. *Needs later: priority; whether the readings
  join the bounded ring on each fresh draw or render from the process itself;
  the per-platform source of truth (Linux `/proc/self/status` `VmRSS` and
  `/proc/self/stat`; Windows and macOS equivalents) with a Linux-first test;
  and a deterministic way to assert the readout renders real values.* Cross-
  referenced from BACKLOG.md's asks table.
