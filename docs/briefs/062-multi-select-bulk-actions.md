# Item 62 — multi-select and bulk actions

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

62. **Done 2026-08-22 — multi-select and bulk actions.** The workflow floor
    every other list feature stands on (`docs/design/18-feature-parity.md` §4:
    *multi-select first*, because it is what tag editing and bulk actions
    stand on).

    **A selection is a set now**, and the single-selection case is the set of
    one. <kbd>Ctrl</kbd> adds or removes one; <kbd>Shift</kbd> takes everything
    from the anchor to the press; a plain press replaces the whole set, because
    a listener who has ticked five rows and clicks a sixth means *that one*.

    **`State::is` answers for the whole set**, which is what kept this from
    being a sweep through every view: the album page, the queue, a playlist's
    page and the wall all ask *is this one selected* and get the same answer
    they always did, for more things. Not one view changed to draw a set.

    **A set never spans two lists.** *Everything from here to there* is only a
    sentence inside one list, and a set holding two playlist rows and an album
    tile has no verb that means anything — so every `Content` names a `Run`,
    and a press in a different one starts again.

    **Two deliberate refusals**, both recorded because they look like
    omissions:

    - **<kbd>Shift</kbd> on a sleeve still queues the record.** That is a
      taught gesture with a printed accelerator in the tile menu (doc 09 §13
      step 7); taking it away to give the wall a range would break something
      learned to add something unlearned. Ctrl still builds a set of records by
      hand, which is the half with no other route.
    - **Playlist and implicit-list tiles are selected one at a time.** baz
      cannot read a saved playlist's tracks without opening it, so there is no
      bulk verb a set of them could spend — and a selection a listener can
      build and then find nothing to do with is worse than one they cannot
      build.

    **The verbs are a visible strip**, `views::marks`, at the foot of the place
    and empty at rest: *n selected* · Play · Queue · Add to playlist… ·
    Remove · Clear. It is a control rather than a right-click menu because of
    the rule `crate::menu` is built on — **no action's only route is a
    gesture** — and `Remove` appears only over a queue or a playlist page,
    because those are the two lists a listener owns and can shorten. Esc puts a
    set of more than one down before it leaves the place.

    **Removal goes bottom row first**, which is the whole of the arithmetic:
    every removal shifts the rows below it up, so taking row 2 before row 5
    would take out the row that *was* row 6.
