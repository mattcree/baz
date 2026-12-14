> **Historical record.** This plan is kept as it stood; it is not current. The live queue is [`docs/WORK.md`](../WORK.md).

# baz — Next Steps

> Concrete, ordered, with acceptance criteria. Standards in `ENGINEERING.md`;
> vision in `VISION.md`; deliberate deferrals in `BACKLOG.md`; what actually
> landed in `CHANGELOG.md`; what the owner asked for and where it got to is
> `BACKLOG.md`'s *What the owner asked for*. **What to do next is
> [`WORK.md`](../WORK.md)** — start there.
> **This file is a record, last updated 2026-08-10, of the plan that carried
> the project to its first release.** It is not maintained. `v0.1.0` was
> tagged on 2026-08-14 and `v0.5.0` on 2026-08-23; the counts below are as
> they stood when it was written.
>
> **Status as of 2026-08-10**: Phases 0–3 ✅. baz scans several folders, shows
> the collection, plays it gaplessly and bit-perfectly, searches by song and
> by record, edits its queue, keeps playlists as files you own, and undoes
> what it did. It has a resident sidebar, a Home, a Now playing place, and one
> press to sound from the wall. 33 ADRs, 13 design studies, 1047 tests, CI
> green on three platforms. Nothing had been released.

## Where the work actually stands

The plan this file used to hold is spent. What replaced it, and where each
chapter's reasoning lives:

| Chapter | State | Reasoning |
|---|---|---|
| Engine: gapless, seek, bit-perfect, ReplayGain, volume, exclusive output | shipped | ADR-0004/0007/0009/0011/0012/0013/0015 |
| Library: several roots, refresh, unavailable-folder honesty, picker | shipped | ADR-0022, ADR-0025 |
| Interface: places, motion, group keys, search ranking, the index rail | shipped | ADR-0016–0021, ADR-0033 (numbered 0022 then), design 01–07 |
| Playback model, named and stated | shipped | ADR-0023, design 08–09 |
| Playlists: `.m3u8` files, page, panel, sleeves, one transfer gesture | shipped | ADR-0024, design 08–09 |
| Controls, iconography, the strip budget | shipped | ADR-0026, design 10 |
| Forgiveness: undo, trash-backed delete | shipped | ADR-0027, design 11 P2 |
| Direct manipulation: drag to reorder and to add | shipped | design 09 §13 step 8, design 11 P5 |
| Density's visible control | shipped | ADR-0028, design 11 P8 |
| One press to sound from the wall: the hover options | shipped | the owner's design, 2026-08-09 |
| The returns lane, `Home`, `Now playing`, search in the lane | shipped | ADR-0030, design 13 |
| The `CONTINUE` band — the question asked in the silence | shipped | ADR-0030's third amendment |
| The ambient Now playing: field, spectrum, foreground controls | shipped | owner visual pass 2026-08-11; design 12 implementation amendment |
| The ambient Now playing: local facts feed and kiosk affordances | designed, unbuilt | ADR-0029, design 12; VU mode removed by owner |

## Next, in order

### 1. Cut v0.1 — the first tag

~~**The largest gap in the project is that none of this is installable.**~~
**Closed 2026-08-14**: `v0.1.0` is tagged and its draft release published as a
pre-release, with binaries for all three platforms, so `RELEASING.md` has now
been run end to end. `v0.2.0` follows it on 2026-08-15. The README was
rewritten for listeners rather than for coders on 2026-08-15 and points at the
releases page first; the long technical version moved to `FEATURES.md`.

1. ~~**An application icon.**~~ **Done.** `packaging/icons/` — an SVG master, a
   second source for the three smallest sizes, and the hicolor PNG ladder;
   `Icon=io.github.mattcree.baz` in the desktop entry; installed by the
   Flatpak and carried in the Linux tarball. `packaging/icons/README.md` says
   what the mark is and why. The binary still sets no window icon: winit 0.30
   supports that on Windows and X11 only, and the reasoning and the patch are
   in that README.
2. ~~**Dry-run the release**~~ **The first CI run found and exposed the gate
   defect.** It inherited manual discovery fuzzing, hit a known upstream panic,
   and never reached the builds. The release now opts out of discovery fuzzing
   just like a tag while keeping all hostile-input regression tests. Re-run
   `workflow_dispatch` after pushing the release commit to exercise the three
   artifact builds and checksums without publishing.
3. ~~**Verify the Flatpak actually builds**~~ **Done.** It does now. It did
   not before: `cargo-sources.json` had seven crates unpacked without their
   `.cargo-checksum.json` and cargo refused the whole build. Regenerated,
   built, installed, run headless. `check-cargo-sources.py` now fails on that
   shape, so CI catches the next one.
4. **What is left before a tag.** A screenshot committed for the metainfo
   (Flathub rejects a submission whose `<image>` does not resolve — GitHub
   releases do not care); the version edit and metainfo release entry from
   `RELEASING.md` steps 2–5; a `workflow_dispatch` dry run; then the tag.

