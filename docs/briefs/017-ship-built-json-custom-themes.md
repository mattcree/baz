# Item 17 — Ship built-in and JSON custom themes

> Moved verbatim from `docs/WORK.md` (*Next*, Phase D — accepted follow-on work) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

17. **Done 2026-08-14 — Ship built-in and JSON custom themes.** Closing Time,
    Stone, Plaster and Reading Room are selectable and persisted. Local v1 JSON
    supports paste/file import, immediate Settings preview and export, with a
    bundled schema/examples/prompt, strict contrast/elevation validation and
    safe Closing Time fallback. Whole-app changes applied after restart because
    the glyph atlas was process-cached — **item 54 closed that on 2026-08-15**,
    and added Blue Hour and Sea Glass beside the four. Themes contain no
    executable content.

## Detailed brief

> Moved verbatim from `docs/WORK.md`'s *Detailed briefs, later work, and genuine unresolved choices*.

- **Ship four polarity themes and a safe, AI-friendly custom-theme JSON
  format.** Recorded from the owner's live review on 2026-08-12. The rendering
  system already routes styles through one semantic `Palette`; Closing Time is
  the dark endpoint, Reading Room is the defined-but-unselectable light
  endpoint, and Stone/Plaster were deferred candidates for intermediate rooms.
  Turn that foundation into four selectable/persisted built-ins—Light,
  light-biased middle, dark-biased middle, Dark—and a versioned custom-theme
  document. JSON is data only: semantic palette colors and tightly bounded
  visual values, never code, URLs, paths, downloaded fonts, layout or behavior.
  Ship a JSON Schema, built-in examples, exportable template and concise prompt
  so a listener can ask an external AI for a theme, then import/paste and
  preview it locally without baz gaining an AI/network dependency. Runtime
  validation must enforce the same contrast/elevation/accent laws as built-ins,
  diagnose exact fields, and always retain/fall back to a valid room. *Needs
  later: priority; final names and middle palettes; live switching versus
  restart (today `ACTIVE` and themed glyphs are startup caches); picker/import/
  export UI; theme directory and stable IDs; schema migration and OS-following;
  derived-token policy; and malformed, unreadable, missing-selected-theme and
  round-trip tests.*
