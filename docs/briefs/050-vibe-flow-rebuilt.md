# Item 50 — the Vibe flow, rebuilt

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

50. **Done 2026-08-15 — the Vibe flow, rebuilt.** *"we need to examine the flow for the vibe
    playlist. the ux is terrible and it makes no sense right now."*

    This is the standing verdict on doc 17's shipped flow, and six faults are
    visible in `views::new_playlist` and `views::home::vibe_creator` before
    anyone runs it.

    1. **Four names for one act.** He picks `Vibe`; the section rule says `Make
       a mix`; the button says `Create mix`; the save says `Save playlist`;
       Home's door says `Make a vibe playlist`.
    2. **The order is inverted.** New playlist draws the composer — which ends
       in `Play | Save playlist | Another version` — then pushes `Shape the
       journey` (the energy shapes and waypoints meant to inform the request),
       then the `PLAYLIST NAME` field. The shaping controls stand *below* the
       button that spends them, and `Save playlist` stands *above* the name it
       requires.
    3. **The consent gate is mid-flow.** First use is prompt → `Create mix` → a
       paragraph about reading N tracks → a second, differently named button,
       `Analyse locally & create`.
    4. **Two entry states.** Home's shortcut opens straight into Vibe; the
       Playlists strip opens the Manual/Vibe fork. One place, two first screens.
    5. **Manual and Vibe are not the same act twice.** Manual's rows are bare
       `Up | Down | Remove` word buttons with no artwork; Vibe's preview rows
       are `page::track_row` with the shared favourite and icon slots.
    6. **The composer still lives in `views::home`** and still speaks Home's
       vocabulary, though `vibe_creator` now has exactly one caller and it is
       New playlist.

    **The brief said to get his account of the walk before redesigning it**,
    on the grounds that the list above is anatomy while *"makes no sense"* is
    about moving through it. He answered that a day later with *"ok let's get
    it done"*, which is an instruction to build the pass rather than to price
    it again, so the six were taken as the account and each was answered on its
    own terms. Doc 16 and doc 17 remain the standing design; this is the first
    review to say the build failed them.

    **What shipped.** All six. The order reads describe → shape → compose →
    review → name → save; the consent paragraph moved above the press it
    consents to and the second button went with it (`VibeCancel` had no sender
    left — a message no control sends is the visible-control rule failing in
    the direction nobody checks); one vocabulary, asserted by a test that
    strips comments so the retired words can still be written down; `draft_row`
    is both routes' one row anatomy; the composer lives in `views::new_playlist`
    and Home keeps the door, its absence asserted rather than assumed; and the
    failure note is the room's alert ink rather than its accent, which it had
    been riding into that file on Home's permit for the `CONTINUE` needle.
    Frame 05.
