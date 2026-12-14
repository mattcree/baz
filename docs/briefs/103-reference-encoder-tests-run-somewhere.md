# Item 103 — the reference-encoder tests run somewhere

> Moved verbatim from `docs/WORK.md` (*Next*, Phase K — the 2026-09-03 quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

103. **Done 2026-09-03 — the reference-encoder tests run somewhere.** No CI
    runner and not the `baz-dev` container had ffmpeg, so fifty-five
    reference tests printed `SKIP` and passed everywhere. `ffmpeg-free` joins
    the setup script and the devcontainer (which also regains the six
    packages it had drifted from); CI installs ffmpeg and flac on all three
    runners and proves they answer. Running them found `.oga`, `.aiff` and
    `.aif` advertised with no fixture in the breadth test that exists to
    catch exactly that; one optional HE-AAC encode that took every
    fixture-based test down when Fedora's `fdk-aac-free` refused it; and
    seven fixture families still written to their final names, which the
    2026-08-17 race fix had stopped short of. Four flakes-in-waiting from the
    audit are closed — the exclusive reopen's way back down skips with the
    card's name instead of failing on a busy card, two 10 ms wall-clock bounds
    are relative to the reopen they distinguish from, a `first_seen` test
    waits for the clock instead of 5 ms — and `OutputMode::from_env` is a
    pure `from_values` with its refusal branch tested. `fuzz/seeds/` commits
    one input per shape per target, the weekly job reads them, and
    `playback_decode` — whose findings are Symphonia's by decision — is
    annotated rather than gating so the five targets baz owns keep a red that
    means something.
