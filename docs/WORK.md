# baz — the work queue

> **This file answers one question: what is next?** It holds the rules and one
> line per item. Each item's detail — its brief, the owner's words, the
> evidence and the acceptance — is in `docs/briefs/`, linked from its line.
> An agent working an item reads the rules here and that item's brief.
>
> **The rule.** Every item here is one of four states, and an item leaves only
> by being **done** or by the owner saying it should go. "Blocked on a
> decision" is a *note on the item*, never a reason to delete it — that failure
> has happened, and this file exists because of it.
>
> | state | means |
> |---|---|
> | **next** | ready to start, in the order listed |
> | **doing** | an agent has it right now |
> | **waiting** | needs a decision from the owner, named on the item |
> | **done** | shipped and on `main` |
>
> **Every agent updates this file in the commit that lands its work** — moving
> its item to done and adding anything it discovered. A branch that changes the
> product and not this file is incomplete.
>
> **Keep it one line per item.** A new item gets a brief in `docs/briefs/`
> (`NNN-short-slug.md` for a numbered item) and a line here that links to it.
> What an item found, decided and shipped goes in its brief and in
> `CHANGELOG.md`, not here. Done items keep their line so that a reference to
> *item N* elsewhere still resolves.
>
> Where the other documents fit: `CHANGELOG.md` is what shipped, and
> `BACKLOG.md` is everything not done yet — deliberate deferrals, known gaps,
> and, in *What the owner asked for*, his asks verbatim with their fate.
> `docs/archive/` holds closed history moved out of these files, including
> `archive/NEXT-STEPS.md`, the plan that got the project to its first release.
> **This is the ordered queue.** If they disagree, this one is wrong — fix it.
>
> ## How this list is ordered
>
> **Functional work comes first.** The owner, 2026-08-10: *"please ensure we
> prioritise functional changes"*. A functional change is one that alters what
> baz can *do* — a file that would not play now plays, a library fact that was
> wrong is right, something that could not be installed can be. An interface
> change makes what it already does easier or nicer to look at. Both are worth
> doing and this project has shipped a great deal of the second; the ordering
> rule is that the first does not wait behind the second.
>
> **This rule exists because the queue had drifted.** Every item on it was an
> interface item, while `BACKLOG.md`'s *"Known gaps in shipped features"*
> section held formats that do not play, an index that keeps deleted folders
> and a stamp that is lost on removal — none of them queued, because a backlog
> is where things go to be *reasoned about* and this is where they go to be
> *done*. The gaps below were promoted out of it on the strength of that
> sentence.
>
> **What still comes before everything:** a defect the owner is looking at.
> A report from him is a functional change by definition, because the thing he
> is looking at is the product.
>
> The public-beta scope and the phases (A–K) that ordered the work so far are in
> [`briefs/phases.md`](briefs/phases.md).

## Next

In order. Start at the top.

