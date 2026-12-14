# Item 32 — Add the built-in Favourites playlist and track hearts

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

32. **Done 2026-08-14 — Add the built-in Favourites playlist and track hearts.** Persist
    membership as durable library data with explicit move/missing-root
    semantics; pin the non-renamable/non-deletable built-in in Playlists and
    add one shared outline/filled heart action to every track-row consumer.
    Toggling never starts playback or edits the list currently on screen.
    Favourites is now pinned ahead of every saved list and opens as its own
    non-renamable, non-deletable playlist page. Schema v10 stores a stable
    song identity derived from musical tags while retaining missing members;
    moved or remounted songs reattach, alternate editions de-duplicate, and
    wholly untagged files deliberately fall back to their native path. One
    shared named heart control appears on album, search, queue, saved-list,
    Manual-draft, Vibe-review and Favourites rows, plus the sounding library
    track's title line on Now Playing. A same-named imported file remains
    untouched on disk but cannot replace or duplicate the built-in.
