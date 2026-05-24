# deskup architecture (C4)

This document describes the deskup runtime using the [C4 model](https://c4model.com/)
levels (Context → Container → Component). Diagrams are rendered with Mermaid
[`flowchart`](https://mermaid.js.org/syntax/flowchart.html) and
[`sequenceDiagram`](https://mermaid.js.org/syntax/sequenceDiagram.html) syntax
so they render reliably on GitHub
([reference](https://docs.github.com/get-started/writing-on-github/working-with-advanced-formatting/creating-diagrams#creating-mermaid-diagrams)).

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
flowchart LR
    user(["👤 Desk owner<br/><i>runs commands in a terminal</i>"])
    deskup["<b>deskup CLI</b><br/><i>Cross-platform Rust CLI<br/>for Bluetooth standing desks</i>"]
    desk["🪑 Standing desk<br/><i>Bluetooth-enabled<br/>(e.g. AOKE)</i>"]
    os["OS Bluetooth stack<br/><i>BlueZ / CoreBluetooth / WinRT</i>"]
    config[("User data directory<br/><i>XDG / AppSupport / AppData</i>")]

    user -->|shell| deskup
    deskup -->|btleplug: scan / connect / GATT| os
    os -->|Bluetooth LE| desk
    deskup -->|read & write JSON| config

    classDef system fill:#1168bd,stroke:#0b4884,color:#fff
    classDef external fill:#999,stroke:#666,color:#fff
    classDef store fill:#438dd5,stroke:#2e5f8e,color:#fff
    class deskup system
    class desk,os external
    class config store
```

---

## Level 2 — Containers

Inside the deskup process, three top-level Rust modules collaborate. The
plugin registry is the seam between the transport-agnostic core and the
vendor-specific plugins.

```mermaid
flowchart TB
    user(["👤 Desk owner"])

    subgraph process["deskup CLI process"]
        cli["<b>CLI frontend</b><br/><i>Rust + clap</i><br/>parses args, dispatches commands"]
        core["<b>Runtime core</b><br/><i>Rust async (tokio)</i><br/>discovery, sessions,<br/>transports, persistence"]
        plugins["<b>Plugin layer</b><br/><i>Rust trait objects</i><br/>vendor scanners,<br/>protocols, handlers"]
        config[("<b>Config & presets</b><br/><i>JSON on disk</i>")]
    end

    os["OS Bluetooth stack"]
    desk["🪑 Standing desk"]

    user -->|shell| cli
    cli -->|DeskConnectionTarget,<br/>height/preset intents| core
    core -->|PluginRegistry lookup| plugins
    core -->|load / save| config
    core -->|btleplug| os
    os -->|BLE GATT| desk

    classDef container fill:#1168bd,stroke:#0b4884,color:#fff
    classDef external fill:#999,stroke:#666,color:#fff
    classDef store fill:#438dd5,stroke:#2e5f8e,color:#fff
    class cli,core,plugins container
    class os,desk external
    class config store
```

---

## Level 3 — Components (inside the runtime core)

This is the most useful view for contributors. It maps directly to
`src/core/*` and `src/plugins/*`.

```mermaid
flowchart TB
    subgraph cli_box["CLI frontend — src/commands"]
        cmd_scan["scan<br/><i>interactive picker</i>"]
        cmd_height["height<br/><i>set absolute height</i>"]
        cmd_preset["preset<br/><i>save / go / list / delete</i>"]
        cmd_status["status<br/><i>read current height</i>"]
    end

    subgraph core_box["Runtime core — src/core"]
        contracts["contracts<br/><i>traits</i>"]
        registry["registry<br/><i>factory tables</i>"]
        model["model<br/><i>value types</i>"]
        discovery["discovery<br/><i>scan + validate</i>"]
        session["session<br/><i>DeskService facade</i>"]
        transports["transports<br/><i>BLE + virtual</i>"]
        support["support<br/><i>Config + PresetConfig</i>"]
    end

    subgraph plugin_box["Plugin layer — src/plugins"]
        p_aoke["aoke<br/><i>AOKE BLE desks</i>"]
        p_debug["debug<br/><i>virtual e2e desk</i>"]
        p_tmpl["_template<br/><i>skeleton, skipped</i>"]
    end

    buildrs["build.rs<br/><i>compile-time codegen</i>"]
    btleplug["btleplug<br/><i>cross-platform BLE</i>"]

    cmd_scan --> discovery
    cmd_scan --> support
    cmd_height --> session
    cmd_preset --> support
    cmd_preset --> session
    cmd_status --> session

    session --> registry
    session --> discovery
    session --> transports
    discovery --> registry
    transports --> contracts

    p_aoke -->|register| registry
    p_debug -->|register| registry
    buildrs -.->|generates<br/>register_generated_plugins| plugin_box

    transports --> btleplug
    discovery --> btleplug

    classDef component fill:#85bbf0,stroke:#5d82a8,color:#000
    classDef plugin fill:#f4c87b,stroke:#a8884a,color:#000
    classDef external fill:#999,stroke:#666,color:#fff
    class cmd_scan,cmd_height,cmd_preset,cmd_status component
    class contracts,registry,model,discovery,session,transports,support component
    class p_aoke,p_debug,p_tmpl plugin
    class buildrs,btleplug external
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
- Protocol details? See [protocol/aoke/README.md](./protocol/aoke/README.md) and [protocol/aoke/quickref.md](./protocol/aoke/quickref.md).
