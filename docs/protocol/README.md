# Protocol research

This folder collects reverse-engineering work for the desk protocols supported
by deskup. It is organised as a research record — each vendor gets its own
sub-folder containing the canonical specification, a quick-reference cheat
sheet, and the raw capture-session notes that produced it.

## Layout

```
docs/protocol/
├── README.md                       # this file — index + conventions
├── methodology.md                  # vendor-agnostic RE workflow (HCI snoop → spec)
└── <vendor>/
    ├── README.md                   # canonical protocol spec
    ├── quickref.md                 # one-page cheat sheet
    └── captures/
        ├── README.md               # index of capture sessions
        ├── YYYY-MM-DD-<label>.md   # findings from a single capture session
        └── next-session-plan.md    # open questions / next capture goals
```

## Vendors

| Vendor | Status | Entry point |
| --- | --- | --- |
| AOKE  (`BLT_*`) | Fully reverse-engineered (2026-04-06) | [`aoke/README.md`](./aoke/README.md) |

## Conventions

- **Spec vs. findings.** The vendor `README.md` is the *authoritative* spec —
  once a fact is validated it lives here. The files under `captures/` are
  the *evidence* that led to that fact, dated and immutable.
- **Naming captures.** `YYYY-MM-DD-<short-label>.md`. Don't rename or rewrite
  past capture findings; correct them in the spec instead.
- **Adding a vendor.** Copy the AOKE folder layout. Start with `quickref.md`
  as soon as you have something runnable; promote into the full `README.md`
  once notifications + writes are validated end-to-end.
- **Linking from code.** Plugin source comments link back here via relative
  paths (e.g. `docs/protocol/aoke/README.md`).
- **Workflow.** See [`methodology.md`](./methodology.md) for the
  capture → annotate → spec loop that produced these documents.
