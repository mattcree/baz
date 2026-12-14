# Item 116 — CI is green again, and AAC plays by its edit list

> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the
> queue; this is its brief.

116. **Done 2026-12-14 — CI is green again, and AAC plays by its edit list.**
    *(The ask, through the coordinator: "Get baz CI green on main … without
    weakening what the checks protect." Then, the owner, choosing between
    re-measuring the tests and fixing the player: the real gapless AAC fix,
    in the same pull request.)*

    CI on `main` had been red since 2026-09-14, for two unrelated reasons.

    **cargo-deny.** New RustSEC advisories against crates already in the
    graph — `rustls` (four), `rustls-webpki`, `webpki-roots`,
    `webpki-root-certs`, `tokio` (`AsyncFd` I/O safety), `libsqlite3-sys`
    (bundled SQLite before 3.54) and `serde_json` (three) — plus seven yanked
    releases. Every one had a patched release, so every one was taken and
    none ignored: `cargo update` for the semver-compatible ones, `rusqlite`
    0.39 → 0.41 in `Cargo.toml` for SQLite (rusqlite 0.41 declares Rust 1.89,
    inside the 1.92 MSRV), `ab_glyph` raised to 0.2.33 because the unyanked
    `owned_ttf_parser` no longer compiles with 0.2.32, and `trash` 5.4, which
    drops the unmaintained `chrono`. The Flatpak's vendored crate list and
    the fuzz crate's lockfile follow.

    **Four AAC tests on macOS and Windows.** The fixtures are encoded at
    test time by each runner's ffmpeg; Homebrew and Chocolatey moved to
    ffmpeg 9.1, whose MP4 muxer leaves the padding after the music to the
    edit list instead of cutting it from the last packet. baz played AAC by
    the media header, so it now played the padding as well as the priming it
    had always played — a documented limitation whose documented bound had
    just become false. The cause was the player, not the tests:
    [ADR-0047](../adr/0047-aac-plays-by-its-edit-list.md) has the box-level
    evidence and the decision.

    **Shipped.** `playback::edit_list` reads `mvhd`, `mdhd` and a
    single-entry `elst` per track, bounded and fail-open under ADR-0046, and
    `AudioSource` trims both ends by it when its walk and Symphonia read the
    same media header. Seeks pre-roll by the declared priming and are
    sample-exact. Every runner rewrites its own AAC encode into both ffmpeg
    header shapes, so all three operating systems test both; baz's decode is
    checked against ffmpeg's own decode of the same files (within 1.3e-6).
    A new gating fuzz target, `mp4_edit_list`, ran 58 million inputs clean.
    The "AAC has no gapless trim" limitation is gone from the README,
    `FEATURES.md`, `BACKLOG.md` and the playback docs.

    **After review (two niggles, the smallest sound fix each).** The library
    listed lofty's `mdhd` length for AAC while the seek bar showed the
    trimmed one (3:21 against 3:20). The scanner now asks `AudioSource` for
    an AAC-in-MP4 file's length, so the two agree by construction. Rows
    already in a library correct themselves on their next rescan; there is no
    migration and no forced rescan. Separately, a millisecond segment is now
    taken to the last frame its tick can hold, so a 441,017-frame track
    written as 10000 ms no longer loses 17 frames of music.

    **Left, and recorded in `BACKLOG.md`** (*Known gaps in shipped
    features*): HE-AAC, `iTunSMPB`-only files and fragmented MP4 stay
    untrimmed; the toolbox's hand-installed `cargo-deny` 0.20.2 disagrees
    with CI's 0.22.2 about three transitive unmaintained notices (cured by a
    zbus 6 migration); and the MP3 splice bound fails with one third-party
    ffmpeg build's LAME.
