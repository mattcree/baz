# Item 77 — one control style for quiet acts

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

77. **Half done 2026-08-15 — one control style for quiet acts.** *"the general
    idea isn't wrong around some of the controls. I think we could tackle that
    separately."*

    Pass 2 of design note 20. Three tiers: **commitment** keeps the accent
    outline it has; **quiet act** becomes a hairline chip with a glyph;
    **destructive** sits apart in the alert ink.

    **The destructive tier shipped.** `views::page::destructive_act` draws
    `Delete` and its armed `Move to Trash` in the alert ink, and they are the
    only acts in their row that change colour at all — which makes the
    difference a *position* in the row's rhythm as well as a hue, since a
    reading nobody can make in greyscale is not a reading. The reversibility
    rule stands above it unchanged: deletion moves the file to the platform
    trash, and this marks the act rather than guarding it.

    **The quiet-act chip did not, deliberately.** `theme::pill` is the
    anatomy — it shipped with item 72 for the composing page's starting
    points, vocabulary, presets and lengths, and it is what this tier should
    wear. What is left is the *sweep*: `theme::word_button` has **nineteen**
    call sites, not the eleven this entry estimated, and they are not all the
    same kind of thing — `shelf::group_band`'s door is a heading, the status
    panel's are on a different ground, and a blunt global change would give a
    chip's border to several surfaces nobody would be looking at while it
    happened. It wants a pass with eyes on each site, which is a session of
    its own rather than the tail of another one.
