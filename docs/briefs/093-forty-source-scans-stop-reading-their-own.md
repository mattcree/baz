# Item 93 — forty source scans stop reading their own prose as code

> Moved verbatim from `docs/WORK.md` (*Next*, Phase J — the 2026-09-02 interface and quality pass) on 2026-12-14.
> The one-line entry in [`WORK.md`](../WORK.md) is the item's place in the queue; this is its brief.

93. **Done 2026-09-02 — forty source scans stop reading their own prose as
    code.** `shipped::code` was built by the audit's finding 12 and shipped with
    two callers against `head`'s forty-two. Forty converted; the two that read
    comments on purpose keep `head` and say so at the call.
