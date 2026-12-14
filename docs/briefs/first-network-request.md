# May baz make its first network request?

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices* on 2026-12-14.

- **May baz make its first network request?** Doc 15 tier 4 / ADR-0037 §6,
  priced rather than argued. `ureq` 3.4.0 costs **14 net-new crates**, one
  new `deny.toml` licence (`CDLA-Permissive-2.0`), and no new build tool —
  but its TLS core, `ring`, is C and per-architecture assembly with a
  `links` key, and it would be the first C in baz parsing hostile input off
  the wire. `reqwest` is **57** net-new crates and `aws-lc-sys` with `cmake`
  + `bindgen`, which is `BACKLOG.md`'s Opus refusal word for word; it is
  recorded as a finding, not offered as a choice. **The most expensive line
  is not technical**: `packaging/flatpak/…yml` has no `--share=network`
  today, so this puts *"Network access"* on baz's Flathub page permanently,
  for an offline-first player. *Needs: yes or no.* **If no, that is a
  complete outcome** — doc 15 tier 1's `Look up` already puts the
  encyclopaedia one press away in his own browser for nothing.
