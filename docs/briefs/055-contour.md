# Item 55 — the contour

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

55. **Done 2026-08-15 — the contour.** *"lets try something else with the vibe
    thing… work through a way to create an interesting contoured playlist"*,
    after *"the vibe flow just looks crap… I wanted something more graphical,
    like tuning it via curves and so on."*

    **The finding that made it cheap.** The four shape buttons appended
    `"energy shape: Slow build"` to the *text* prompt, and `select_semantic`
    had no position term at all — `0.72 · relevance + 0.23 · continuity +
    0.05 · noise` — so nothing about them could move a track by one place.
    Meanwhile `select_journey` interpolated targets across the list and had no
    caller but its own tests. The interface was decorative and the engine was
    dead code; they were each other's missing half.

    **The engine.** `baz_vibe::Contour` is points of position × level on the
    collection's own −2…+2 scale, and `select_contour` is now the one walk the
    other two are written in terms of: words choose the pool, the shape chooses
    the walk, either may be absent. The cost weights are a table with a row per
    kind of request, so the free-text and profile behaviours are bit-for-bit
    what they were. `Selection::levels` reports where each chosen track landed,
    and `levels()` exposes the same scale for the whole pool — which is what
    lets a surface draw the library and the result on the axes the request was
    made on, without holding a second opinion about what "energetic" means.

    **The control** (`crate::contour`) is in the family of `groove`, `needle`
    and `spine`: a widget drawn in quads, holding only which point the pointer
    has hold of. It draws the library's own distribution behind the line, the
    line as a filled band, the composed tracks as dots with a thread between
    them, and the hovered row's track larger and on a guide — the owner's
    *"when we hover the playlist items it is showing where on the curve it's
    meant to be… so a person can see it really worked."* Six presets are drawn
    rather than named, `Any` among them.

    **What went with it**: `EnergyShape`, the three semantic waypoints, the
    `journey` string, and `Message::PlaylistCreationToggleShape`/`Energy`/
    `Waypoint`. A shape travels as a shape now.

    Evidence: `docs/design/impl/contour/`, captured against a **real** analysis
    of the fixture library rather than a seeded state, because every claim the
    control makes needs an analysed collection to be true.
