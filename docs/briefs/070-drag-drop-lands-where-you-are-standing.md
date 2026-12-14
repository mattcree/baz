# Item 70 — drag and drop lands where you are standing

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

70. **Done 2026-08-22 — drag and drop lands where you are standing.**

    **This entry was stale**, and saying so is half the item: it read *"what
    is missing is a drop anywhere else"*, and a drop anywhere on the shelf has
    queued its audio since 2026-08-18 (`crate::drop`, the owner's *"drag and
    drop yes (depending on the circumstances)"*). What was actually missing was
    narrower and more useful.

    **A drop meant *queue it* everywhere**, which is the right answer almost
    everywhere and the wrong one in the two places a listener is plainly
    building a list: standing on a playlist's page, and on the draft of a new
    one. Dropping a folder of files onto an open playlist and having them play
    instead is baz answering a question nobody asked. A drop now lands where
    the *place* says — appended to the open playlist's file, added to the
    draft, or queued as before.

    **It is decided by the place, not by the pointer.** A drop is delivered
    with a position on some platforms and not on others, and a gesture whose
    meaning depended on which half of a window it landed in is a gesture nobody
    could learn.

    **And the hover says so.** It used to say nothing at all, on the reasoning
    that the queue's own count is the receipt — which is true *after* the drop
    and no help during it, when the question is whether baz will take this and
    what it will do with it. The strip at the foot of the place
    (`views::marks`, from item 62) is the surface: one slot, two tenants, and
    they cannot both be wanted, because you are either assembling a selection
    or dragging something in from outside. **X11 only**, and that is the
    platform's: Wayland does not report a hovering drag to a client that has
    not accepted it.
