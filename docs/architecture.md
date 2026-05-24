# deskup architecture (C4)

This document describes the deskup runtime using the [C4 model](https://c4model.com/).
Diagrams are written in Mermaid and render natively on GitHub.

The system is organised in four layers:

1. **CLI frontend** (`src/main.rs`, `src/commands/`) — parses arguments and
   delegates to the core.
2. **Runtime core** (`src/core/`) — orchestrates discovery, sessions,
   transports, persistence, and the plugin registry.
3. **Plugin layer** (`src/plugins/`) — vendor-specific scanners, protocols,
   and handlers; loaded by `build.rs` at compile time.
4. **Persistent storage** — JSON files in the user's platform data directory.

For per-component deep dives see [`components/`](./components/README.md). For
the extension workflow see [EXTENDING.md](./EXTENDING.md). For maintenance see
[MAINTAINING.md](./MAINTAINING.md).

---

## Level 1 — System context

Who uses deskup and what does it talk to?

```mermaid
C4Context
    title System Context — deskup

    Person(user, "Desk owner", "Wants to control desk height from the terminal or scripts")

    System(deskup, "deskup CLI", "Cross-platform Rust CLI for controlling Bluetooth standing desks")

    System_Ext(desk, "Standing desk", "Bluetooth-enabled height-adjustable desk (e.g. AOKE)")
    System_Ext(os_ble, "OS Bluetooth stack", "BlueZ (Linux) / CoreBluetooth (macOS) / WinRT (Windows)")
    SystemDb_Ext(config_dir, "User data directory", "Platform-specific (XDG / AppSupport / AppData)")

    Rel(user, deskup, "Runs commands", "shell")
    Rel(deskup, os_ble, "Scans / connects / writes / subscribes", "btleplug")
    Rel(os_ble, desk, "BLE GATT", "Bluetooth LE")
    Rel(deskup, config_dir, "Reads & writes config + presets", "JSON files")
```

---

## Level 2 — Containers

Inside the deskup process, three top-level Rust modules collaborate. The
plugin registry is the seam between the transport-agnostic core and the
vendor-specific plugins.

```mermaid
C4Container
    title Container — deskup process

    Person(user, "Desk owner")

    System_Boundary(deskup, "deskup CLI process") {
        Container(cli, "CLI frontend", "Rust + clap", "Parses args, dispatches commands")
        Container(core, "Runtime core", "Rust async (tokio)", "Discovery, sessions, transports, persistence")
        Container(plugins, "Plugin layer", "Rust trait objects", "Vendor scanners, protocols, handlers")
        ContainerDb(config, "Config & presets", "JSON on disk", "~/.local/share/deskup/*.json (or platform equiv.)")
    }

    System_Ext(os_ble, "OS Bluetooth stack")
    System_Ext(desk, "Standing desk")

    Rel(user, cli, "Runs", "shell")
    Rel(cli, core, "DeskConnectionTarget, height/preset intents")
    Rel(core, plugins, "Looks up scanner / protocol / handler", "PluginRegistry")
    Rel(core, config, "Load / save")
    Rel(core, os_ble, "Scan / connect / GATT I/O", "btleplug")
    Rel(os_ble, desk, "BLE GATT", "Bluetooth LE")
```

---

## Level 3 — Components (inside the runtime core)

This is the most useful view for contributors. It maps directly to
`src/core/*` and `src/plugins/*`.

```mermaid
C4Component
    title Component — runtime core + plugins

    Container_Boundary(cli, "CLI frontend (src/commands)") {
        Component(cmd_scan,    "scan",    "Rust",         "Interactive TUI device picker (ratatui)")
        Component(cmd_height,  "height",  "Rust",         "Set absolute height")
        Component(cmd_preset,  "preset",  "Rust",         "save / go / list / delete")
        Component(cmd_status,  "status",  "Rust",         "Read current height")
    }

    Container_Boundary(core, "Runtime core (src/core)") {
        Component(contracts,  "contracts",  "traits",  "ScannerPlugin / DeskProtocol / DeskTransport / DeskHandler")
        Component(registry,   "registry",   "Rust",    "Factory tables keyed by protocol ID")
        Component(model,      "model",      "Rust",    "ScanDevice, DeviceBinding, ScannerClaim")
        Component(discovery,  "discovery",  "async",   "scanner_service + peripheral_service + validation")
        Component(session,    "session",    "async",   "DeskService — high-level facade")
        Component(transports, "transports", "async",   "BleDeskTransport, VirtualDeskTransport")
        Component(support,    "support",    "Rust",    "Config + PresetConfig + name utilities")
    }

    Container_Boundary(plugins, "Plugin layer (src/plugins)") {
        Component(p_aoke,  "aoke",  "plugin",  "AOKE scanner + protocol + handler")
        Component(p_debug, "debug", "plugin",  "Virtual desk for e2e tests")
        Component(p_tmpl,  "_template", "skeleton", "Starting point for new vendors (skipped by build.rs)")
    }

    Container_Ext(buildrs, "build.rs", "Auto-generates plugin registration at compile time")
    System_Ext(btleplug, "btleplug", "Cross-platform BLE crate")

    Rel(cmd_scan,   discovery,  "scan_for_devices / RealtimeDeskScanner")
    Rel(cmd_scan,   support,    "save selected DeviceBinding")
    Rel(cmd_height, session,    "DeskService::set_height")
    Rel(cmd_preset, support,    "PresetConfig read/write")
    Rel(cmd_preset, session,    "DeskService::set_height (preset go)")
    Rel(cmd_status, session,    "DeskService::get_height")

    Rel(session,    registry,   "resolve protocol + handler")
    Rel(session,    discovery,  "PeripheralService for connect")
    Rel(session,    transports, "wrap connected peripheral")
    Rel(discovery,  registry,   "iterate registered scanners")
    Rel(transports, contracts,  "implements DeskTransport")

    Rel(p_aoke,  registry, "register() — scanner/protocol/handler factories")
    Rel(p_debug, registry, "register() — virtual factories")
    Rel(buildrs, plugins,  "discovers vendor folders, emits register_generated_plugins()")

    Rel(transports, btleplug, "GATT write + notifications")
    Rel(discovery,  btleplug, "Central scan + connect")
```

---

## Cross-cutting flows

### Setting a height

```mermaid
sequenceDiagram
    autonumber
    actor User
    participant CLI as commands::height
    participant Svc as core::session::DeskService
    participant Reg as core::registry
    participant Disc as core::discovery
    participant Tx as core::transports::BleDeskTransport
    participant Plug as plugins::aoke (handler+protocol)
    participant Desk as Standing desk

    User->>CLI: deskup height 110
    CLI->>Svc: connect(target)
    Svc->>Reg: resolve protocol + handler by scanner id
    Svc->>Disc: PeripheralService::connect(binding)
    Disc-->>Svc: connected Peripheral
    Svc->>Tx: wrap peripheral with protocol UUIDs
    CLI->>Svc: set_height(110.0, on_progress)
    Svc->>Plug: handler.set_height(transport, 110.0)
    Plug->>Plug: protocol.encode_set_height(110.0)
    Plug->>Tx: send_packet(bytes)
    Tx->>Desk: GATT write
    Desk-->>Tx: GATT notify (current height)
    Tx-->>Plug: ValueNotification stream
    Plug->>Plug: protocol.parse_height_notification()
    Plug-->>CLI: on_progress(cm) … final cm
```

### Scanning and binding a device

```mermaid
sequenceDiagram
    autonumber
    actor User
    participant CLI as commands::scan
    participant Scn as core::discovery::scanner_service
    participant Reg as core::registry
    participant Periph as core::discovery::PeripheralService
    participant Plug as ScannerPlugin (per vendor)
    participant Cfg as core::support::Config

    User->>CLI: deskup scan
    CLI->>Scn: RealtimeDeskScanner
    Scn->>Reg: registered_scanner_plugins()
    loop adapter advertisements
        Scn->>Plug: advertisement_match(name)
        alt matched
            Scn->>Periph: connect + discover characteristics
            Periph-->>Scn: HandshakeMetadata
            Scn->>Plug: handshake_match(metadata)
            Plug-->>Scn: ScannerClaim
        end
    end
    Scn-->>CLI: validated devices
    CLI->>User: pick one (TUI)
    User->>CLI: selection
    CLI->>Cfg: save DeviceBinding
```

---

## Where to go next

- New to the codebase? Start with [`components/README.md`](./components/README.md).
- Adding a new desk? Read [EXTENDING.md](./EXTENDING.md).
- Cutting a release? Read [MAINTAINING.md](./MAINTAINING.md) and [RELEASE.md](./RELEASE.md).
- Protocol details? See [protocol.md](./protocol.md) and [protocol_quickref.md](./protocol_quickref.md).
