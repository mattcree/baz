# Item 81 — right-clicking in a playlist resets the scroll position

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

81. **Done 2026-08-17 — right-clicking in a playlist resets the scroll
    position.**
    *(The owner, 2026-08-17.)*

    **The scrollable was not scrolled back — it was replaced.** iced diffs the
    widget tree by position, and the context menu was stacked over the window
    only while it was open, so opening it moved every widget beneath one level
    down and handed each a fresh state. Search and the status panel did the
    same thing to whatever was under them.

    All four floating layers are stacked **always** now, empty at rest, which
    is the rule the drag ghost already followed — its own note records the
    ghost freezing at the lift when it did not. `no_floating_layer_comes_and_
    goes_from_the_tree` pins the shape at the source, because the failure is
    invisible to a unit test and costs a headless run to see.
