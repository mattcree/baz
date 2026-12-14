# Item 61 — a README for listeners

> Moved verbatim from `docs/WORK.md` (*Next*, Phase I — the 2026-08-15 parity run) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

61. **Done 2026-08-15 — a README for listeners.** *"remember the audience is
    just general music listeners not coders, so no need to make it really
    wordy."*

    341 lines → 190. It opens with **what you get** — ten bullets a listener
    would choose baz *for*, in their words rather than the engine's ("it just
    plays", "nothing touches your files", "draw a shape and baz builds a list
    that follows it") — and the download link comes before the `cargo` line,
    which is only honest now that `v0.1.0` is tagged with binaries on it.

    **Nothing was deleted.** Everything cut — the bit-exact gapless argument,
    the BS.775 downmix matrix, EBU R128 verification, the full key table, the
    per-codec edges, the build charter — moved to the new
    `docs/FEATURES.md`, "the long version", linked from three places in the
    README.

    **Known limitations stayed on the front page**, trimmed from fifteen to the
    five a listener can actually hit. They are the section that makes the rest
    of the page worth believing, and `release.yml` deep-links
    `#known-limitations` in every release body, so the anchor had to survive
    anyway. `archive/NEXT-STEPS.md` §1 said the releases page was empty; that is now
    marked closed rather than left to contradict the front page.
