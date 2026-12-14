# Item 33 — Add Repeat current track as a player property

> Moved verbatim from `docs/WORK.md` (*Next*, Phase E — playlist creation and the 2026-08-14 UX review) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

33. **Done 2026-08-14 — Add Repeat current track as a player property.** Natural track
    end restarts the current queue entry; explicit Previous, Next and direct
    selection still act. Repeat and Shuffle may coexist, with Repeat winning
    only at natural end. Persist the standing mode and place its lit toggle
    beside Shuffle.
    The engine now owns an independent `SetRepeatOne` property: it limits
    decode-ahead to the current entry and restarts that entry only after its
    naturally completed tail drains. Next, Previous, a seek beyond the end and
    direct row selection remain explicit navigation; the newly selected entry
    then becomes the repeated one. The property round-trips through config,
    coexists with the traversal unchanged, and has a named repeat-one glyph
    beside Shuffle with the same confirmed/lit grammar.
