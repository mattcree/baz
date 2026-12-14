# Should baz play Opus?

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices* on 2026-12-14.

- **Should baz play Opus?** Promoted here rather than into `## Next`, because
  it is the largest *functional* gap in the product and the only one whose fix
  is a decision rather than work. `.opus` is out of `AUDIO_EXTENSIONS`
  entirely, so those files do not reach the shelf — nothing is skipped
  silently, there is simply nothing listed, which is worse in one way (a
  listener cannot tell baz from a missing folder) and better in another.
  **Symphonia has no Opus decoder in any released version** — 0.5's crate is a
  one-byte placeholder never published, 0.6.0 still lists it as `-` — so the
  route is libopus, which is C, and `BACKLOG.md` refused a C dependency in
  those words for `reqwest`'s TLS. *Needs: is Opus in his collection?* If it
  is not, the refusal stands on its own and this line can close; if it is,
  the price is worth paying and the decision reverses cleanly.
