//! Early Bitcoin coinbase reward scanner.
//!
//! Builds a CSV of early Bitcoin coinbase outputs that are still unspent, using
//! the public Blockstream Esplora API.
//!
//! Early coinbase outputs used pay-to-public-key (P2PK) scripts, so the address
//! is derived from the output's public key. "Unspent" is checked per coinbase
//! output (`txid:0`), which is the accurate test for "this specific reward has
//! never moved". Values are not filtered: an output is recorded with whatever
//! value the chain reports.

pub mod address;
pub mod client;
pub mod error;
pub mod scan;

pub use address::{extract_address, format_date_utc, p2pk_to_address};
pub use client::Esplora;
pub use error::{Result, ScanError};
pub use scan::{scan, write_csv, RewardRow, ScanConfig, ScanOutcome};
