# Item 47 — the reserved slot leads the cluster, and both bars keep two seams

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

47. **Done 2026-08-15 — the reserved slot leads the cluster, and both bars
    keep two seams.** *"can you make sure the player controls
    on the bottom are right justified. there seems to be a gap between controls
    and the mute button. the top bar has weird spacing as well for
    icons/controls."*

    **The justification is already right** and saying so is part of the answer:
    `container(controls).align_x(Right)` against a `Fill` identity block,
    hanging on `BAR_EDGE_PAD` 14. The gap before the speaker is `signal_path`
    returning `Space::new().width(SIGNAL_W)` — **96 px of nothing** — whenever
    the chain is direct, which is every ordinary run, plus its `GAP_LG` 16 and
    the status row's `GAP_SM` 8.

    **The top bar has the same fault, larger.** `app_bar::marks` reserves
    `APP_BAR_MARKS_W` **160 px** and is empty wherever no works hang — a record
    page, a playlist page, Settings — so 160 px of nothing stands between the
    search well and the bell in those places. Its pitches also disagree: the
    Back/Forward pair at `GAP_XS` 4, the three window buttons at `GAP_XS` 4, but
    marks/bell/gear at `GAP_LG` 16 — identical 32 px boxes at two rhythms in one
    bar.

    **Do not simply delete the reservations.** The rule they serve is real and
    load-bearing: a note appearing may move nothing on a resident bar. What has
    never been decided is whether the *empty* case must hold its width, and the
    decision belongs to both bars at once. Whatever it yields, `BAR_TRAILING_W`,
    `APP_BAR_LINE` and `WINDOW_FLOOR_W` are sums over exactly these tenants and
    must be re-derived, not renumbered — item 39 is the precedent for what goes
    wrong when a bar's declared line and its drawn row disagree.

    **What shipped.** The signal slot leads the cluster instead of standing
    inside it, `Repeat` and `Shuffle` are one cluster, and `BAR_TRAILING_W` is
    unchanged at 636 — the seam the signal path gave back is exactly what
    pairing the toggles saves, so `bar_title_lane_w` and every figure derived
    from it stand. `theme::CONTROL_CLUSTER_GAP` is the app bar's rule too:
    `APP_BAR_LINE` 850 → **854**, `WINDOW_FLOOR_W` 860 → **864** by its own
    derivation, slack unchanged at 10. **The app bar's own 160 px reservation
    was left alone**, with the reason now written down: it abuts the drag gap's
    fill, so an empty slot there is invisible, and collapsing it would slide
    the right cluster 160 px as you walk between places. Frames 09 and 10.
