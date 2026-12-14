# Item 26 — Finish the designed single-window kiosk mode

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

26. **Done 2026-08-14 — Finish the designed single-window kiosk mode.** F11
    toggles the sole window between windowed and current-monitor fullscreen in
    every place, even while search has focus. Move Baz to a second display
    first and that display becomes the kiosk. Escape exits fullscreen before
    peeling any content or navigating away. This uses iced's native window
    mode, creates no coupled second window, and makes no monitor-enumeration
    claim the toolkit cannot keep.
