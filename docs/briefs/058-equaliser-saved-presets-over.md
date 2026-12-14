# Item 58 — an equaliser, and saved presets over it

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

58. **Done 2026-08-18 — an equaliser, and saved presets over it.** *"we probably
    want a way to allow users to create and save EQ presets."* A ten-band,
    high-precision EQ now sits behind a resident app-bar door, with a real
    magnitude-response curve, automatic headroom, an off-path bypass when
    disabled, and listener-owned saved presets. The implementation and its
    interaction review are recorded in `BACKLOG.md`'s 2026-08-18 entries.

    baz has **no equaliser at all** today, so this is two features. The filter
    is `baz-core`'s — a biquad chain between the decoder and the volume stage —
    and it lands in the place this project has been most careful about: the
    **signal path**. An EQ is a conversion, so Settings' *direct path* readout
    and the resampling warning learn a second reason a path is not direct, and
    **exclusive output's bit-perfect promise and an active EQ cannot both be
    true** (off by default, stated when on, refused or stated-as-refused on an
    exclusive device). The presets are then ordinary: named curves in the
    config directory beside the themes, with the same paste-some-JSON route the
    rooms already have.

    **The control surface already exists in family**: `crate::contour` is a
    line over bands with draggable points, which is what a graphic EQ is drawn
    as — frequency across instead of position.
