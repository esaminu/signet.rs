//! PSBT (Partially Signed Bitcoin Transaction) support - BIP-174
//!
//! This module provides complete PSBT support compatible with BIP-174.
//! PSBTs are used to pass around unsigned or partially signed transactions.

mod serialize;
mod types;

pub use serialize::{PsbtParseError, PsbtSerializeError};
pub use types::Psbt;
