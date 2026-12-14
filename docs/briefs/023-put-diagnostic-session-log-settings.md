# Item 23 — Put the diagnostic session log in Settings

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

23. **Done 2026-08-14 — Put the diagnostic session log in Settings.** Capture Baz's
    existing tagged runtime diagnostics in one bounded in-memory stream while
    preserving stdout/stderr for development, then expose that stream under a
    Debug section. Do not duplicate the notification bell's listener-facing
    event history or create an unbounded/private path-bearing disk log. The
    existing tagged console calls now also enter a 256-line process-local ring;
    Debug shows newest first with elapsed time and an explicit no-disk promise.
    Release Windows therefore gains diagnostics without restoring a console.
