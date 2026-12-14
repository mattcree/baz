# Item 98 — `pipewire-alsa` joins the toolbox package list

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

98. **Done 2026-09-02 — `pipewire-alsa` joins the toolbox package list.** The
    container had no ALSA→PipeWire bridge, so baz launched with *"audio device
    unavailable"* and no sound was possible in the environment `AGENTS.md`
    calls *"suitable for both CI-equivalent commands and interactive GUI/audio
    testing"*. It is the **fourth** package this script's own running list has
    caught living in the maintainer's container by hand — after `xdotool`, the
    X client libraries and `openssl-devel` — and it was found the same way the
    others were: by rebuilding the container from the script and finding the
    result could not do something.
