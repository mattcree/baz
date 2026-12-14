# Item 16 — Upgrade to iced 0.14 and make baz's app bar the default window chrome

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

16. **Done 2026-08-14 — Upgrade to iced 0.14 and make baz's app bar the
    default window chrome.** A six-logical-pixel inside-edge band dispatches
    all eight upstream resize directions; drag, maximise, system menu and
    window controls remain, with `BAZ_NATIVE_CHROME=1` as a diagnostic escape.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 — borderless window chrome and iced 0.14.** The app bar
  now owns the window by default, including its minimise/maximise/close
  controls. A six-logical-pixel band inside every edge and corner spends
  upstream `window::drag_resize` in all eight directions and is disabled while
  maximised; the rest of the band retains drag, double-press maximise and the
  desktop system menu. `BAZ_NATIVE_CHROME=1` restores platform decorations for
  comparison and diagnostics. All five custom widgets, the jewel-case shader,
  boot/subscription APIs and the Linux zbus stack moved with iced 0.14; the
  obsolete `rustybuzz` advisory ignore is gone. iced still retains
  `ttf-parser` and `lru 0.16.4`, so the former's narrowly documented transitive
  ignore and the latter's audit note remain while Baz's own cache stays on
  fixed `lru 0.18.2`. Unit tests cover direction/boundary routing and the
  changed child-release capture semantics. A release build rendered cleanly
  under isolated X11/Xvfb with no platform frame and the expected Baz
  controls; an isolated live Wayland launch reached the interactive window
  normally. Item 15 remains at its
  explicit public-release boundary; this work did not publish anything.
