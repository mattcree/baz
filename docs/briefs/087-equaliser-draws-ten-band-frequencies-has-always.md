# Item 87 — the equaliser draws the ten band frequencies it has always promised

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

87. **Done 2026-09-02 — the equaliser draws the ten band frequencies it has
    always promised.** An iced `Stack` sizes to its base layer and bounds every
    other layer by it. The panel made the response curve the base and the ten
    strips a layer, so the strips were laid out one label lane short and `32`,
    `63`, `125` … `16k` were never drawn in any build. The module doc has said
    *"the band's own frequency under it"* since the panel was written and
    `a_band_label_is_short_enough_to_stand_under_its_fader` passed throughout,
    because it measures the string. The same bug stood the pre-amp — outside
    the stack — one label lane above the ten it belongs to, so an equaliser's
    eleventh fader did not share the other ten's zero line.
