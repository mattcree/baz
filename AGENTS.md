# Repository instructions

## Development environment

- Run repository build, test, lint, coverage, and application commands inside
  the existing rootless `baz-dev` Toolbox container:

  ```sh
  toolbox run -c baz-dev <command>
  ```

- In particular, launch the application with:

  ```sh
  toolbox run -c baz-dev cargo run --release -p baz [-- MUSIC_DIR]
  ```

- Do not use a failed host-side all-features build as evidence of a code
  failure. The host may intentionally lack ALSA development files, while the
  container provides `alsa-lib-devel` plus the other native test and GUI
  dependencies.
- If `baz-dev` does not exist or its dependencies are stale, run
  `./scripts/toolbox-setup.sh`. Do not install development packages on the host.
- The Toolbox shares the workspace, home directory, graphical session, and
  audio session, so it is suitable for both CI-equivalent commands and
  interactive GUI/audio testing.
- `.devcontainer/` is the editor/dev-container alternative. Keep it aligned
  with `scripts/toolbox-setup.sh`, which is the source of truth for native
  packages.

See `docs/DEVELOPMENT.md` for device tests, headless rendering, diagnostics,
and exclusive-output commands. UI work is verified by launching the app, and
by the headless render harness in its *Headless UI verification* section,
which redirects the XDG directories so a run never touches the real library.

## Working on an item

- Read the rules at the top of `docs/WORK.md` and your item's brief in
  `docs/briefs/`, then the owner's ask in `docs/BACKLOG.md` and every ADR or
  design the brief names. These carry the product decisions that conversation
  context does not.
- The quality bar is `docs/ENGINEERING.md`. Implement the item with its tests
  and documentation.
- Stay in the item's scope. Run `git status --short` and inspect relevant diffs
  before editing: the worktree may hold unfinished work from someone else.
  Preserve it, and never erase or rewrite unrelated changes to obtain a clean
  tree.
- Update `docs/WORK.md` and `docs/BACKLOG.md` for the item in the same commit
  that lands it: move its line to done, record what actually shipped in its
  brief, and leave newly discovered work explicit.
- Architecture-level choices get an ADR in `docs/adr/` before or with the
  change. Take the next free number; no two ADRs share one.
- Never cross an external release boundary. An item does not authorize
  publishing a release, creating a tag, submitting to a store, buying signing
  credentials, or anything like them; prepare and verify those steps, then
  request the specific authority.
- Resolve ordinary implementation details from the recorded constraints and
  evidence. Ask the owner only when a genuinely unrecorded choice would
  materially change product behavior, scope, data safety, or external state.
