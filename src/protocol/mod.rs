//! Desk BLE protocol — frame encoding and decoding.
//!
//! See `docs/protocol.md` for the complete protocol specification and
//! `docs/protocol_quickref.md` for a concise command reference.
//!
//! ## Frame overview
//!
//! | Type            | Length | Start  | Checksum        |
//! |----------------|--------|--------|-----------------|
//! | Movement        | 7      | `0xa5` | none            |
//! | Absolute height | 9      | `0xa6` | XOR bytes[2..6] |
//! | Preset recall   | 7      | `0xa5` | none            |

pub mod frames;
