# Item 18 — Continue the remaining briefs below and `BACKLOG.md` functional-first

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

18. **Done 2026-08-14 — Continue the remaining briefs below and `BACKLOG.md`
    functional-first.** Conservative missing-album pruning, overview playlist
    deletion, actionable/deduplicated resampling warnings and an audited,
    explicitly next-launch audio-output picker are shipped and reconciled.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 — Prune albums whose files have genuinely been removed.** Recorded
  2026-08-13 on the side of item 13; do not investigate or implement as part
  of the vibe work. First establish what the successful scanner currently
  removes and identify the cases that leave stale albums. Any automatic or
  confirmed manual pruning must require positive evidence that the owning root
  completed a successful scan: an offline/unmounted root, GVfs/SMB outage,
  permission failure or cancelled/incomplete scan is not evidence of deletion.
  Preview and confirm a manual bulk removal; update the library atomically;
  never delete audio, playlist files or history; decide how their now-missing
  references are represented; and reconcile the wall, search, selection,
  current run/provenance and artwork caches without starting playback.
  The scanner now separates its existing automatically confirmed file removals
  from absent-parent candidates produced only by completed root walks. Settings
  previews every candidate before a reversible `forget_paths` confirmation;
  unavailable/partial roots nominate nothing, and audio/playlists/history/run
  state remain untouched while the collection projections rebuild.

- **Done 2026-08-14 — Delete a saved playlist from the Playlists overview with confirmation.**
  Recorded 2026-08-13 on the side of item 13; do not implement as part of the
  vibe work. Give each saved list's overview affordances a Delete action which
  opens an explicit confirmation naming that list. Cancel is inert; confirm
  must reuse the existing move-to-trash deletion path, close transient state,
  remove the overview row and leave a sensible remaining destination selected
  without playback. Preserve the existing playlist-page action and make both
  doors invoke one behavior, including for foreign playlists.
  Delete now appears with a tile's overview actions, names its subject in the
  collection header, and becomes `Move to Trash | Keep`. Both overview and
  detail doors share `delete_id`; confirmation refreshes and selects the next
  sensible tile without playback, while cancel changes nothing.

- **Done 2026-08-14 — Warn when the active signal path resamples.** Recorded 2026-08-13 on the
  side of item 13; do not implement as part of the vibe work. Settings and the
  canonical event history should both treat active conversion as a warning,
  name source/output rates when known and explain the exact device/output or
  boundary choice that can restore a direct path. Deduplicate a continuing
  condition and clear it when conversion ends; distinguish Baz's boundary
  resampler from conversion owned by the operating-system mixer.
  Settings → Playback and the canonical event history now share one structured
  warning derived from the engine's reported chain. It names both rates and
  the device-rate or fixed-boundary remedy, includes exclusive conversion,
  deduplicates a continuing path, clears on a direct report or playback end,
  and explicitly disclaims visibility into the downstream OS mixer.

- **Done 2026-08-14 — Verify when an audio-device picker change takes effect.** Recorded
  2026-08-13 as an explicitly uninvestigated question; do not probe it during
  item 13. Later audit selection, persistence, engine reopen/command, signal-
  path event and visible selected value together, then make immediate, next-
  track or restart behavior honest and consistent and expose open failures.
  The audited path is next-launch by construction: startup alone creates the
  engine and there is no reopen command. Settings now distinguishes the
  endpoint in use by this process from the persisted next-launch selection,
  preserving the current run. Startup remains where actual engine events
  confirm the new signal path, and an endpoint open failure now appears beside
  the picker with an explicit choose-another-output-and-restart remedy as well
  as in canonical health.
