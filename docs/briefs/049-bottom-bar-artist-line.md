# Item 49 — the artist line, which was the half that was a defect. The album itself is still not on the bar, and that is a decision

> Moved verbatim from `docs/WORK.md` (*Next*, Phase G — the 2026-08-14 second review pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

49. **Done 2026-08-15 — the artist line, which was the half that was a
    defect. The album itself is still not on the bar, and that is a decision.** *"some albums do not show the album details in the bottom bar now
    playing even though the album page shows it."*

    **Reading one, which is not a bug**: the bar has never drawn an album title.
    `bottom_bar::now_playing_line` is three lanes — title, `track_artist` else
    `artist`, continuation — so the record reaches the bar as the sleeve and as
    *"then 2 albums"* and nowhere else. If he wants the album named there, that
    is a composition change on the one surface whose geometry may not move, and
    the lane is already fitted to `theme::bar_title_lane_w`.

    **Reading two, which has a mechanism**: `player::resolve_now_playing`
    matches the engine's path against every track of every album by exact
    `PathBuf` equality and, failing, returns the file name with
    `album_id: None` — which is at once no artist line, a gradient in place of
    the sleeve, and no lit album on the wall. A symlinked or bind-mounted root,
    a playlist file resolving the same file by a second path, a case or
    normalisation difference all produce exactly *"the album page shows it, the
    bar doesn't"*.

    **The brief said to ask him for one album that does it before building
    anything**, on the grounds that guessing between two readings would spend a
    change on the bar to answer the wrong one. That was answered by *reading*
    rather than by asking: the exact-path fallback is one candidate, but the
    `name()`/`label()` split is a defect that needs no example to confirm — it
    is visible in the source and reproducible in a unit test — and it produces
    precisely the symptom he described. The path-resolution candidate remains
    unreproduced and stays a candidate.

    **What shipped, and what did not.** The defect: `artist_line` on
    `NowPlaying` — the track's own tag, then the album's artist, then who the
    record is filed under — called by both the bar and the Now playing placard,
    which had both stopped at `name()` and drawn an empty lane for a record
    with no *named* album artist. `NowPlaying::artist` is untouched, because
    MPRIS publishes it as `albumArtist` and baz's placeholder words are not an
    artist's name; the test asserts that boundary too. **The album title is
    still not on the bar**, and that is left as his call rather than guessed at:
    three lanes are reserved, the third is the continuation, and a fourth is a
    composition change on the one surface that may not move.
