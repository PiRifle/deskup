# Agentic Helpers for deskup

This document describes where AI coding agents can add the most value in this
project and how to prompt them effectively.

---

## 1. Protocol reverse-engineering

**When to use an agent:**  
After you have exported a Wireshark CSV from an HCI capture, ask an agent to:

- Parse the `Info` / payload columns and cluster repeated byte sequences.
- Suggest candidate frame boundaries given the `[START: 0xF1]` framing byte.
- Map payload bytes to known heights (cm) by correlating with your recorded
  test actions.
- Update `docs/protocol/aoke/README.md` with confirmed handle observations, UUID values,
  and per-command byte maps.

**Suggested prompt template:**

```
I've attached a Wireshark CSV (`captures/<session>.csv`).
The BLE frame format is documented in docs/protocol/aoke/README.md (placeholder values).
Please:
1. Identify unique command types by clustering payload patterns.
2. Propose concrete values for CMD, PAYLOAD, and CHECKSUM fields for each
   command.
3. Output the result as an updated `docs/protocol/aoke/README.md` table.
```

---

## 2. Rust protocol implementation

**When to use an agent:**  
Once `docs/protocol/aoke/README.md` has real values, ask an agent to:

- Replace protocol/scanner UUID constants in the owning plugin modules
  (`src/plugins/aoke/protocol.rs`, `src/plugins/aoke/scanner.rs`).
- Complete frame encode/decode logic in `src/plugins/aoke/frames.rs` for any
  new command types discovered during RE.
- Implement notification parsing in the plugin protocol/handler path
  (`src/plugins/aoke/protocol.rs`, `src/plugins/aoke/handler.rs`).
- Add unit tests for new command constructors and decode paths.

**Suggested prompt template:**

```
The AOKE desk BLE protocol is documented in docs/protocol/aoke/README.md.
Please update src/plugins/aoke/frames.rs to:
1. Add a `<CommandName>` variant to `CommandId`.
2. Add a `Frame::new_<command_name>(...)` constructor.
3. Add a matching unit test.
Keep the XOR checksum logic and the existing test structure intact.
```

---

## 3. Documentation updates

**When to use an agent:**  
After implementing a new command, ask an agent to:

- Update `docs/protocol/aoke/README.md` with the confirmed byte map.
- Update `docs/protocol/methodology.md` with any new workflow steps.
- Regenerate the CLI usage section in `README.md` from `clap` help output.

---

## 4. BLE interactive testing (CLI)

**When to use an agent:**  
Ask an agent to generate reproducible CLI command sequences (scan, status,
height, presets) that validate protocol hypotheses and expected notifications.

---

## Tips for effective agent prompting in this project

| Do | Avoid |
|----|-------|
| Provide the relevant section of `docs/protocol/aoke/README.md` | Asking agents to guess frame formats |
| Share the actual hex bytes from Wireshark | Pasting hundreds of lines of CSV |
| Ask for one command type at a time | Asking for the entire CLI in one go |
| Request unit tests alongside new code | Skipping tests for protocol logic |
