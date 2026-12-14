# Item 11 — Move operational health behind the app-bar bell

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

11. **Done 2026-08-13 — Move operational health behind the app-bar bell.**
    The fixed app-bar bell is the sole health door; it anchors the canonical
    event panel below the bar, replaces the bottom-bar dot, and acknowledges
    transient attention on open/close. Recoverable warning/error states expose
    a safe incremental Retry, while the existing bounded five-minute rescan
    remains the automatic retry. Every skipped path and scanner reason is now
    recorded in the listener-visible event history rather than terminal-only.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Move the canonical health/event surface behind a notification bell in the
  app bar and give failures a recovery path.** Recorded from the owner's live
  review on 2026-08-12, for later prioritisation rather than implementation
  during the beta freeze. This refines the earlier status-log direction: the
  log remains the source of truth for an offline folder or other operational
  condition, but its one resident entry point moves from the current bottom-bar
  dot to a notification bell in the app bar. Put it in the application zone
  beside Settings, reserve its hit box in every place, anchor the history layer
  to it, and remove the bottom-bar indicator rather than drawing two doors.
  Important/unread red status may briefly pulse or use a restrained badge; a
  standing condition must not cause permanent animation. Recoverable events
  carry `Retry`, bounded automatic exponential backoff, or both, and recovery
  resolves the existing condition and returns the bell/summary to good rather
  than accumulating duplicates. The existing five-minute periodic rescan
  already retries offline roots coarsely, so first decide whether to expose it,
  add targeted immediate retry, or replace it with per-condition scheduling.
  *Needs later: priority; bell/read/severity states and acknowledgement; panel
  placement and narrow-width app-bar tenancy; the canonical event/condition
  model; safe retry classes; manual/automatic and backoff/cap/reset rules; and
  what Settings retains once status owns runtime health.*
- ~~**Where does a listener find out which files were skipped?**~~ **Closed.**
  Each failed path/reason enters the bounded canonical health history behind
  the app-bar bell, and the full tagged scan diagnostic also appears in
  Settings → Debug—including packaged Windows, which has no console. The
  Zappa failure that motivated this no longer collapses into a count.

  The alternatives considered before the bell and Debug surfaces shipped:
  - **The log line alone** (what shipped). Free, honest, and invisible to the
    people the beta is for.
  - **A readout in Settings** — *"14 files could not be read"*, expanding to
    the list with each file's reason, beside the *last scanned* line that is
    already there. This is the recommendation: Settings is where a scan's
    other facts live, the skipped set is small and already in hand at the end
    of a pass, and it costs one `ScanUpdate` field carrying the paths instead
    of a count. Nothing about it is a modal, which is the rule
    `crates/baz/src/scan.rs` exists to keep.
  - **Something on the wall.** Refused unless he asks: a record baz could not
    read is not a record, and drawing a placeholder for one puts a thing you
    cannot play in the one place everything is playable.

  *Needs: Settings readout, or is the log line enough for the beta?*
