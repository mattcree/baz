# Item 97 — the pinned heading stops showing the cover through itself

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

97. **Done 2026-09-02 — the pinned heading stops showing the cover through
    itself.** *(The owner, for the second time: "the background of the section
    titles in sticky mode is wrong too.")* `STICKY_BAND` is 0.92 and the
    reasoning for it says *"92 % of `wall` over `wall` is `wall` — so the quiet
    case is unchanged"*. **The band is never over `wall`; it is over the cover
    it exists to hide**, which its own doc two comments earlier calls its whole
    job. 8 % of a near-white sleeve came through it: a grey slab behind the
    heading, beginning at the block's edge and stopping exactly where the cover
    stopped. Measured with nothing playing: `srgb(29,32,33)` inside the band
    against `srgb(12,13,14)` beside it; `srgb(12,13,14)` in both now.

    Opaque wherever there is no moving picture to belong to, and the 0.92 kept
    where there is — the case the 2026-08-23 change was for. **That case is
    still open** and is in `BACKLOG.md` with the two ways out, because no alpha
    can both hide a cover and match a ground the cover is standing in front of.