**Accept**: a stranger on Linux, Windows or macOS can download or
`flatpak install` baz, point it at a folder, and hear music — without
building it.

### 2. Close the honest gaps in what already ships

- **Opus** — refused four ways with the reversal conditions written down
  (`BACKLOG.md`); re-check whether Symphonia has merged a decoder.
- **Vorbis seek loses one lapped block** (23.2 ms, measured and pinned).
- **`Locate…` for missing playlist entries** — ADR-0024 §3 specifies the
  repair surface; the page only counts and shows the broken path today.
- **Shortcut discovery** — the bindings live in the README and nowhere a
  running baz can show them.

### 3. Finish the ambient Now playing

The cover-derived field, rotating jewel case and spectrum analyser now ship.
Cover / Jewel Case / None are the three persisted foreground alternatives;
Spectrum is a separate full-body toggle. None is the spectrum-led composition,
with no art stage, and visible continuous visuals do not pause merely because
another app has keyboard focus. Their sample tap and redraw cost disappear off
the place or when no enabled visual needs them. The VU mode was tried and
removed by the owner on 2026-08-11. What remains from ADR-0029 is the local
facts feed and kiosk affordances; design 12 records the boundary.

### 4. Three decisions waiting on the owner

- **The borderless window.** Wayland already draws that title bar inside baz's
  own process, so turning it off is one field — but iced 0.13 exposes no
  edge-drag resize anywhere in `window::Action`, so going borderless today
  loses pointer resizing. The route is a ~30-line upstream-shaped iced patch,
  which means a forked dependency.
- ~~**Shuffle as a toggle.**~~ **Done, 2026-08-10**, and the "mechanical
  problem" this raised — *turning it off has nothing to restore, since playing
  a playlist copies it and decouples* — turned out to be the right observation
  with the opposite conclusion. It shipped first as a permutation with a
  retained order, and the owner's *"shuffle as a concept is more about going to
  an unknown next track rather than actually mutating the track list"* replaced
  that with a traversal the engine walks: **off restores nothing because
  nothing was changed.** The crossed-arrows glyph was un-blocked as this
  predicted (doc 10 §3.2, rewritten). ADR-0023's amendment.
- ~~**Whether `Pull` goes.**~~ **Done, 2026-08-10** — removed on the owner's
  decision, answering design 11's P9 by removal. The acts lane did **not** drop
  to zero: `Shuffle` moved to the now-playing bar rather than going, and
  `Play all` stayed (it plays exactly what the wall shows, which nothing else
  does). `ACTS_W` 182 → 88, and the two-line split kept its reason.

### 5. The chapters not yet begun

- **Home / steered generated playlists.** The ground rules are already law
  (ADR-0024 §7, design 09 S10): an ordinary editable file, asked for by a
  person, no hidden pool. On 2026-08-12 the owner made this the first major
  feature area **after the critical-usability tranche**, not work ahead of it.
  The signal remains unbuilt and deliberately unchosen: compare deterministic
  metadata/prompt parsing, lightweight local NLP/ML, and richer local audio
  analysis before committing to bliss-rs or an equivalent dependency.
- **Enrichment, scrobbling, tagging** — the paid-parity extensions, each
  individually opt-in, none prioritized over the core.

## Two standing constraints that outlive this file

- **Accessibility is blocked at the toolkit**, not at baz. iced 0.13
  publishes no accessibility tree; the README says so before install, and
  ADR-0017 §4 refuses to inherit the gap quietly. If AccessKit lands in
  iced, baz's side is small — every control is already a labelled widget
  rather than a positional mark. **Revisit at every iced upgrade.**
- **iced 0.14 exists and is not taken.** No feature needs it today; it is
  worth an ADR when one does, or when AccessKit arrives.

## Standing rules while executing

- **`WORK.md` is the ordered queue and it is kept current in the same commit as
  the work.** A branch that changes the product and not that file is
  incomplete. "Blocked on a decision" is a note on an item, never a reason to
  drop it.

- **Every ask from the owner goes into `BACKLOG.md` when it is made** — its
  *What the owner asked for* section, which was a file of its own until the
  owner folded it in with *"requests need to be in backlog, no need for
  different concepts"* — and
  leaves only as shipped or as declined with his agreement. It exists because
  three instructions were reported back to him as "decisions waiting" instead
  of being built.
- CI is the guide: main goes red, main gets fixed, before anything else.
- Every stack-level choice becomes a short ADR at the moment it is made.
- **the product's standing rules holds only the owner's own words forbidding something.**
  Nothing else goes in it — design conclusions are reasoning and belong in
  `docs/adr/` and `docs/design/`. The one rule above all of them: **anything he
  asks for goes in the app**, and an entry that appears to stand in the way of
  a request is the thing that is wrong.
