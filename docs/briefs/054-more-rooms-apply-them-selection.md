# Item 54 — more rooms, and apply them on selection

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

54. **Done 2026-08-15 — more rooms, and apply them on selection.** *"lets create
    more interesting themes for the app too, and ideally can we apply them
    upon selection."*

    Two asks with different costs. **More rooms** is design work against an
    existing machine: `docs/themes/` has the v1 schema, four examples and the
    validator, and the constraint a new room must clear is the one that stops
    *interesting* from becoming *unreadable* — the Oklab elevation law, the
    dead zone and the WCAG ink/status floors.

    **Applying on selection** is the structural half, and it is the reason the
    picker says *next launch* today: `crate::icon`'s two sprite sheets are
    `LazyLock` statics rasterized once per process **in the room's glyph ink**,
    and everything else reads `theme::active()` per frame. Live switching means
    the sheets become swappable — or the ink moves to the draw call — and
    anything else that baked a colour (the jewel case's textures, the
    visualizer) has to be invalidated with them. That is the decision to take
    before any of it is worth starting.

    **The decision, taken**: the sheets are kept **per room**, keyed on a
    generation counter, rather than becoming one swappable handle. `ACTIVE` is
    an `RwLock` behind a relaxed atomic and a thread-local cache, because
    `active()` is called by every style closure of every widget in every frame
    and a lock per call would be a lock per pixel's worth of decision. Nothing
    needs hand invalidation: the sheets and the jewel case's generated textures
    key on `theme::generation()`, so a room change is a cache *miss*, and
    everything else in the product reads `active()` per frame and follows.
    An imported room stands immediately as well — a listener editing a JSON
    room had to restart to see what they had written, which is what made the
    schema hard to work against.

    **"More" is two**, each an existing room in a different light: **Blue
    Hour** (Closing Time at hue 264°, chroma 0.045) and **Sea Glass** (Plaster
    at hue 175°, chroma 0.030). Holding each parent's exact oklch L means the
    elevation law is satisfied by construction — a tread is made of lightness —
    and every WCAG ratio lands where its parent's does. The lamp does not move
    in either: the accent is playback truth in every room.

    **The laws caught the first version**, which is what they are for. Blue
    Hour with the wall's chroma on every plane failed the veil residual
    (3/255) and dropped a veil option's label to 4.37 : 1, both because
    `recess` is *the ink the hover veil is made of* and `veil_alpha` solves one
    alpha per stop by averaging three channels — honest only while the three
    agree. That plane now carries a fifth of the wall's chroma.
    `docs/design/impl/live-rooms/`
