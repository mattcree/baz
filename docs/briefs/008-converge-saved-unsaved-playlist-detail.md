# Item 8 — Converge saved and unsaved playlist detail

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

8. **Done 2026-08-12 — Converge saved and unsaved playlist detail.**
   `views::playlist_page` now owns one sleeve, breakpoint, responsive document,
   identity hierarchy, empty state, scroller and row presentation for both
   persistence states. Saved Play/Rename/Delete/counts and unsaved
   Save/cursor/remaining-time/provenance occupy named capability slots. The
   live-review follow-up also makes global search's action contextual here:
   `Add to playlist` edits the saved file on screen, while other places retain
   live-run `Enqueue`; the chooser starts unselected and visibly teaches its
   now-focus-safe arrow grammar.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Saved and unsaved playlists must be one component, not lookalike pages.**
  Recorded from the owner's live review on 2026-08-12. His observed mismatch is
  evidence that the current partial reuse is insufficient: `views::playlist`
  and `views::queue` share identity, rows and collage primitives but retain two
  top-level compositions, despite the source calling them “the same editor.”
  Later, capture both at the same viewport, inventory the drift, and replace
  the pair with one playlist-page component parameterized by state/capability.
  Saved-only rename/delete/file identity and unsaved-only Save/live-cursor/
  remaining-time behavior are legitimate slots; geometry, hierarchy,
  typography, sleeve, breakpoint, empty state and row presentation are not.
  **Done 2026-08-12.** The saved page is the reference anatomy. One
  `views::playlist_page` call now owns the collage, responsive breakpoint,
  fixed aside/table or stacked document, identity, empty state and scroller.
  The unsaved run moved its live summary into the shared facts line and Save
  into the shared acts slot; its rows now use the saved page's fixed pitch,
  artwork and Album context. Same-size before/after frames and the drift
  inventory live in `docs/design/impl/one-playlist-page/`; source guards refuse
  a private `page::view`, sleeve, breakpoint or scroll composition in either
  persistence-state module.
