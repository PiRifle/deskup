//! Central plugin registry with registration pattern.
//!
//! The registry is initialised exactly once per process (factories are cheap
//! `fn` pointers) and cached behind a `OnceLock`. Hot scan paths read from the
//! cached registry instead of rebuilding it on every call.
//!
//! Some plugins are *opt-in* — e.g. the synthetic debug scanner used for
//! plugin-path verification. Those plugins are filtered out of every public
//! enumeration unless `set_debug_devices_enabled(true)` has been called
//! (typically via the global `--enable-debug-devices` CLI flag or the
//! `DESKUP_ENABLE_DEBUG_DEVICES=1` env var). Caching is intentionally of the
//! *unfiltered* registry so that toggling the gate at runtime (e.g. between
//! tests) always reflects the current state without staleness.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use anyhow::Result;

use crate::core::contracts::{DeskHandler, DeskProtocol, HandshakeMetadata, ScannerPlugin};
use crate::core::model::ScannerClaim;

type ScannerFactory = fn() -> Result<Box<dyn ScannerPlugin>>;
type ProtocolFactory = fn() -> Box<dyn DeskProtocol>;
type HandlerFactory = fn() -> Box<dyn DeskHandler>;

pub struct PluginRegistry {
    scanner_factories: Vec<ScannerFactory>,
    protocol_factories: HashMap<&'static str, ProtocolFactory>,
    handler_factories: HashMap<&'static str, HandlerFactory>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self {
            scanner_factories: Vec::new(),
            protocol_factories: HashMap::new(),
            handler_factories: HashMap::new(),
        }
    }

    pub fn register_scanner_factory(&mut self, factory: ScannerFactory) {
        self.scanner_factories.push(factory);
    }

    pub fn register_protocol_factory(&mut self, id: &'static str, factory: ProtocolFactory) {
        self.protocol_factories.insert(id, factory);
    }

    pub fn register_handler_factory(&mut self, protocol_id: &'static str, factory: HandlerFactory) {
        self.handler_factories.insert(protocol_id, factory);
    }

    pub fn instantiate_scanners(&self) -> Result<Vec<Box<dyn ScannerPlugin>>> {
        self.scanner_factories
            .iter()
            .map(|factory| factory())
            .collect()
    }

    pub fn instantiate_protocol(&self, id: &str) -> Option<Box<dyn DeskProtocol>> {
        self.protocol_factories.get(id).map(|factory| factory())
    }

    pub fn instantiate_protocol_for_scanner(
        &self,
        scanner_id: &str,
    ) -> Option<(&'static str, Box<dyn DeskProtocol>)> {
        for (protocol_id, factory) in &self.protocol_factories {
            let protocol = factory();
            if protocol.scanner_id() == scanner_id {
                return Some((*protocol_id, protocol));
            }
        }
        None
    }

    pub fn instantiate_handler(&self, protocol_id: &str) -> Option<Box<dyn DeskHandler>> {
        self.handler_factories
            .get(protocol_id)
            .map(|factory| factory())
    }
}

include!(concat!(env!("OUT_DIR"), "/plugin_registry_gen.rs"));

// ---------------------------------------------------------------------------
// Registry caching and opt-in gating
// ---------------------------------------------------------------------------

static REGISTRY: OnceLock<PluginRegistry> = OnceLock::new();
static DEBUG_DEVICES_ENABLED: AtomicBool = AtomicBool::new(false);

fn registry() -> &'static PluginRegistry {
    REGISTRY.get_or_init(|| {
        let mut registry = PluginRegistry::new();
        register_generated_plugins(&mut registry);
        registry
    })
}

/// Enable or disable enumeration of opt-in plugins (debug devices).
///
/// Idempotent and cheap. Intended to be called once at startup from `main`,
/// but safe to flip in tests provided no scanner enumeration is in flight.
pub fn set_debug_devices_enabled(enabled: bool) {
    DEBUG_DEVICES_ENABLED.store(enabled, Ordering::Relaxed);
}

/// Whether opt-in (debug) plugins are currently enabled.
pub fn debug_devices_enabled() -> bool {
    DEBUG_DEVICES_ENABLED.load(Ordering::Relaxed)
}

fn scanner_is_visible(scanner: &dyn ScannerPlugin) -> bool {
    !scanner.requires_explicit_opt_in() || debug_devices_enabled()
}

// ---------------------------------------------------------------------------
// Public API — every enumeration helper respects the opt-in gate.
// Lookup-by-id helpers (`resolve_protocol_by_id`, `resolve_handler_by_protocol_id`)
// stay unfiltered so saved bindings remain runnable when the gate is on; the
// gate for saved bindings is enforced at connection time by `DeskService`.
// ---------------------------------------------------------------------------

