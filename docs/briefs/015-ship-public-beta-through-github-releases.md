# Item 15 — Ship the public beta through GitHub Releases

> Moved verbatim from `docs/WORK.md` (*Next*, Phase C — make releases sustainable, then ship) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

15. **Done 2026-08-14 — Ship the public beta through GitHub Releases.** Tag
    `v0.1.0` resolves to release commit `5f12daa`; the tagged workflow passed
    the complete gate and built Linux x86-64, Windows x86-64 and universal
    Intel/Apple Silicon macOS archives with Vibe included. All three downloaded
    archives verify against the published `SHA256SUMS`, their roots and payloads
    were inspected, and the prerelease is public. No Flathub submission was
    made or implied.
