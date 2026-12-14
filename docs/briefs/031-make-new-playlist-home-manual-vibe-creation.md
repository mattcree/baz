# Item 31 — Make New playlist the home of Manual and Vibe creation

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

31. **Done 2026-08-14 — Make New playlist the home of Manual and Vibe creation.** Add a
    canonical New playlist door to the Playlists root and one resumable draft
    flow whose first choice is Manual or Vibe. Move the existing local Vibe
    composer, consent/progress and silent preview out of Home; retain a compact
    Home shortcut into the Vibe branch. Both routes converge on the same review
    and ordinary `.m3u8` save boundary. A Vibe prompt supplies a visible,
    editable default name before save. Add progressive example prompts,
    discrete energy shapes and semantic waypoints without replacing free text
    or exposing model machinery. Full interaction and state contract:
    `docs/design/17-playlist-creation-and-ux-review.md`.
    Playlists now owns the navigable, resumable creation place and its visible
    unsaved draft. Manual accepts app-bar search additions with reorder/remove;
    Vibe retains local consent, progress and silent review while adding prompt
    examples, discrete energy shapes and up to three semantic waypoints. Home
    carries only the discovery shortcut. Prompt-derived collision-safe naming
    is editable before the one ordinary-file Save boundary; neither route
    starts playback. The panel's contextual New row enters the same Manual
    draft with the held tracks rather than minting an empty file.