pub fn registered_scanner_plugins() -> Result<Vec<Box<dyn ScannerPlugin>>> {
    let scanners = registry().instantiate_scanners()?;
    Ok(scanners
        .into_iter()
        .filter(|s| scanner_is_visible(s.as_ref()))
        .collect())
}

pub fn claim_with_registered_scanners(
    name: &str,
    metadata: &HandshakeMetadata,
) -> Result<Option<ScannerClaim>> {
    for scanner in registered_scanner_plugins()? {
        if !name.is_empty() && !scanner.advertisement_match(name) {
            continue;
        }
        if scanner.handshake_match(metadata) {
            return Ok(Some(scanner.claim()));
        }
    }
    Ok(None)
}

pub fn resolve_protocol_by_id(id: &str) -> Option<Box<dyn DeskProtocol>> {
    registry().instantiate_protocol(id)
}

pub fn resolve_handler_by_protocol_id(protocol_id: &str) -> Option<Box<dyn DeskHandler>> {
    registry().instantiate_handler(protocol_id)
}

pub fn resolve_protocol_by_scanner_id(
    scanner_id: &str,
) -> Option<(&'static str, Box<dyn DeskProtocol>)> {
    registry().instantiate_protocol_for_scanner(scanner_id)
}

pub fn claim_non_scanned_by_name(name: &str) -> Result<Option<ScannerClaim>> {
    for scanner in registered_scanner_plugins()? {
        if !scanner.discovered_out_of_band() {
            continue;
        }
        if scanner.advertisement_match(name) {
            return Ok(Some(scanner.claim()));
        }
    }
    Ok(None)
}

/// If a scanner that *would* match `name` is currently hidden behind the
/// opt-in gate, return its display name. Used to give a clear "pass
/// --enable-debug-devices" message instead of a generic "device not found".
pub fn disabled_opt_in_scanner_matching(name: &str) -> Result<Option<&'static str>> {
    if debug_devices_enabled() {
        return Ok(None);
    }
    for scanner in registry().instantiate_scanners()? {
        if scanner.requires_explicit_opt_in() && scanner.advertisement_match(name) {
            return Ok(Some(scanner.display_name()));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Serialise tests that mutate the global debug-devices gate so they
    /// don't see each other's writes under `cargo test`'s parallel runner.
    static GATE_GUARD: Mutex<()> = Mutex::new(());

    fn with_debug_enabled<R>(enabled: bool, f: impl FnOnce() -> R) -> R {
        let _lock = GATE_GUARD
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let prev = debug_devices_enabled();
        set_debug_devices_enabled(enabled);
        let out = f();
        set_debug_devices_enabled(prev);
        out
    }

    #[test]
    fn excludes_opt_in_scanners_by_default() {
        with_debug_enabled(false, || {
            let ids: Vec<_> = registered_scanner_plugins()
                .expect("registry")
                .into_iter()
                .map(|s| s.id())
                .collect();
            assert!(
                !ids.iter().any(|id| id.contains("debug")),
                "debug scanner leaked into default enumeration: {ids:?}"
            );
        });
    }

    #[test]
    fn includes_opt_in_scanners_when_enabled() {
        with_debug_enabled(true, || {
            let ids: Vec<_> = registered_scanner_plugins()
                .expect("registry")
                .into_iter()
                .map(|s| s.id())
                .collect();
            assert!(
                ids.iter().any(|id| id.contains("debug")),
                "debug scanner missing after enabling opt-in: {ids:?}"
            );
        });
    }

    #[test]
    fn claim_non_scanned_skips_debug_when_disabled() {
        with_debug_enabled(false, || {
            let claim = claim_non_scanned_by_name("debug-virtual-device").expect("claim ok");
            assert!(claim.is_none(), "debug scanner should be gated off");
        });
    }

    #[test]
    fn claim_non_scanned_matches_debug_when_enabled() {
        with_debug_enabled(true, || {
            let claim = claim_non_scanned_by_name("debug-virtual-device").expect("claim ok");
            assert!(claim.is_some(), "debug scanner should match when enabled");
        });
    }

    #[test]
    fn disabled_opt_in_matcher_reports_hidden_match() {
        with_debug_enabled(false, || {
            let hit = disabled_opt_in_scanner_matching("debug-virtual-device").expect("ok");
            assert!(hit.is_some(), "expected hidden debug scanner match");
        });
        with_debug_enabled(true, || {
            let hit = disabled_opt_in_scanner_matching("debug-virtual-device").expect("ok");
            assert!(hit.is_none(), "gate disabled, helper must return None");
        });
    }
}
