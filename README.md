# ergomate-cli

Control AOKE Bluetooth desks from the command line.

> **This project is currently in the reverse engineering phase.**  
> See `docs/reverse_engineering.md` to get started.

---

## Project structure

```
ergomate-cli/
├── src/                        # Rust CLI source
│   ├── main.rs                 # Entry point, CLI argument parsing (clap)
│   ├── bluetooth/              # BLE adapter management & device discovery
│   ├── protocol/               # Frame encoding / decoding
│   │   └── frames.rs           # Frame structs, command IDs, checksum
│   └── command/                # High-level desk commands
│       ├── scan.rs             # List nearby BLE devices
│       ├── height.rs           # Set desk height
│       ├── preset.rs           # Recall a saved preset
│       ├── stop.rs             # Stop movement
│       └── status.rs           # Query current height
├── notebooks/                  # Python Jupyter notebooks
│   ├── 01_capture_analysis.ipynb  # Analyse HCI captures
│   └── requirements.txt
├── capture/
│   ├── adb/                    # ADB scripts for Android HCI logging
│   │   ├── start_capture.sh
│   │   └── stop_capture.sh
│   └── wireshark/              # Wireshark notes & filters
│       └── README.md
├── captures/                   # Raw HCI snoop logs (git-ignored)
├── docs/
│   ├── protocol.md             # BLE protocol documentation (fill in)
│   └── reverse_engineering.md  # Step-by-step RE workflow
└── Cargo.toml
```

---

## Reverse engineering workflow

1. Enable Bluetooth HCI Snoop Log on your Android phone.
2. Use the desk's companion app while `adb` captures the traffic.
3. Analyse captures in Wireshark and the Jupyter notebook.
4. Document findings in `docs/protocol.md`.
5. Fill in the constants in `src/protocol/frames.rs` and `src/bluetooth/mod.rs`.

Full instructions: **[docs/reverse_engineering.md](docs/reverse_engineering.md)**

---

## Building the CLI

```bash
cargo build
cargo run -- --help
```

### Available commands

```
ergomate scan            # List nearby BLE devices
ergomate height <CM>     # Move desk to height in centimetres
ergomate preset <N>      # Recall preset 1–4
ergomate stop            # Stop desk movement
ergomate status          # Print current desk height
```

### Verbose logging

```bash
RUST_LOG=debug cargo run -- -v scan
```

---

## Running protocol tests

```bash
cargo test
```

The `src/protocol/frames.rs` module includes unit tests for frame
encoding/decoding. Run them after updating the protocol constants to
verify correctness.

---

## Tech stack

| Tool               | Purpose                                       |
|--------------------|-----------------------------------------------|
| Rust + clap        | CLI implementation                            |
| btleplug           | Cross-platform BLE library                    |
| tokio              | Async runtime                                 |
| ADB                | Pull HCI snoop logs from Android              |
| Wireshark          | Inspect and filter BLE packets                |
| Python / Jupyter   | Automate frame analysis across capture sessions |
| RustRover          | IDE                                           |

---

## License

MIT — see [LICENSE](LICENSE).

