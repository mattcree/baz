# Item 57 — smart shuffle

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

57. **Deferred by the owner 2026-08-20 — smart shuffle.** *"I also thought
    that shuffle might be one of those things where instead of shuffle, we
    have some sort of smart shuffle?"*

    Shuffle today is an honest seeded draw over the run's own entries. A
    *smart* shuffle claims the order is **better**, which needs a definition of
    better and a way to tell what happened. baz owns the machinery to do it
    well — `baz-vibe`'s continuity term is exactly *"do not put these two next
    to each other"*, and item 55's walk is that term with a shape over it — so
    the shape most likely to be right is **shuffle-with-flow**: the same set,
    ordered so adjacent tracks are close and artists do not clump. What it must
    not become is a second recommender that quietly changes *what* you are
    listening to.

    Investigate: a mode beside Shuffle or a replacement for it; every run or
    only large ones; the cost on a 9,000-track All songs run (the walk is
    O(limit × shortlist), and a shuffle's limit is the whole run); and what the
    control says, since `Shuffle` currently means one thing and would then mean
    two. **Investigation recorded:** `docs/design/27-smart-shuffle.md` keeps
    ordinary Shuffle and recommends a separate, cache-only Flow traversal;
    it identifies why the generated-playlist selector cannot be reused and
    names the bounded-work and protocol changes required before implementation.

    The owner asked to skip this for now rather than commit to a feature whose
    product shape is unsettled. In particular, a finite reordering of the
    current queue and an endlessly extending, steerable local-radio experience
    are different features. Ordinary Shuffle remains unchanged; revisit only
    when one of those experiences is chosen explicitly.
