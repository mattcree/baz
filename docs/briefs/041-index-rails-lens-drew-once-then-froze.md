# Item 41 — the index rail's lens drew once and then froze

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

41. **Done 2026-08-14 — the index rail's lens drew once and then froze.** The
    owner's *"the right hand rail is acting strangely"*, which item 39 had to
    leave open, and then the detail that made it findable: *"when mousing over
    the rail on the playlist and library view the zoom doesn't really seem to
    work. it sometimes zooms and the other times it doesn't."*

    `spine.rs` stated its own premise and the premise had expired: *"there is
    no tween, no clock, no subscription and no message: iced requests a redraw
    for every window event."* True of iced 0.13, **false of 0.14** — `Shell`'s
    redraw request defaults to `Wait` now, and a widget that wants a frame has
    to ask. The spine never asked, because its whole design is *no state, no
    message*, and a widget that publishes neither gives the runtime no reason
    to draw. It is the only widget in baz whose own appearance is a function of
    the live cursor with nothing published; `groove` and `needle` publish on
    cursor motion, so their frames arrive as a consequence of the shell's own
    update, which is why the 0.14 migration passed over this.

    Measured at 1280 × 860 with nothing else on screen moving: the lens drew
    **once**, on entering the lane, and then froze — a sweep down the rail gave
    seven consecutive pixel-identical frames and a one-pixel nudge changed
    nothing. The *"sometimes"* is other work forcing frames the lens happened
    to be redrawn in.

    `update` requests a redraw while the pointer is in the lane **and for one
    event after it leaves**; that last clause is the snap back, and it is the
    whole of the widget's new state — one `bool`, so the module's claim to have
    *"no state at all"* is qualified rather than deleted. At rest nothing is
    asked for. Evidence: `docs/design/impl/rail-lens-redraw/`.

    Worth keeping: **the comment was the bug.** It was not stale documentation
    beside working code — it was the reasoning the code rested on, and it went
    false under a dependency upgrade that changed nothing in this file. A
    premise borrowed from a toolkit is worth naming as one, because the only
    way this was ever going to be found was by reading the sentence and asking
    whether it was still true.
