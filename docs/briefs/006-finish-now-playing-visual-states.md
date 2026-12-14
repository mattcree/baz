# Item 6 — Finish the Now Playing visual states

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

6. **Done 2026-08-12 — Finish the Now Playing visual states.** The persisted
   foreground is Cover / Jewel case / None, independent of Spectrum. None has
   no object or reserved square, uses a soft metadata mask, and skips hero/case
   work. Focus no longer pauses visible motion or sampling; place, sounding
   state and enabled visuals still gate every continuous cost.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Now Playing foreground has 2D, 3D and None states.** Recorded from the
  owner's 2026-08-12 live review so Spectrum can be enjoyed without an album
  object. Add `None` beside Cover and Jewel Case while keeping Spectrum an
  independent toggle. None removes both the object and its reserved stage/
  spectrum exclusion pocket—never a blank square—while keeping the placard
  readable; None + Spectrum on is the spectrum-led view, and neither control
  silently changes the other. Persist the choice and stop artwork/rotation work
  when unused. *Critical usability. Needs during implementation: third mark/
  tooltip, metadata composition and spectrum mask in the absent-art state,
  transition behavior, and all six foreground × spectrum combinations across
  width, track change and focus loss. **Done 2026-08-12:** a third crossed-cover
  mark selects persisted `none`; its branch never constructs the hero or case,
  reserves no square and centres the stable placard inside a soft horizontal
  mask while the spectrum remains full-body. All six states have independent
  clock tests, objectless measures are swept from narrow through 4K, and
  returning to Cover/Case self-heals the hero request and existing dissolve.*

- **Now Playing animation freezes whenever the window loses focus.** Recorded
  from the owner's live review on 2026-08-12. This is the current code's
  deliberate `window_focused` gate on both the continuous timer and spectrum
  sampling, but focus is not visibility: an ambient player on a second monitor
  is expected to keep moving while another app receives input. Later remove
  focus from animation eligibility while keeping the meaningful guards—Now
  Playing is the current place, a record is sounding, and Jewel Case or
  Spectrum is enabled. Minimized/fully occluded throttling is still reasonable
  only if iced/platform state can say it reliably. *Needs later: priority and
  performance measurement; acceptance covers continuous jewel rotation and
  live spectrum across focus loss, no reset/jump on refocus, and zero continuous
  redraws on non-Now-Playing places. **Done 2026-08-12:** focus is absent from
  both timer and tap eligibility; losing it only releases a case drag. The
  remaining gate is exactly visible Now Playing + sounding record + Spectrum
  or Jewel case. Rotation ticks retain their bounded elapsed step, and the
  pre-volume spectrum tap now stays truthful even while output is muted.*
