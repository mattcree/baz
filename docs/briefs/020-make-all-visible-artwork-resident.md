# Item 20 — Make all visible artwork resident

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

20. **Done 2026-08-14 — Make all visible artwork resident.** A visible target with available art
    must hold an image handle through cache churn; simplify toward visible
    residency plus the existing bounded off-screen LRU, rather than adding
    another cache policy or speculative prefetcher. The audit retained the
    resident-union + 64 recent-LRU design and repaired three nomination gaps:
    Queue page pins were cleared in the same update, Home omitted All songs,
    and the floating playlist panel nominated no collages. An 800-album churn
    regression holds simultaneous wall/page/chrome handles and the bound. This
    closed eviction *inside one static target set*; item 30 records the owner's
    observed scroll-away/return failure that this acceptance test did not model.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Done 2026-08-14 — Make visible artwork unconditionally resident.** Recorded 2026-08-13. The
  current cache sometimes leaves a sleeve blank or unloads it while it remains
  on screen, likely from earlier memory optimisation. Re-establish the simple
  product guarantee: if a visible target has art, it has a loaded handle. Audit
  the visible-target collection and cache handoff across wall, page, chrome and
  lane consumers; retain only the current bounded LRU for off-screen recent
  artwork. Reproduce around 500 and 800 albums, including Windows: it is mild
  at 393 albums on the owner's Linux machine and reportedly worse near 800 on
  a friend's Windows machine. See item 20. The audit found Queue page pins
  cleared by the subsequent chrome pass, the Home All songs collage absent
  from Home's target list, and the floating playlist panel absent from
  residency. All now nominate the existing resident union; no new cache or
  speculation was added. An 800-album stress test keeps simultaneous
  wall/page/chrome handles through churn while the recent tier stays at 64.
