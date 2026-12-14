# Item 14 — Choose the beta distribution/update policy

> Moved verbatim from `docs/WORK.md` (*Next*, Phase C — make releases sustainable, then ship) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

14. **Done 2026-08-13 — Choose the beta distribution/update policy.** The owner
    chose the existing GitHub Release archives. Baz stays offline; discovery,
    download, checksum verification, replacement and rollback are explicit
    user actions. Automatic signed updating and managed stores are deferred.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Users need a safe, distribution-aware path to new baz releases; Flatpak is
  optional.** Recorded from the owner's live review on 2026-08-12; amended
  2026-08-13: the beta distributes only through GitHub Release archives. Baz
  remains offline and has no updater; the listener chooses when to download a
  new Baz archive and replace the prior one after checking its published
  SHA-256. The current release pipeline already creates direct Linux, Windows
  and macOS archives. Do not let the
  existing Flatpak manifest choose the distribution strategy by inertia.
  Compare a first-class direct installer/updater and Linux formats such as
  AppImage or native packages with Flatpak/store channels. Split release
  discovery from installation: a managed build delegates to its actual owner
  and never self-overwrites, while a direct install needs a signed, verified,
  atomic update path with user-controlled restart and preservation of config,
  library data and playlists. This deliberately reopens baz's “no network at
  all” promise, so checking needs explicit policy rather than silently phoning
  home. An available update can use the pending notification bell; network
  failure stays non-disruptive. *Needs later: priority and a research/design
  spike choosing supported formats, install-origin detection, stable/prerelease
  channels, metadata/cadence/consent, signing and platform installers,
  package-manager handoff, rollback/restart, and database downgrade safety.
  The beta deliberately stops at manual replacement. Any later automatic
  update path requires a separately approved signed external-updater design;
  a notification or GitHub link alone must not be described as automatic
  update support.*
