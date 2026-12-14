# Item 75 — the composing route's first run

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

75. **Done 2026-08-15 with item 72 — the composing route's first run.** *(From
    the quorum, R1 and Q1.)* The result pane carries the two cold states: a
    stated cost with a labelled *Listen to my music* that can be stopped and
    resumed, and a real reading while it runs — how many heard, how long left,
    how many skipped — with the commitment rewriting its own words to what it
    can do now (`Compose · needs listening first` → `Compose from 1 240 so
    far`). The ask pane is fully live throughout, which is the whole of what
    keeps a two-hour state from reading as broken. Every duration comes from
    one function reading one measured rate, so no copy can drift away from it.

    **The consent question was answered as proposed: no** — and then sharpened
    on 2026-08-16, when the owner asked *"what's the point of me having to
    make the system listen to my music? surely it already knows/can know it
    needs to?"*

    He is right about the press, and the sharpening is where the consent
    actually lives. Listening **unasked at first launch** is a real consent
    question — hours of CPU and a laptop's battery spent on something nobody
    asked for — and the answer to that is still *no*: nothing runs for anybody
    who never opens the smart-playlist door. But listening **because you just
    opened that door** is not a second decision. You have asked for the one
    feature that cannot work without it, and baz already knows exactly which
    tracks it has not heard; asking again is a toll on a choice already made.

    So arriving at the door starts it — visibly, with a count, and with a
    press that stops it. `App::start_listening` is the one path both the
    arrival and the explicit press take, and it is idempotent: it does nothing
    if a pass is running, if the library is empty, or if every track has
    already been heard.