- **59.** [How the engine is prompted](briefs/059-how-the-engine-is-prompted.md) — partly answered 2026-08-15; needs a scored run against the baseline corpus.
- **60.** [1.8 GB, and where it goes](briefs/060-memory-1-8-gb-and-where-it-goes.md) — measured 2026-08-15 and half fixed; the remaining half (one shared model session) needs a time measurement.
- **64.** [Lyrics](briefs/064-lyrics.md) — not started.
- **65.** [Ratings](briefs/065-ratings.md) — not started.
- **66.** [Rule-based playlists](briefs/066-rule-based-playlists.md) — not started.
- **67.** [Tag editing](briefs/067-tag-editing.md) — not started.
- **68.** [A folder view](briefs/068-folder-view.md) — not started.
- **77.** [One control style for quiet acts](briefs/077-one-control-style-for-quiet-acts.md) — half done 2026-08-15; the quiet-act sweep over `theme::word_button`'s call sites is left.
- **78.** [A keyboard route to the things a pointer can reach](briefs/078-keyboard-route-to-pointer-things.md) — mostly done 2026-08-21; the panels are left.
- **79.** [The analysis has to be worth the claims made about it](briefs/079-analysis-worth-its-claims.md) — marked not started.
- [Show baz's own RAM and CPU usage in Settings → Debug](briefs/settings-debug-resource-usage.md) — backlogged by the owner 2026-08-14; unnumbered.

## Doing

Nothing. Where the work stood when the last session ended is in
[`briefs/status-2026-09-03.md`](briefs/status-2026-09-03.md).

## Waiting

Each needs the owner; what it needs is named in its brief.

- **57.** [Smart shuffle](briefs/057-smart-shuffle.md) — deferred by the owner 2026-08-20 until one of the two experiences is chosen.
- [Doc 19 §5's five decisions](briefs/status-2026-09-03.md) — which layout, which section header, listening before being asked, the *haven't played in a while* control, *more like this* on the wall.
- [Whether the bottom bar names the album](briefs/049-bottom-bar-artist-line.md) — item 49's remaining half.
- [Whether the playlist tile's empty second caption line carries a fact](briefs/043-playlists-strip-says-what-librarys-says.md) — from item 43.
- [Does baz's chrome spend an accent that is not playback truth?](briefs/chrome-accent-exception.md) — keep the stated exception, or take the reversal.
- [May baz make its first network request?](briefs/first-network-request.md) — yes or no.
- [Doc 15's Tier 3](briefs/doc-15-tier-3.md) — one sentence each.
- [Is the `Dense` display-option mark legible enough?](briefs/dense-mark-legibility.md) — his eye on the frame.
- [Doc 14's Tier 3](briefs/doc-14-tier-3.md) — three questions.
- [Resizing is still slow](briefs/resize-slowness.md) — one run of three commands on the owner's machine.

## Done

Shipped and on `main`, or closed. What shipped is in `CHANGELOG.md`.

- **1.** [Unify selection and activation](briefs/001-unify-selection-activation.md) — Done 2026-08-12
- **2.** [Build the app-bar search dropover](briefs/002-build-app-bar-search-dropover.md) — Done 2026-08-12
- **3.** [Make deliberate playback land correctly](briefs/003-make-deliberate-playback-land-correctly.md) — Done 2026-08-12
- **4.** [Add wheel-over-volume control](briefs/004-add-wheel-over-volume-control.md) — Done 2026-08-12
- **5.** [Keep visible artwork visible](briefs/005-keep-visible-artwork-visible.md) — Done 2026-08-12
- **6.** [Finish the Now Playing visual states](briefs/006-finish-now-playing-visual-states.md) — Done 2026-08-12
- **7.** [Stop the Recent-row sounding pip from reflowing text](briefs/007-stop-recent-row-sounding-pip-from-reflowing.md) — Done 2026-08-12
- **8.** [Converge saved and unsaved playlist detail](briefs/008-converge-saved-unsaved-playlist-detail.md) — Done 2026-08-12
- **9.** [Converge the Playlists root with Library](briefs/009-converge-playlists-root-with-library.md) — Done 2026-08-13
- **10.** [Add browser-style place history](briefs/010-add-browser-style-place-history.md) — Done 2026-08-13
- **11.** [Move operational health behind the app-bar bell](briefs/011-move-operational-health-behind-app-bar-bell.md) — Done 2026-08-13
- **12.** [Fix Windows GUI launch packaging](briefs/012-fix-windows-gui-launch-packaging.md) — Done 2026-08-13
- **13.** [Finish local-first sonic vibe playlists on Home](briefs/013-finish-local-first-sonic-vibe-playlists-home.md) — Done 2026-08-14
- **14.** [Choose the beta distribution/update policy](briefs/014-choose-beta-distribution-update-policy.md) — Done 2026-08-13
- **15.** [Ship the public beta through GitHub Releases](briefs/015-ship-public-beta-through-github-releases.md) — Done 2026-08-14
- **16.** [Upgrade to iced 0.14 and make baz's app bar the default window chrome](briefs/016-iced-0-14-and-app-bar-chrome.md) — Done 2026-08-14
- **17.** [Ship built-in and JSON custom themes](briefs/017-ship-built-json-custom-themes.md) — Done 2026-08-14
- **18.** [Continue the remaining briefs below and `BACKLOG.md` functional-first](briefs/018-remaining-briefs-functional-first.md) — Done 2026-08-14
- **19.** [Tighten the app and bottom-bar edge composition](briefs/019-tighten-app-bottom-bar-edge-composition.md) — Done 2026-08-14
- **20.** [Make all visible artwork resident](briefs/020-make-all-visible-artwork-resident.md) — Done 2026-08-14
- **21.** [Contain scrolling artwork beneath the resident chrome](briefs/021-contain-scrolling-artwork-beneath-resident-chrome.md) — Done 2026-08-14
- **22.** [Align sticky section headers with their grouped content](briefs/022-align-sticky-section-headers-with-their-grouped.md) — Done 2026-08-14
- **23.** [Put the diagnostic session log in Settings](briefs/023-put-diagnostic-session-log-settings.md) — Done 2026-08-14
- **24.** [Split live-run insertion into Next and End](briefs/024-split-live-run-insertion-into-next-end.md) — Done 2026-08-14
- **25.** [Finish the optional local facts layer on Now Playing](briefs/025-finish-optional-local-facts-layer-now-playing.md) — Done 2026-08-14
- **26.** [Finish the designed single-window kiosk mode](briefs/026-finish-designed-single-window-kiosk-mode.md) — Done 2026-08-14
- **27.** [Give rootless legacy index rows an explicit way out](briefs/027-give-rootless-legacy-index-rows-explicit-way.md) — Done 2026-08-14
- **28.** [Show the owned playlists folder in Settings](briefs/028-show-owned-playlists-folder-settings.md) — Done 2026-08-14
- **29.** [Reorder held music folders in Settings](briefs/029-reorder-held-music-folders-settings.md) — Done 2026-08-14
- **30.** [Keep decoded thumbnails present across scrolling](briefs/030-keep-decoded-thumbnails-present-across-scrolling.md) — Done 2026-08-14
- **31.** [Make New playlist the home of Manual and Vibe creation](briefs/031-make-new-playlist-home-manual-vibe-creation.md) — Done 2026-08-14
- **32.** [Add the built-in Favourites playlist and track hearts](briefs/032-add-built-favourites-playlist-track-hearts.md) — Done 2026-08-14
- **33.** [Add Repeat current track as a player property](briefs/033-add-repeat-current-track-as-player-property.md) — Done 2026-08-14
- **34.** [Make playlist/search/cover interactions state their scope](briefs/034-make-playlist-search-cover-interactions-state-their.md) — Done 2026-08-14
- **35.** [Recompose the bottom bar and resident left axes](briefs/035-recompose-bottom-bar-resident-left-axes.md) — Done 2026-08-14
- **36.** [Expand optional Now Playing visualizers](briefs/036-expand-optional-now-playing-visualizers.md) — Done 2026-08-14
- **37.** [a stated memory budget for artwork, and the scheduler repair beside it](briefs/037-artwork-memory-budget.md) — Done 2026-08-14
- **38.** [Make controls chunkier and restyle the returns lane](briefs/038-make-controls-chunkier-restyle-returns-lane.md) — Done 2026-08-14
- **39.** [the day's twelve asks, eleven shipped](briefs/039-the-days-twelve-asks.md) — Done 2026-08-14
- **40.** [the notification bell, and the two things hiding it](briefs/040-notification-bell-two-things-hiding.md) — Done 2026-08-14
- **41.** [the index rail's lens drew once and then froze](briefs/041-index-rails-lens-drew-once-then-froze.md) — Done 2026-08-14
- **42.** [a little air between the lane's rows](briefs/042-little-air-between-lanes-rows.md) — Done 2026-08-14
- **43.** [the Playlists strip says what the Library's says](briefs/043-playlists-strip-says-what-librarys-says.md) — Done 2026-08-15
- **44.** [the playlist wall groups, with the Library's own machinery](briefs/044-playlist-wall-groups-with-librarys-own-machinery.md) — Done 2026-08-15
- **45.** [New playlist is a ghost tile](briefs/045-new-playlist-ghost-tile.md) — Done 2026-08-15
- **46.** [the album page's aside scrolls](briefs/046-album-pages-aside-scrolls.md) — Done 2026-08-15
- **47.** [the reserved slot leads the cluster, and both bars keep two seams](briefs/047-reserved-slot-leads-cluster.md) — Done 2026-08-15
- **48.** [the bell is its cluster's width](briefs/048-bell-clusters-width.md) — Done 2026-08-15
- **49.** [the artist line, which was the half that was a defect. The album itself is still not on the bar, and that is a decision](briefs/049-bottom-bar-artist-line.md) — Done 2026-08-15
- **50.** [the Vibe flow, rebuilt](briefs/050-vibe-flow-rebuilt.md) — Done 2026-08-15
- **51.** [the consistency pass, as doc 06 §11](briefs/051-consistency-pass-as-doc-06-11.md) — Done 2026-08-15
- **52.** [set and remove a playlist's image](briefs/052-set-remove-playlists-image.md) — Done 2026-08-15
- **53.** [the row's controls stand inside the row's own card](briefs/053-rows-controls-stand-inside-rows-own-card.md) — Done 2026-08-15
- **54.** [more rooms, and apply them on selection](briefs/054-more-rooms-apply-them-selection.md) — Done 2026-08-15
- **55.** [the contour](briefs/055-contour.md) — Done 2026-08-15
- **56.** [six recipes, asked before anything is typed](briefs/056-six-recipes-asked-before-anything-typed.md) — Done 2026-08-15
- **58.** [an equaliser, and saved presets over it](briefs/058-equaliser-saved-presets-over.md) — Done 2026-08-18
- **61.** [a README for listeners](briefs/061-readme-for-listeners.md) — Done 2026-08-15
- **62.** [multi-select and bulk actions](briefs/062-multi-select-bulk-actions.md) — Done 2026-08-22
- **63.** [a sleep timer](briefs/063-sleep-timer.md) — Done 2026-08-15
- **69.** [crossfade](briefs/069-crossfade.md) — Shipped 2026-08-22 (the brief's own heading, *Designed, not built*, is stale: see `CHANGELOG.md` and item 114)
- **70.** [drag and drop lands where you are standing](briefs/070-drag-drop-lands-where-you-are-standing.md) — Done 2026-08-22
- **72.** [composing a playlist, rebuilt](briefs/072-composing-a-playlist-rebuilt.md) — Built 2026-08-15
- **73.** [one section-header treatment](briefs/073-one-section-header-treatment.md) — Done 2026-08-15
- **74.** [the bell, again](briefs/074-bell-again.md) — Done 2026-08-15
- **75.** [the composing route's first run](briefs/075-composing-routes-first-run.md) — Done 2026-08-15 with item 72
- **76.** [lean towards what you haven't played](briefs/076-lean-towards-what-you-havent-played.md) — Closed 2026-08-16 without shipping
- **80.** [search folds case and nothing else, so `and` never finds `&`](briefs/080-search-folds-case-nothing-else-so-never.md) — Done 2026-08-17
- **81.** [right-clicking in a playlist resets the scroll position](briefs/081-right-clicking-playlist-resets-scroll-position.md) — Done 2026-08-17
- **82.** [Now Playing should fit its content, and the heart should belong to it](briefs/082-now-playing-should-fit-content-heart-should.md) — Done 2026-08-17
- **83.** [a second executable does the asking, before baz starts](briefs/083-second-executable-does-asking-before-baz-starts.md) — Done 2026-08-22
- **84.** [the background visualiser away from Now playing, heavily veiled](briefs/084-background-visualiser-away-from-now-playing.md) — Done 2026-08-22
- **85.** [two more background visualisations, and they ask about the record rather than about the music](briefs/085-two-more-background-visualisations.md) — Done 2026-08-22
- **86.** [every fitted line in the product was measured 23 % narrow](briefs/086-every-fitted-line-product-was-measured-23.md) — Done 2026-09-02
- **87.** [the equaliser draws the ten band frequencies it has always promised](briefs/087-equaliser-draws-ten-band-frequencies-has-always.md) — Done 2026-09-02
- **88.** [the wall stops moving sideways when the collection outgrows the window](briefs/088-wall-stops-moving-sideways-when-collection-outgrows.md) — Done 2026-09-02
- **89.** [the room picker shows you the rooms](briefs/089-room-picker-shows-you-rooms.md) — Done 2026-09-02
- **90.** [a run with no name gets the heading's height and not its rule](briefs/090-run-with-no-name-gets-headings-height.md) — Done 2026-09-02
- **91.** [Now playing with nothing in it says how to put something in it](briefs/091-now-playing-with-nothing-says-how-put.md) — Done 2026-09-02
- **92.** [a quiet act hangs from the aside's lane](briefs/092-quiet-act-hangs-from-asides-lane.md) — Done 2026-09-02
- **93.** [forty source scans stop reading their own prose as code](briefs/093-forty-source-scans-stop-reading-their-own.md) — Done 2026-09-02
- **94.** [the launcher's two tests stop racing for the file they exec](briefs/094-launchers-two-tests-stop-racing-for-file.md) — Done 2026-09-02
- **95.** [the collection leaves `app.rs`, and the ambiguity leaves with it](briefs/095-collection-leaves-app-rs-ambiguity-leaves-with.md) — Done 2026-09-02
- **96.** [the playlists list view stands in the Library's own columns](briefs/096-playlists-list-view-stands-librarys-own-columns.md) — Done 2026-09-02
- **97.** [the pinned heading stops showing the cover through itself](briefs/097-pinned-heading-stops-showing-cover-through-itself.md) — Done 2026-09-02
- **98.** [`pipewire-alsa` joins the toolbox package list](briefs/098-pipewire-alsa-joins-toolbox-package-list.md) — Done 2026-09-02
- **99.** [the changelog catches up with the 33 commits since v0.5.0](briefs/099-changelog-catches-up.md) — Done 2026-09-03
- **100.** [five faults on the audio path](briefs/100-five-faults-audio-path.md) — Done 2026-09-03
- **101.** [the standard the charter states is the standard clippy enforces](briefs/101-charter-standard-is-clippy-standard.md) — Done 2026-09-03
- **102.** [the queue and Home stop walking the whole library for every row, every frame](briefs/102-queue-and-home-stop-walking-library.md) — Done 2026-09-03
- **103.** [the reference-encoder tests run somewhere](briefs/103-reference-encoder-tests-run-somewhere.md) — Done 2026-09-03
- **104.** [every claim in the charter re-derived from the files it points at](briefs/104-charter-claims-re-derived.md) — Done 2026-09-03
- **105.** [the store's pictures show the library the owner has, mounted](briefs/105-store-pictures-show-mounted-library.md) — Done 2026-09-03
- **106.** [`app.rs` step 2, first slice: the transport family is `app/transport.rs`](briefs/106-app-rs-step-2-transport.md) — Done 2026-09-03
- **107.** [the pinned heading is the same colour as the ground, with a record sounding](briefs/107-pinned-heading-same-colour-as-ground-with.md) — Done 2026-09-03
- **108.** [Home takes the wall's grid whatever shape the collection is hung in](briefs/108-home-takes-walls-grid-whatever-shape-collection.md) — Done 2026-09-03
- **109.** [the list rows rank what they say](briefs/109-list-rows-rank-what-they-say.md) — Done 2026-09-03
- **110.** [one mark size across the product](briefs/110-one-mark-size-across-product.md) — Done 2026-09-03
- **111.** [the art nominations stop scanning the library by title](briefs/111-art-nominations-stop-scanning-library-by-title.md) — Done 2026-09-03
- **112.** [the list shape is the whole product's](briefs/112-list-shape-whole-products.md) — Done 2026-09-03
- **113.** [the lane keeps what it heard live across a regroup](briefs/113-lane-keeps-what-heard-live-across-regroup.md) — Done 2026-09-03
- **114.** [a crossfade crosses every seam](briefs/114-crossfade-crosses-every-seam.md) — Done 2026-09-03
- **115.** [size and shape are two controls](briefs/115-size-shape-are-two-controls.md) — Done 2026-09-03
- **116.** [CI is green again, and AAC plays by its edit list](briefs/116-ci-green-and-aac-gapless.md) — Done 2026-12-14
- [Should baz play Opus?](briefs/opus.md) — Closed 2026-08-10 on evidence (the public-beta scope in [`briefs/phases.md`](briefs/phases.md)); reopens if a beta tester asks
