# The window's own chrome

> Moved verbatim from `docs/BACKLOG.md` on 2026-12-14: the section closed when
> the borderless window chrome shipped on 2026-08-14 (ADR-0040, `WORK.md` item 16).


**Shipped 2026-08-14** — ADR-0040. Baz now owns the window by default. The app
bar is resident in every place; it moves, maximises, minimises and closes the
window, opens the native system menu, and a six-logical-pixel inside-edge band
provides all eight compositor resize directions through iced 0.14. Maximised
windows yield that band to content. `BAZ_NATIVE_CHROME=1` restores platform
decorations and hides Baz's window buttons for comparison and diagnostics.

The following is the historical investigation that made the migration an
informed decision:

**Why the flip was a decision, re-verified against the then-pinned sources
rather than inherited from this note's earlier draft:**

- iced 0.13 exposes no edge-drag resize. The whole `window::Action` enum is
  `iced_runtime-0.13.2/src/window.rs:24–161` and there is no resize-direction
  variant anywhere in `iced_runtime`, `iced_winit`, `iced_core` or `iced`.
- **And the platform does not cover for it.** winit's `set_decorate(false)`
  calls `frame.set_hidden(true)`
  (`winit-0.30.13/src/platform_impl/linux/wayland/window/state.rs:1000`), and
  sctk-adwaita's hidden frame drops its decoration subsurfaces — after which
  `click_point_moved` returns `None` before it inspects anything
  (`sctk-adwaita-0.10.1/src/lib.rs:400,512`). So under CSD-off there are no
  resize edges at all, on Wayland or X11, and no compositor fallback. What
  survives on GNOME is `Super`+right-drag and the system menu's keyboard
  `Resize`, which this bar's own right press reaches.

**This note used to price the fix as a ~30-line fork of iced. That is now
wrong, in the owner's favour: the change landed upstream.** iced **0.14.0**
ships `window::drag_resize(id, Direction)`
(`iced_runtime-0.14.0/src/window.rs:304`), `window::Direction`'s eight variants
(`iced_core-0.14.0/src/window/direction.rs`) and the winit arm that services it
(`iced_winit-0.14.0/src/lib.rs:1438`). **There is nothing to fork.** The
standing question is now the upgrade, priced in ADR-0040's closing section:
~130–170 edited lines across 12–14 files, all five hand-built `Widget` impls
(`on_event` → `update`, capture moving onto `Shell`, `Overlay::is_over`
deleted), `iced::application`'s boot inversion, wgpu 0.19 → 27 and cosmic-text
0.12 → 0.15 in the graph, ~15–25 new Flatpak pins — and, on the credit side,
**both RUSTSEC ignores in `deny.toml` become deletable** (cosmic-text 0.15
completes the fontations migration they are explicitly waiting on) and the
duplicate `lru` resolves. One recorded rationale also stops being true:
`Cargo.toml` justifies `zbus 4` on `iced_core → dark-light` already linking it,
and 0.14 drops `dark-light`.

**Two things this note predicted that did not happen, recorded because the
predictions were reasonable and wrong:**

- *"the gear moves to the left"*, and with it *"the gear loses half its
  licence"* — doc 10 §3.4's *"universal, **and top-right is its universal
  position**"*. The gear did **not** move: ADR-0040 §2's scope-widens-rightward
  pattern puts it in the top-right corner, so the licence survives intact and
  the amendment this note anticipated is not needed.
- *"the strip's width budget works out… net −78 px"*, computed against an
  `ACTS_W` of 182 and a 960 seam. Both were stale by the time it was built:
  `Play all` was the whole cluster by then and the gear left as well, so the
  seam fell 824 → **680**, which is 144 rather than 78.

**The drag region rule** stated here — *"every control in the strip keeps its
own press, so dragging is what the gaps do, not what the bar does"* — is kept,
and it is worth recording how it is delivered, because the obvious reading
would have been wrong. It is **capture**, not a hole cut in the band: iced
0.13's `mouse_area` runs its content's handler first and returns if the content
took the press (`iced_widget-0.13.4/src/mouse_area.rs:211`), so the whole band
is the handle and every button in it still takes its own press. A bar whose
handle was only the literal gap would have left the window's name and the empty
display-options slot dead, which on four of seven places is most of the band.
