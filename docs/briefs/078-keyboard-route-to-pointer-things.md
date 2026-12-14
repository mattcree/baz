# Item 78 — a keyboard route to the things a pointer can reach

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

78. **Mostly done 2026-08-21, and this entry was stale — a keyboard route to
    the things a pointer can reach.** *(From item 72, and from the quorum's
    R4.)*

    It read *"there is no focus traversal at all"*, and there is:
    `crate::focus` (569 lines) is a `Stop` wrapper that makes any widget a
    focus stop, <kbd>Tab</kbd>/<kbd>Shift</kbd>+<kbd>Tab</kbd> walk them, and
    `crate::grid` (223 lines) is the *inside* half — the arrows moving within
    the collection under the ARIA grid pattern, shelf-aware so a partial row
    never swallows a press. The context menu takes the arrows and Enter too.

    **What is genuinely left** is the panels: the equaliser's faders, the
    playlist panel's rows and the composing page's chips are still
    pointer-only, and each needs its place to *state* an order rather than
    inherit the tree's. That is the remaining work and it is a pass per
    surface, not one change.

    **And three things cannot be proved here**: the Xvfb harness delivers
    <kbd>Tab</kbd> and letters but **not arrow keys** — established by a
    control test, not assumed — so the wall's arrows, the menu's arrows and
    the portal folder chooser inside the Flatpak all need the owner's own
    hands on a keyboard.
