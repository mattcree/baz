# Item 4 — Add wheel-over-volume control

> Moved verbatim from `docs/WORK.md` (*Next*, Phase A — critical usability) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

4. **Done 2026-08-12 — Add wheel-over-volume control.** Vertical wheel travel
   over the live fader uses the keyboard's bounded ~1 dB step. Line input maps
   to notches; pixel input accumulates at 32 px per step. The fader captures
   the whole gesture, mute remains independent, endpoints clamp, and one
   settled confirmed value is persisted after a 240 ms quiet boundary.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Wheel over volume adjusts volume and consumes the scroll.** Recorded from
  the owner's 2026-08-12 live review. Give the interactive volume block
  target-aware wheel handling: vertical travel reuses `VolumeStep` and
  `PlayerState::step_volume`; while hovered it captures the event so no wall,
  lane or dropover beneath it scrolls, and it takes precedence over global
  Ctrl+wheel density. Normalize line input and accumulate high-resolution pixel
  deltas, clamp endpoints, preserve the unity detent and existing engine/
  persistence path, and ignore horizontal travel. *Critical usability. Needs
  during implementation: step/acceleration, mute semantics, exact hover bounds
  and settled-write boundary; tests for wheel/trackpad, endpoints, muted state,
  no scroll leak and pointer-elsewhere behavior. **Done 2026-08-12:** the live
  fader's own hit band is the target (the mute button remains a discrete act);
  line notches and accumulated 32 px touchpad steps feed `step_volume`, capped
  to the fader's 25-step span per event. Wheel changes the level behind mute
  without unmuting, capture prevents underlying scroll and Ctrl+density, and a
  240 ms quiet boundary coalesces confirmation-driven persistence.*
