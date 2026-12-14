# Item 34 — Make playlist/search/cover interactions state their scope

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

34. **Done 2026-08-14 — Make playlist/search/cover interactions state their scope.** Give
    Playlists the Library's basic section-header hierarchy; strengthen the
    hovered album-cover action; add Left/Right `Play | Open` selection for
    album search results; rename live-run insertion to `Add next | Add to end`;
    derive two-line search height from its typography; and give artist/album
    links on playlist rows the correct cursor, focus and activation grammar.
    Playlists now introduces its collection with the shared section-rule
    hierarchy beneath the common place strip. Selected album sleeves expose a
    clamped Play/Queue/Open keyboard axis whose selected veil row gains a
    persistent field and rule; album search similarly exposes Play/Open and
    Enter spends the visible choice. Live-run search verbs now say `Add next`
    and `Add to end`, its row height is exactly body line + metadata line +
    vertical padding, and playlist artist/album facts are focusable buttons
    with link cursors whose bounds do not steal the surrounding row. The
    shared flexible title/artist stack now has a physical clip, so no-wrap
    names or nested metadata buttons cannot paint into the fixed Album column
    or trailing controls while a playlist narrows.
