# Item 60 — 1.8 GB, and where it goes

> Moved verbatim from `docs/WORK.md` (*Next*, Phase H — the 2026-08-15 asks, recorded while Phase G was being built) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

60. **Measured 2026-08-15, and half fixed — 1.8 GB, and where it goes.** *"figure out why we are using
    so much memory… I see 1.8GB."*

    **First diagnosis, from the source and one measurement.**
    `baz-vibe`'s `semantic::Model::load` opens *both* ONNX towers — the text
    tower is 126 MB on disk and the audio tower 34 MB — and the model is a
    `thread_local!` created lazily per analysis worker and never released.
    `DEFAULT_VIBE_WORKERS` is **8**, so a scan can materialise `8 × 160 MB` =
    **1.28 GB of weights** before ONNX Runtime's own arenas, and **every
    worker loads the text tower it never uses**: a worker only calls
    `audio()`, and the prompt is embedded once on the request's own thread.

    Measured beside that: three idle baz processes over a 206-track fixture,
    no analysis, at **~260 MB** RSS each — the ordinary baseline (the stated
    170 MiB artwork budget, the index, wgpu's mappings). 260 MB + 1.28 GB
    lands on his 1.8 GB.

    **Confirm before building.** Settings → Debug reports this process's RSS
    (item 39): if it reads ~250–300 MB before a Vibe scan and over a gigabyte
    after, this entry is right; if it is already high before any scan, the
    suspect is artwork or the renderer and this diagnosis is wrong.

    Then, cheapest first: load each tower where it is used; release sessions
    when a scan ends; cap workers against memory rather than cores; and price
    ORT's arena and memory-pattern options with a measurement.

    **Confirmed, and the diagnosis above is wrong in its arithmetic.**
    `docs/design/impl/vibe-memory/measure.sh` drives the real binary headlessly
    through a compose and samples its own `/proc` RSS. On **24 tracks**:

    | workers | idle | peak composing | two minutes later |
    |---|---|---|---|
    | 2 | 251 MiB | 863 MiB | 733 MiB |
    | 4 | 252 MiB | 1 129 MiB | 670 MiB |
    | 8 | 252 MiB | **1 762 MiB** | 747 MiB |

    So the owner's 1.8 GB is **reproducible on two dozen tracks** — it is the
    width of the scan, not the size of the library — and a worker costs about
    **145 MiB**, not the 34 MB its weights file holds: what dominates is ONNX
    Runtime's per-session arena, which lazy loading does not touch. About
    420–500 MiB never returns, nearly independently of the worker count, which
    points at the text tower's session and retained arena rather than the
    workers'.

    **Shipped from that**: `DEFAULT_VIBE_WORKERS` 8 → 4, which halves the peak
    and keeps real concurrency; `vibe_workers` and `BAZ_VIBE_WORKERS` still buy
    speed with memory.

    **Left, with the numbers to judge them by**: one shared session behind a
    mutex (≈400 MiB peak, but `Session::run` takes `&mut self`, so it trades
    wall-clock and needs a *time* measurement first — the current design chose
    the other way deliberately); releasing sessions when a scan ends, which the
    500 MiB floor says does not happen today; and pricing ORT's arena and
    memory-pattern options. None of those is a guess-and-ship, which is exactly
    what the first repair was.
