# Backlog entries closed before 2026-12-14

> Moved verbatim from `docs/BACKLOG.md` on 2026-12-14, under the section each
> stood in. Every entry here is shipped or closed; what shipped is in
> `CHANGELOG.md`. The open entries stay in [`BACKLOG.md`](../BACKLOG.md).

## Known gaps in shipped features

- ~~**Search folds case and nothing else, so `and` never finds `&`.**~~
  **Shipped 2026-08-17** (`docs/WORK.md` item 80). `Index::search_fold`
  lowercases *and* rewrites `&` to `and`, applied to the haystack and the
  needle alike, so `Day & Night` answers `day and night` and the reverse. The
  entry below is kept for the reasoning. *(The owner, 2026-08-17: "can we make sure our search treats 'and' as & or and…
  because I searched for a song which used the ampersand which wasn't found by
  searching with the word.")*

  `Index::ranked` builds its needle with `query.to_lowercase()` and matches
  against titles folded the same way. `Day & Night` and `day and night` are
  therefore different strings, and so are every `Simon & Garfunkel`,
  `Earth, Wind & Fire` and `Above & Beyond` in a library that spells them the
  way the sleeve does.

  **Wanted:** one fold, applied to both sides, that treats `&` and `and` as
  the same token. Worth doing as a *token* rule rather than a substring
  replace — `Sand` must not become `S&`, and `R&B` must not become `Rand B`.
  The same fold is the natural home for two neighbours already known to bite:
  punctuation between words (`R.E.M.` against `REM`) and accents
  (`Beyoncé` against `Beyonce`), which the module docs already admit are
  folded by `to_lowercase` alone.

- ~~**A named extreme can be the analyser's worst reading rather than the
  library's.**~~ **Shipped 2026-08-19.** All three wanted forms are built.
  The extremes step a hundredth in from each end (shipped earlier); tempo now
  folds octave errors into a 60–180 BPM felt band before anything ranks it
  (`baz_vibe::Features::FELT_LOW` states the evidence and the cost); and a
  reading below one BPM is treated as the absence it is
  (`Features::tempo_detected`) and dropped from the quantiles, the median and
  both named ends.

  **The margin alone was not enough, which is why the fold mattered.** 206 of
  his 5 076 tracks read 0.0 BPM, and a hundredth of 5 076 is 50 — inside that
  block — so the shipped block still named a detection failure as the slowest
  record he owns. On the same library it now reads:

  | | before | after |
  |---|---|---|
  | Slowest | *(a 0.0 BPM reading)* | DJ Yoda — Lonely Piano, 91 |
  | Fastest | Frank Zappa — Stevie's Spanking, 180 | The Andrews Sisters — The Jumpin' Jive, 178 |
  | p05–p95 | 91–167 | 98–165 |
  | median | 127 | 128 |

  The median barely moves, which is the point: 54 tracks were above 180 BPM
  and the fold only reaches those. The entry below is kept for the reasoning.

  *Originally: written up as `docs/WORK.md` item 79, which the owner named the
  most important thing outstanding.* *(The owner, 2026-08-17: "the 'what baz heard' classified Day &
  Night by thundercat as the fastest… it really isn't.")*

  He is right, and the cause is measurable. The top of the tempo ranking on
  his own 5 076-track library:

  ```text
  194.9  Thundercat — Day & Night
  192.2  Walk On By
  191.5  Maurice Jarre — Lara's Theme (Swing Version)
  191.4  Orlando di Lasso — Matona mia cara
  190.6  Klára Körmendi — Childish Chatter, for piano
  ```

  A Renaissance madrigal and a solo piano miniature are not at 190 BPM. These
  are **octave errors** — beat trackers routinely report double or half the
  felt tempo, and the top of an argmax ranking is exactly where they collect.
  The bottom is worse in its own way: the three slowest read `0.0`, which is a
  detection failure rather than a tempo.

  **And the inconsistency is mine.** The same block already states the tempo
  *range* as p05–p95, precisely so one bad reading cannot describe a library —
  and then names the extremes with an argmin and an argmax, which is the one
  place a single bad reading gets a sentence to itself.

  **Wanted, in order of confidence:**

  1. **Name the extremes from a robust rank**, not the end. The record at the
     2nd percentile is still *the quiet end of your library* and cannot be one
     misdetection.
  2. **Fold tempo into a sane band** (roughly 60–180 BPM) by halving or
     doubling before anything ranks it, which is what beat-tracking libraries
     do and what would make the tempo axis itself better as well as the
     reading.
  3. **Drop `0.0` from consideration**, since it is an absence and not a
     measurement.

  This is the *check me* framing working exactly as designed
  (`docs/design/24-what-baz-heard.md` §2): the block named a record, its owner
  knew in one second it was wrong, and the analysis is what has to answer.

- ~~**Right-clicking in a playlist resets the scroll position.**~~
  **Shipped 2026-08-17** (`docs/WORK.md` item 81). The suspicion below was
  close and not quite right: nothing rebuilt the list. iced diffs the widget
  tree **by position**, so a stack level that existed only while a layer was
  open moved every widget beneath it one level down the moment the menu
  appeared — and a scrollable that moves levels is a new scrollable, at the
  top. Every floating layer is stacked always, empty at rest. *(The owner, 2026-08-17.)* Not diagnosed. Suspicion is that opening the context menu
  rebuilds the list and the scrollable comes back at the top rather than at
  the offset it was holding — the same shape as the bugs the `scroll_offset`
  fields on other places exist to prevent. Reproduce first: right-click deep
  in a long playlist and watch whether the offset survives the menu opening,
  the menu closing, and an action taken from it.

- ~~**Now Playing should fit its content, and the heart should belong to
  it.**~~ **Shipped 2026-08-17** (`docs/WORK.md` item 82), and revisited twice
  since on his word: the placard fits its content up to the measure, the
  heart's slot is mirrored by an empty one so the *title* lands on the
  composition's axis rather than the title-and-heart pair, and the title is set
  at the display rung and fitted with a visible ellipsis. *(The owner, 2026-08-17: "can you make the now-playing fit the content up to
  a max width and ensure the heart is snapped to the right hand side of that
  box so it doesn't appear to be off on its own.")*

  The block takes the full measure whatever is in it, so the favourite mark
  ends up against the window's edge with a stretch of nothing between it and
  the title it belongs to — it reads as a control of the *page* rather than of
  *this song*. **Wanted:** the block sized to its content up to a maximum, and
  the heart against the right edge of that box, so proximity says what it is
  attached to.

- **A library's own spread is measured, known, and never shown.** **Shipped
  2026-08-16** — both wanted forms, evidence in
  `docs/design/impl/what-baz-heard/`. *(The owner,
  2026-08-16: "so we're sort of making a determination based on my music pool?
  that there are certain signals that stand out way more than others? is there
  a way to make that available to users on a per-library basis?")*

  Yes to both halves, and the second is nearly free — everything needed is
  already in the analysis store.

  Measured on the owner's own 5 076 analysed tracks, the p05–p95 span of each
  drawn dimension, as a share of the widest one in **that** library:

  | dimension | span | in real units where they exist |
  |---|---|---|
  | Texture | 100% | |
  | Tempo | 96% | 91 → 167 BPM |
  | Dynamics | 65% | |
  | Energy | 53% | |
  | Brightness | 51% | |

  **The caveat is load-bearing and this entry is worthless without it.** Those
  are raw bliss features in different units — spectral flatness against
  loudness variance — so the column does *not* say texture is twice as useful
  as brightness. Comparing dimensions against each other needs a perceptual
  normalisation nobody here has. What it does support is comparing **one
  dimension across libraries**, and spotting the degenerate case: a collection
  of solo piano has no meaningful brightness axis, and a DJ set has no
  meaningful tempo axis.

  **And it exposes something about the rank axis worth stating.** A rank axis
  spreads whatever it is given across the full −2…+2 by construction — that is
  exactly why the line is always fillable, and why it fixed the *"dots aren't
  following my line"* failure. The cost is that **every dimension looks
  equally responsive whether or not the library varies on it at all.** Draw a
  tempo curve over a library with one tempo and the dots follow the line
  perfectly while the music does not change. Nothing on screen could tell you.

  **Both wanted forms are built**, per `docs/design/24-what-baz-heard.md`:

  1. **The degenerate axes are named.** Opened, a line whose dimension this
     collection barely varies in says so in the alert voice —
     *your music barely varies in brightness — this line will move the list
     very little.* The threshold is measured rather than judged:
     `cargo run -p baz-vibe --bin vibe-spread` puts the narrowest
     genuinely-varying axis of a real 5 076-track library at 0.392, and
     `FLAT_AXIS` is 0.12.
  2. **A "what Baz heard" reading** stands on the door, where the hour was
     paid for: the quietest, loudest, slowest and fastest records **by name**,
     the tempo range in BPM, and how many of them have never been played. Not
     a dashboard — a few lines, and every one of them either checkable against
     a record the listener knows or actionable.

  What is deliberately **not** there is the cross-dimension comparison this
  entry's own table warns about: *most varied in texture, least in
  brightness* is arithmetic over incommensurable units, and it stayed out.

  **Also not there, and this one was built first and then measured out.** A
  mood that a library cannot answer saying so on its own tile is the obvious
  sibling of the flat-axis flag, and it does not work: on a library holding
  no gregorian chant, no bagpipes and no gamelan, those requests draw pools
  of 175, 246 and 187 against the six real moods' 157–252, and `gregorian
  chant` returns the highest similarity of the lot. CLAP text-audio
  similarities are not comparable across prompts — the same wall
  `crates/baz-vibe/src/bin/word-probe.rs` hit three times — and *does this
  library contain X* is exactly a cross-prompt question. Reproduce with
  `vibe-spread STORE "gregorian chant" ...`.

  Related: `docs/design/23-the-three-dimensions.md` asks whether the semantic
  step earns its place at all. If it does not, this becomes the main evidence
  that the listening step did anything — which is the argument for having
  built it first.

- ~~**A song whose drive is not mounted looks exactly like one that
  plays.**~~ **Shipped 2026-08-17.** Every track surface — a record's page, a playlist,
  the queue, favourites, a draft — draws such a row dimmed and says
  *· drive not connected* beside its title. Dimmed **and** worded, because a
  reading that rested on telling two inks apart is the one thing nothing in
  this product may do; and beside the title rather than instead of it, because
  what the row *is* has not changed, only whether you can play it.

  **The knowing was already here**, which is the part worth recording. This
  entry said *"the hard part is not the badge, it is knowing"* and asked for a
  root-level answer on the rescan clock. `Shelf::unavailable` has been exactly
  that all along: cleared at the start of every pass, filled by the folders
  that pass could not walk, so it describes the latest attempt and clears
  itself when the drive comes back. The first attempt at this shipped a
  second probe on the same clock before noticing — `crate::reach` is what
  survived, and it is now only the join, a path-prefix test a row can afford
  per frame.

  *(The owner, 2026-08-16: "we need to show beside songs when they are not
  available due to the drive not being loaded or being removed.")*

  baz keeps a row for every track it has scanned, and it is right to: an
  unplugged disk or an unmounted share is a **temporary** absence, and the
  scanner's four positive-evidence gates exist precisely so that a missing
  root never prunes the index. But the library says nothing about it. Every
  row looks playable, search returns them, a playlist containing them looks
  whole, and the only way to find out is to press one and meet a decode
  failure in the health log — which is the wrong end of the interaction.

  It matters more here than in most players because the owner's own library
  lives on an SMB share reached through gvfs: *every* track is one unmount
  away from this state, and the same is true of anyone with an external drive.

  **Wanted:** a per-row reading — beside the row rather than instead of it,
  and carrying its meaning in more than a colour — that says this file is not
  reachable right now. Plus the honest consequences: an unavailable track is
  not queued by *Play album*, a playlist says how many of its songs are
  currently reachable, and the reading clears itself when the drive comes
  back.

  **The hard part is not the badge, it is knowing.** Answering it per row per
  frame means a `stat` per visible track, which is exactly the kind of
  per-frame filesystem work the wall must never do — and on a network mount a
  `stat` on a dead share can block for seconds. So this needs a *root-level*
  answer (is this root reachable, once, on a schedule) that rows read for
  free, with the five-minute rescan that already exists as the natural clock.
  Design that first; the mark is easy once the fact is cheap.

  Related, and deliberately separate: `Library::forget_paths` and the Settings
  prune flow already handle the **permanent** case, and must not be reached by
  this one — a share that is merely unmounted has not been deleted.

- **A skipped file has no name anywhere a listener can see it.** **Closed
  2026-08-13.** Each `ScanEntry::Failed` path and reason now enters the bounded
  health history behind the app-bar bell; the terminal line remains diagnostic
  parity rather than the only listener-facing route. The prior count-only
  status line cost an album: fourteen Frank Zappa MP3s sat outside a 3 735-file
  library with no visible explanation. The log remains bounded and non-modal.

- ~~**The density cache still decodes one size for three steps.**~~ **Closed
  2026-08-14 — it had already been taken, and this entry had gone stale.** `02`
  §2.7 priced it (at `Dense` the LRU held 320² thumbnails for ~200 px tiles,
  2.5× the pixels needed) and this entry said the density-aware decode size
  *"stays deliberately untaken"*, on the argument that it would make the
  cache's contents depend on the setting. Both halves were answered without
  this line being updated: `app.rs` requests
  `density.art_max_px().min(art::THUMB_PX)`, so Dense asks for 200 and
  Spacious for 320; and the objection is handled by **retry rather than
  invalidation** — a decode that completes too small after the step loosened is
  re-queued for that one id (`ThumbJobs::retry`, which prepends rather than
  replacing), so a step change costs the covers that are actually short of
  pixels and not the cache.

  Kept as a closed entry rather than deleted, because *why it was closable* is
  the useful part: the reversal this line asked for was *"a measured
  decode-latency or memory problem on a real large library at Dense"*, and
  item 37 supplies the measurement it was waiting for — Dense is now the
  **most** expensive density for resident art (336 tiles at 200 px = 51 MiB at
  a 4K window) precisely because it hangs the most tiles, which is the opposite
  of the arithmetic this entry was written against.

- ~~**A rare flake in `a_rate_change_is_refused_by_the_bit_perfect_default`**
  (`crates/baz-core/tests/playback.rs`).~~ **Closed 2026-08-17 — reproduced,
  diagnosed, fixed, and the assertion is untouched.**

  The guess recorded here was the 16-sample sink and producer/consumer
  ordering. **Both were wrong**: `OfflineSink` is synchronous and drops
  overflow, so it cannot race anything. What was right was the other half of
  the guess — *a different error surfacing first under load* — and the load
  that mattered was not CPU but **a second process**.

  The fixtures live at fixed paths under `CARGO_TARGET_TMPDIR`, and the
  `OnceLock` that builds them guards one process only. Two runs of the binary
  at once — a workspace run beside a build agent, exactly the reported
  condition — put one process's writer and another's decoder on the same WAV.
  A WAV caught mid-write has a header and no `data` chunk, the prefetch thread
  fails to decode track 1, and `produce` propagates that through `join()??`
  **before** it ever reaches the rate-change check. The test then reports
  `wrong refusal: decode error: unsupported feature: wav: missing data chunk`,
  which looks nothing like a race and is one.

  Starting eight copies of the binary together **reproduced it 2 runs in 8** —
  the step that turned a year-old guess into a cause.

  The fix is a one-step publish: every fixture is written under a name the
  process owns and `rename`d into place, so a reader sees a whole file or the
  previous whole file, never half of one. Applied to all four WAV writers, the
  raw layout WAV, and both FLAC encoder branches (the ffmpeg one gained an
  explicit `-f flac`, since the scratch name no longer carries the extension
  it used to infer the muxer from — verified by hand against real ffmpeg).
  Afterwards: **24/24 concurrent single-test runs green**, and four concurrent
  copies of the full `playback` and `engine` suites, 496 test executions, all
  green.

  `tests/engine.rs` had the identical defect and had simply never fired; it
  got the same treatment, plus a wrap around the ReplayGain fixtures so their
  write-then-tag read-modify-write happens on the private name — atomic
  publish alone would still have let one process tag another's already-tagged
  file.

- ~~**A deleted *directory*'s tracks still linger in the index.**~~ **Closed
  2026-08-14 by the Settings preview/confirm prune.** Removal landed with
  **ADR-0010** (this entry
  said ADR-0011 for two months; that is the volume ADR) and deleting a *file*
  now clears its row on the next scan — but only under positive confirmation,
  and one of the four gates is "the file's parent directory is present". So
  `rm -rf ~/Music/Artist/Album` leaves eight rows behind, deliberately: from the
  filesystem's side a deleted folder and a mount point that is not mounted right
  now are the same `NotFound` for every path below, and wrongly wiping a present
  listener's library is not a bug worth trading a cosmetic stale row for.
  **The unavailable-root guarantee stands.** A completed root walk now
  nominates missing descendants separately; unavailable, cancelled and
  unreadable roots nominate nothing. Settings reveals every exact path before
  `Prune index`, which reuses the reversible tombstone mechanism.

  **What would settle it**, in preference order: ~~(1) a *user-initiated
  prune*~~ — **the mechanism shipped (ADR-0042)**: `Library::forget_paths`
  deletes exactly the rows a listener names, and keeps their first-seen in a
  tombstone so that being wrong — the share was only unmounted — costs a rescan
  and nothing else. That reversibility is the whole reason a listener-initiated
  forget would be mechanically reversible. **The owner explicitly rejected
  that control on 2026-08-10:** if someone wants a record removed, they delete
  or move its files out of the held library; baz should prune the index. Do not
  rebuild `Forget this record`. The wider *"these rows point at files I cannot
  find; remove them?"* surface is the shipped exact Settings preview. (2)
  remembered mount points, so "this directory is
  gone" can be distinguished from "this directory's filesystem is not attached"
  — **now the preferred route**, because automatic pruning needs that signal.
  ~~(3) a per-row record of which root a track came from~~ —
  **shipped (ADR-0022)**, and it did replace gate 2, but it does not touch this
  case: a deleted album folder and an unmounted one are still the same
  `NotFound` from below whichever root recorded the rows.

- ~~**The index has no notion of which root a row came from.**~~ — **closed
  (ADR-0022).** Schema v8 records the root on every row and adds a `roots`
  table, and removal's second gate now reads that record instead of testing
  `starts_with(root_being_scanned)` — which was wrong the moment two roots
  could nest or a file could be reached from both. baz holds an ordered list of
  folders (`config.toml`'s `music_dirs`, migrating a legacy `music_dir`
  silently), each with its track count and last scan in the Settings place,
  and an absent folder now prunes nothing from any root and does not fail the
  pass. Pre-v8 rows are adopted at launch by the front end, which is the one
  place that knows which folder they came from.

  ~~**What remained was the rootless population.**~~ **Closed 2026-08-14:**
  Settings now offers `Review unheld paths`, exposes every exact row behind the
  existing count, and requires `Remove from index | Keep`. Confirmation uses
  the same transactional removal and first-seen tombstones as folder removal;
  files, playlists, history and the current run are untouched. A listener may
  still add the folder back instead, which adopts and refreshes the rows.

- ~~**Removing a music folder loses its tracks' `first_seen_ns`**~~ (ADR-0022
  §4) — **closed (ADR-0042).** The tombstone this entry named was designed and
  built: schema v9's `forgotten` table keeps the path and the first-seen of
  every row a listener tells baz to stop holding, the rescan that finds the
  files again spends it, and the memory is consumed by that and swept at open,
  so it cannot accumulate. ADR-0022 §4's accepted price is withdrawn in place
  and the Settings sentence says so. Proved through the product, driven by
  presses, in `docs/design/impl/forget-and-remember/`: the ADDED wall before the
  round trip and after it differ in **zero pixels**, against timestamps planted
  four years in the past.

  **What it does not repair**: a folder removed *before* v9. Nothing recorded
  the fact, so there is nothing to restore — the same wall ADR-0019 §5 hit. The
  fix is prospective and it is the last such loss.

- ~~**`config.rs` is a hand-rolled single-key TOML writer**~~ — **closed.**
  ReplayGain's persisted setting took the configuration from one key to five,
  which is the growth this entry was waiting for, so `config.rs` now reads and
  writes with the `toml` crate. Three crates entered the lock file (`toml`,
  `serde_spanned`, `toml_writer` — the parser and `serde` were already in the
  graph), all on the existing licence allowlist. Reading stays defensive and
  **per key**: a value baz cannot understand takes its own default and leaves
  its neighbours alone, because a `#[derive(Deserialize)]` would fail the whole
  document over a mistyped pre-amp and cost a listener their music folder.

## Asked for on 2026-08-20, not yet built

- ~~**The Flathub submission is blocked on network shares.**~~ **Fixed and
  measured 2026-08-20, in a real sandbox**, which is the only place this
  question has an answer. The Flatpak was built, installed and probed on the
  owner's own machine.

  Two grants were missing and only one of them is obvious.
  `--filesystem=xdg-run/gvfs:ro` makes the desktop's mounts *visible*.
  `--talk-name=org.gtk.vfs.*` makes them fully *readable*: without it,
  traversal works and enumeration of a mount root does not, because gvfs
  answers that one over D-Bus. Measured, inside the sandbox:

  ```text
  $ ls '…/smb-share:server=…,share=music'          → Input/output error
  $ ls '…/smb-share:server=…,share=music/CDs/FLAC' → 65daysofstatic  ABBA  …
  ```

  A listener whose library root *is* the share would have added a folder baz
  then reported as empty — the worst kind of failure, because nothing is
  broken and nothing says so. With both grants the same path lists what it
  lists outside the sandbox.

  Read-only is now proven rather than promised: `touch` inside the share
  answers *Read-only file system*.

- ~~**Crossfade.**~~ **Shipped 2026-08-22** — ADR-0044, built in the shape it
  describes. The producer mixes the overlap, the front end says where a fade is
  allowed, `bit-perfect` becomes conditional and says so, and an album's own
  seam is still sample-for-sample exact with a fade configured
  (`a_record_is_bit_exact_with_a_crossfade_configured`). The original entry and
  its three questions follow.

- **Crossfade.** *(The owner: "another backlog item: crossfade" … "enable
  disable as a control and a setting for how long".)* So the surface is
  settled: a switch and a duration, in Settings → Playback beside the gapless
  and ReplayGain controls, because what it reads is the player.

  **The engine half is the work.** baz's boundary policy today is
  drain-and-restart at a track edge (`docs/BACKLOG.md`, "Skip and seek are
  drain-and-restart"), and a crossfade is the opposite shape: two decoders
  alive at once, their outputs summed, for the duration of the overlap. That
  means the pump path grows a second source and a mix stage, and the questions
  worth answering before any of it is written are:

  **All three are answered now, in [ADR-0044](../adr/0044-crossfade.md)**, which
  is what this entry said had to happen before a line was written. The short
  version, and the shape it settled on:

  1. **A gapless boundary is not faded** — and the engine cannot know where one
     is, because it plays a list of paths and *album* is a library fact it has
     never had. So the **queue** carries `fade_into_next`, set by the front end
     that built the run, which makes the setting mean *between records*.
  2. **The equaliser needs no decision** (it is the listener's, after the sum).
     **ReplayGain** does: the fade plays under the outgoing track's gain and
     the producer pre-scales the incoming head by the ratio of the two tracks'
     tags. Exact in track mode with tagged files, a no-op inside an album, and
     inexact by a stated amount where the engine's resolved gain and the tags
     disagree.
  3. **A skip does not crossfade.** *Next* means now, and it falls out of the
     architecture for free — a skip tears the session down, so there is no held
     tail to mix.

  And the shape that makes it affordable: **the producer mixes the overlap, not
  the pump.** Every track after the anchor is already decoded whole before it
  is pushed, so the tail can be held back and summed into the next head under
  equal-power ramps where the samples already sit — the realtime path does not
  change by a line. Two more findings are in the ADR: a fade never crosses a
  rate change, and mixing is not bit-perfect, so the signal path has to say so
  while a fade is configured.

## Interface

- ~~**Light theme variant**~~ — **closed.** Reading Room now ships beside
  Closing Time, with Stone and Plaster completing the four-room polarity
  system; Settings also accepts validated local JSON themes.

- ~~**No readout for the direct signal path.**~~ **Closed 2026-08-14.** The
  bottom bar remains intentionally quiet for direct shared mode, while Now
  Playing's optional local facts cycle reads the complete retained
  `PlayerState::signal_path`: source/output rates, direct vs resampled and
  shared vs exclusive. The Debug session log retains the detailed event too.

- ~~**No settings surface at all**~~ — **shipped, and it is now the pattern.**
  The rail holds a third panel: one heading, one sentence per section, the
  controls, and a readout where the engine has something to say about the here
  and now. ReplayGain is the first section; the next setting is another block
  in the same scroll rather than a new surface. Why a rail panel rather than a
  gear popover — the progressive-disclosure layer already exists, it cannot
  cover the covers or the transport, and it inherits three dismissals iced 0.13
  gives no primitive for — is argued in `panels.rs`.

- ~~**Music folders are typed, not picked.**~~ — **shipped** (ADR-0025). The
  add-a-folder row now carries `Browse…`, the desktop's own picker through the
  XDG portal (`rfd` 0.17, portal-only: one new crate on Linux, no gtk, deny
  green). The text well stays beside it, load-bearing rather than legacy: a
  dialog cannot name an unmounted share, and every act keeps a visible pointer
  target when no portal service is running. ~~The first-run screen still asks
  for a typed path only.~~ — **shipped** (doc 11 §5 P1): the first-run screen
  now carries the same `Browse…` beside its field, checks the typed path on
  the blocking pool, and takes a dropped folder where the toolkit delivers
  drops (X11 only; winit 0.30's Wayland backend has none — recorded in
  ADR-0025 §3's superseded clause).

- ~~**Music folders cannot be reordered in the interface.**~~ **Closed
  2026-08-14.** Each Settings root row now carries explicit Up/Down controls in
  the existing word-control grammar. End moves are disabled, movement stands
  down during a scan or removal confirmation, and an adjacent swap immediately
  persists the ordered `music_dirs` list. It starts no work and touches no
  files or indexed rows; the next scan consumes the new order. A drag handle
  was unnecessary for a normally short, exact list with accessible steppers.

- ~~**Panel hiding**~~ — **shipped.** The right-hand rail holds one panel at a
  time (album, queue or settings), each carries a ✕, Escape closes what is
  showing, `Q` toggles the queue, <kbd>Ctrl</kbd>+<kbd>,</kbd> the settings,
  and <kbd>Ctrl</kbd>+<kbd>B</kbd> dismisses the rail and
  brings back what it dismissed. The shelf reflows to the reclaimed width and
  re-virtualizes at it. The state machine is `crates/baz/src/panels.rs` — pure,
  iced-free and unit-tested, per ADR-0006 layer 1.
  **Visibility is deliberately not persisted**: every panel is contents-driven
  and none's contents survive a restart in a way that would make reopening it
  useful (the album panel needs a selection, which is session state; the queue
  lives in the engine process and is never re-sent at launch; the settings are
  a place you go and then leave), so a remembered "open" would cost the shelf
  340 px on every launch to display the words *Nothing queued*. That the
  settings panel's *contents* are now persisted does not change this — full
  argument in `panels.rs`.

- ~~**The queue is a view, not a control.**~~ — **closed end to end.** The
  engine half closed first (ADR-0014): `Command::JumpTo { position }` plays
  the entry it names, and `Command::UpdateQueue { paths }` removes, reorders
  and appends without stopping the music (an edit that misses the playing
  track disturbs no delivered sample), with `Event::QueueChanged` carrying
  the engine's re-derived playing row. The surface half followed piecewise
  and finished with doc 09 §13 step 5: a row click jumps, the ✕ removes,
  the ▲▼ steppers reorder (`queue_edit::shifted`, the cursor following its
  track), and the `+` transfers toward the picker — the queue place and the
  playlist page are one editor (09 §8.2). The drag shipped last, closing the
  step (its own entry below).

- ~~**The queue cannot be built from a record.**~~ — **closed by the
  picker's Queue row** (doc 09 §8.1; ADR-0023's accepted amendment): `Add
  to…` on the record's page, or a track row's `+`, then the picker's first
  row — `UpdateQueue` with rows appended, the music undisturbed, two presses
  inside W8's band-C budget. The dedicated `Queue album` control is
  **withdrawn before being built** (a second control sending the picker
  row's message — L8.6). Its one-press accelerators resolve to the picker's
  Queue row as their on-screen control, and both shipped: **shift-click**
  (doc 09 §13 step 7 — shift turns *open the record* into *queue the
  record*, nothing sounding unasked) and **the context menu's `Queue` item**
  (step 4 — the mirror layer's presses are the `+` then the picker's Queue
  row, made for you).

- ~~**Playlist reorder and add have no drag**~~ (ADR-0024 §6 layer 3,
  deliberately last; resequenced by doc 11 P5) — **shipped**, as the
  hand-built widget on the `groove.rs` precedent (`crates/baz/src/drag.rs`):
  one investment paying all three surfaces — queue reorder, playlist
  reorder, and drag-to-add onto the standing panel's rows. Press a row past
  the 8 px threshold and an insertion line rides the boundaries; release
  commits one whole-list `UpdateQueue` or one atomic file save; a drop on a
  panel row appends to that file. Esc discards; `CursorLeft`/`Unfocused`
  commit (the groove's capture lessons, inherited and pinned by tests). The
  ▲▼ steppers, the `+` and the picker remain the visible routes — the drag
  is sugar, exactly as the ADR ordered it. Captures at
  `docs/design/impl/drag/`.

- ~~**A missing playlist entry cannot be repaired in place.**~~ **Shipped
  2026-08-17** — `docs/design/impl/locate-missing-entry/`. §3's surface, built
  to its own terms: `crate::repair` proposes and cannot write; the candidates
  are **filename** matches, not tag matches, because a missing entry's
  `#EXTINF` came from whatever wrote the playlist and a tag match's failure
  mode is a confident swap the listener cannot see; *"under a current root"*
  needed no code, since the index holds exactly what the scanner walked; and
  the order is shared path tail, so a remounted drive's true match leads
  without the ordering claiming to know anything about likelihood.

  The control is a magnifier in the slot a missing row leaves free — an entry
  whose file has gone cannot be favourited, so the heart's place is spent on
  the one act the row can offer. Its card is `crate::menu`'s float opened by a
  **left** press, which makes `Target::LocatePlaylistEntry` the only target
  outside the mirror layer; a test pins that rather than leaving it to be
  rediscovered. The write goes through `edit_open`, so a repair inherits the
  externally-edited re-read, the save and the undo step.

  Driven end to end on a real X server against a playlist with a deliberately
  dead path: one press on one candidate, `2 of 3 · 1 missing` becomes
  `3 tracks · 4:48`, and exactly one line of the file changed.

- ~~**The playlists folder is not shown in Settings → Library.**~~ **Closed
  2026-08-14.** The exact listener-owned directory now stands beside the music
  roots with `Open folder`. Linux uses the desktop portal with a correctly
  percent-encoded file URI; macOS and Windows use their native file managers.
  Failure enters the canonical health history, and the action never parses,
  moves or edits a playlist.

- ~~**The settings steppers' marks do not ride the transport's hover tween.**~~
  **Closed 2026-08-17** — `docs/design/impl/stepper-ink/`. The price this
  entry quoted was the right one and slightly understated: six
  `motion::Control` identities rather than two, because there are three
  stepper rows, plus the two-line `mouse_area` every other icon button carries
  and `Ink` threaded into `settings::view`. `theme::glyph_ink` — the whole
  ladder with its 90 ms tween — already existed; the steppers were the last
  icon button in the product still reading `glyph_opacity`, which is that
  ladder with the pointer's part left out. **Six identities and not one**: a
  shared identity would light all six marks whenever the pointer found any of
  them. Measured on a real X server — mark peak 137 at rest, 232 under the
  pointer, and the `−` beside the hovered `+` unmoved at 137.

- ~~**No keyboard route out of the search field.**~~ **Fixed 2026-08-19.**
  <kbd>Tab</kbd> is the route, and it is the third exception to the focus rule
  after <kbd>F11</kbd> and <kbd>Esc</kbd>: it is the only key on the board
  whose meaning is *leave here and go to the next thing*, so a field that kept
  it would be a room with no door. See `crates/baz/src/focus.rs`.

  The entry below it is kept, because the *reason* is still exactly right and
  still describes every key that is not Tab: `text_input` captures what it is
  given, and `crate::keys` honours that rather than second-guessing it.
  Transport keys are bound (`crates/baz/src/keys.rs`) and remain the field's
  while the caret is in it.
  - ~~**<kbd>Esc</kbd> takes two presses to peel a query you are still
    typing.**~~ **Fixed 2026-08-17** —
    `docs/design/impl/escape-in-the-well/`. The claim that this needed "a
    focus-aware shell (or a toolkit that reports focus synchronously)" was
    **written against iced 0.13 and never revisited**: baz is on 0.14 and
    `keys.rs` has read `iced::event::Status` into its own `Focus` for some
    time. `Captured` *is* that synchronous report, and it says the one thing
    needed — the caret is in the well. A captured <kbd>Esc</kbd> now binds to
    `Message::EscapeInField`, which clears the query on the same press iced is
    blurring on, and peels nothing else: a press the field has already spent
    must not also take a layer out from under it, so an empty well gets the
    blur alone rather than sending you home. Proven on a real X server, not
    only in unit tests — one press, query gone, wall back, still on Library.
  - **<kbd>Ctrl</kbd>+<kbd>B</kbd> still asks for nothing while the caret is
    in the well**, and neither does any other chord. **This is the focus rule
    working**, and `a_focused_text_field_swallows_every_binding` pins it.
    Letting modified keys through is a real design change with a real risk of
    taking <kbd>Ctrl</kbd>+<kbd>A</kbd>/<kbd>C</kbd>/<kbd>V</kbd>/<kbd>X</kbd>
    off the field, so it is a decision to make rather than a defect to fix.
    Both behaviours are captured in `docs/design/impl/search-in-lane/05`
    and `06`.

- ~~**No shortcut discovery in the interface.**~~ **Shipped 2026-08-18.**
  <kbd>?</kbd> opens a card over whatever you were doing: four groups —
  playing, going places, changing things, getting out — with the modifier
  named for the platform, so a Mac listener reads `Cmd` and not a key they do
  not have.

  **It cannot name a key that does nothing.** Every row comes from one table
  in `crate::keys`, and a test walks every row back through `binding_for`; a
  second assertion fails if a row is added and not covered, so the test cannot
  pass by ignoring the new one. A discovery surface is the documentation a
  listener trusts immediately and blames themselves for.

  **And it needed a visible control before it could ship**, which the keyboard
  mirror rule caught rather than a reviewer: `?` alone would have been a card
  about keys reachable only by the people who did not need it. Settings gains
  `Show shortcuts`. The app bar was considered and refused — its lane is the
  scarcest space in the product and a card read once does not earn a
  permanent slot.

  **What it cost, stated**: <kbd>Shift</kbd>+<kbd>/</kbd> used to be a third
  spelling of *focus search*, and `?` used to be an ordinary query character.
  Bare <kbd>/</kbd> still opens search, and once the well has focus the focus
  rule hands it every key — so `?` types normally *inside* a query and only
  *beginning* a search with one has changed.

## Platform integration

- ~~**No application icon.**~~ — **shipped on Linux and in the window.**
  `packaging/icons/` holds the SVG master and the hicolor PNG ladder, the
  desktop entry names it, the Flatpak and the Linux tarball install it, and
  `app.rs` decodes the 64 px PNG into `window::Settings::icon` (Windows and
  X11; winit supports per-window icons nowhere else).

- ~~**MPRIS Previous is a documented no-op.**~~ **Closed.** The front end sends
  `Command::Previous`; MPRIS serves the request and publishes
  `CanGoPrevious` from `PlayerState::previous_enabled()`. It restarts past the
  engine's three-second threshold, otherwise steps back, and restarts at the
  head, matching the resident transport and media key.

## ReplayGain

- ~~**No ReplayGain at all.**~~ — **closed for the reading half (ADR-0013).**
  baz honours the `REPLAYGAIN_*` figures files already carry, in off / track /
  album modes with a pre-amp and clipping prevention, applied through the same
  gain stage as the volume and reported through the same `VolumePath`.
  ~~The controls are unbuilt~~ — **also closed**: the settings panel carries
  the modes, both pre-amps and clipping prevention, and a readout that renders
  `applied_centidb` and explains the `source` (`no_tag` reads as a fact about
  the file, `disabled` states no figure at all). It is remembered across
  restarts in `config.toml`'s `[replaygain]` table.
