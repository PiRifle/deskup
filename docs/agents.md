# Agentic Helpers for ergomate-cli

This document describes where AI coding agents can add the most value in this
project and how to prompt them effectively.

---

## 1. Protocol reverse-engineering

**When to use an agent:**  
After you have exported a Wireshark CSV from an HCI capture, ask an agent to:

- Parse the `Info` / payload columns and cluster repeated byte sequences.
- Suggest candidate frame boundaries given the `[START: 0xF1]` framing byte.
- Map payload bytes to known heights (cm) by correlating with the
  height-over-time plot produced by `notebooks/01_capture_analysis.ipynb`.
- Fill in the `TODO` fields in `docs/protocol.md` (handle numbers, UUID
  values, per-command byte maps).

**Suggested prompt template:**

```
I've attached a Wireshark CSV (`captures/<session>.csv`).
The BLE frame format is documented in docs/protocol.md (placeholder values).
Please:
1. Identify unique command types by clustering payload patterns.
2. Propose concrete values for CMD, PAYLOAD, and CHECKSUM fields for each
   command.
3. Output the result as an updated `docs/protocol.md` table.
```

---

## 2. Rust protocol implementation

**When to use an agent:**  
Once `docs/protocol.md` has real values, ask an agent to:

- Replace placeholder UUID constants in `src/bluetooth/mod.rs`.
- Complete `encode()` / `decode()` in `src/protocol/frames.rs` for any new
  command types discovered during RE.
- Implement notification parsing in `src/command/status.rs` and
  `src/command/height.rs` (the `// TODO` stubs).
- Add unit tests for new command constructors and decode paths.

**Suggested prompt template:**

```
The AOKE desk BLE protocol is documented in docs/protocol.md.
Please update src/protocol/frames.rs to:
1. Add a `<CommandName>` variant to `CommandId`.
2. Add a `Frame::new_<command_name>(...)` constructor.
3. Add a matching unit test.
Keep the XOR checksum logic and the existing test structure intact.
```

---

## 3. Jupyter notebook analysis

**When to use an agent:**  
Ask an agent to extend `notebooks/01_capture_analysis.ipynb` to:

- Add a new cell that groups packets by `CMD` byte and prints a summary table.
- Plot payload byte[N] vs. height for each command to identify encoding.
- Export a `captures/<session>_decoded.json` with human-readable frame fields.

---

## 4. Documentation updates

**When to use an agent:**  
After implementing a new command, ask an agent to:

- Update `docs/protocol.md` with the confirmed byte map.
- Update `docs/reverse_engineering.md` with any new workflow steps.
- Regenerate the CLI usage section in `README.md` from `clap` help output.

---

## 5. BLE interactive testing (Python)

**When to use an agent:**  
Using `bleak` (see `notebooks/requirements.txt`), ask an agent to write a
short Python script that:

- Scans for the desk by service UUID.
- Sends raw frame bytes and prints notifications received in response.
- Useful for validating protocol hypotheses before wiring them into the Rust
  CLI.

**Suggested prompt template:**

```
Using the `bleak` library and the frame format in docs/protocol.md, write a
Python script that connects to the desk (MAC: <MAC>) and sends a height
command for 72.0 cm, then prints any BLE notifications received.
```

---

## Tips for effective agent prompting in this project

| Do | Avoid |
|----|-------|
| Provide the relevant section of `docs/protocol.md` | Asking agents to guess frame formats |
| Share the actual hex bytes from Wireshark | Pasting hundreds of lines of CSV |
| Ask for one command type at a time | Asking for the entire CLI in one go |
| Request unit tests alongside new code | Skipping tests for protocol logic |
