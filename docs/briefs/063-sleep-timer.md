# Item 63 — a sleep timer

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

63. **Done 2026-08-15 — a sleep timer.** Settings → Playback, six choices and
    an off, with the time remaining under them while it runs.

    **It pauses**, and does not stop, close or fade: pausing is the one ending
    that keeps the run, the position and the queue where they are, so the next
    press carries on rather than starting over — and a fade would be baz
    moving a volume the listener set. When it fires it records a line in the
    canonical event history, because music stopping on its own is exactly the
    kind of thing a listener should be able to look up.

    Its clock exists only while it is armed, which is the rule every other
    per-second wake-up in the shell follows. It is deliberately **not
    persisted**: a timer that survived a restart would pause somebody who
    never set one.
