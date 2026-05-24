# AOKE capture sessions

Chronological record of the BLE captures that produced the AOKE protocol
spec. Each entry is the immutable analysis of one snoop log — do not rewrite
past entries; record corrections by adding a new session and updating
[`../README.md`](../README.md).

| Date | File | Summary |
| --- | --- | --- |
| 2026-04-06 | [`2026-04-06-session-2-findings.md`](./2026-04-06-session-2-findings.md) | Decoded byte[7] checksum, validated height-range clamping, confirmed 10 unique command frames across 8 905 packets. |
| _open_ | [`next-session-plan.md`](./next-session-plan.md) | Outstanding questions and the capture procedure designed to answer them. |

## Adding a new session

1. Capture an HCI snoop log following [`../../methodology.md`](../../methodology.md).
2. Annotate findings into a new `YYYY-MM-DD-<label>.md` file in this folder.
3. Promote confirmed facts into [`../README.md`](../README.md).
4. Append a row to the table above.
5. Update [`next-session-plan.md`](./next-session-plan.md) — strike resolved
   items, add any new open questions.
