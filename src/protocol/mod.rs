//! Desk BLE protocol — frame encoding and decoding.
//!
//! # Reverse engineering status
//!
//! This module is a **template**. Fill in the constants and frame layouts
//! once you have decoded the HCI captures from `capture/`.
//!
//! ## Protocol overview (to be filled in)
//!
//! | Field        | Offset | Length | Notes                         |
//! |-------------|--------|--------|-------------------------------|
//! | Start byte  | 0      | 1      | Always `0xF1` (example)        |
//! | Command     | 1      | 1      | See `CommandId` enum            |
//! | Payload     | 2      | var    | Command-specific data           |
//! | Checksum    | last   | 1      | XOR of bytes 0..N-1 (example)  |
//!
//! Replace the values above with real values from your captures.

pub mod frames;
