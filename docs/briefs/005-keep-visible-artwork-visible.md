# Item 5 — Keep visible artwork visible

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

5. **Done 2026-08-12 — Keep visible artwork visible.** Current wall, page and
   chrome targets now live in a resident handle tier; only off-screen recent
   artwork competes in the existing 64-entry LRU. An 80-album Artist-page
   stress run retained every sleeve through churn at about 25.3 MiB decoded.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Visible artwork sometimes unloads under the bounded cache.** Recorded from
  the owner's live review on 2026-08-12. **Done 2026-08-12:** reproduction
  proved that a page consumer could churn the shared 64-entry LRU, evict an
  on-screen sleeve, and then meet the unchanged-viewport guard that suppressed
  its reload. Current wall, page and resident-chrome IDs now pin decoded
  handles in a resident tier; leaving every current target returns a handle to
  the same bounded recent LRU immediately. Unit stress reproduces the old
  eviction and proves the new invariant. A release GUI run loaded an 80-album
  Artist page, scrolled away and back after all 80 decodes, and retained every
  visible cover; its Balanced-density resident cost was about **25.3 MiB**,
  deliberately proportional to that non-virtual page rather than a blank/pop.
