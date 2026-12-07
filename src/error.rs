//! Errors raised by the early Bitcoin reward scanner.

use thiserror::Error;

/// Anything that can go wrong while querying Esplora or writing the CSV.
#[derive(Debug, Error)]
pub enum ScanError {
    /// A request could not be completed after every retry was exhausted.
    #[error("{0}")]
    Request(String),

    /// An Esplora response was not valid JSON for the expected shape.
    #[error("invalid JSON from {url}: {source}")]
    Json {
        /// The URL that returned the response.
        url: String,
        /// The underlying `serde_json` error.
        #[source]
        source: serde_json::Error,
    },

    /// A block did not contain the coinbase output the scanner expected.
    #[error("block {height} has no coinbase output")]
    MissingCoinbase {
        /// The height being scanned.
        height: u64,
    },

    /// A P2PK script held a public key that could not be parsed.
    #[error("invalid public key {key}: {reason}")]
    InvalidPublicKey {
        /// The hex encoded public key from the script.
        key: String,
        /// Why the key was rejected.
        reason: String,
    },

    /// The CSV output could not be written.
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    /// The output file could not be created.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// The command line could not be interpreted.
    #[error("{0}")]
    Usage(String),
}

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, ScanError>;
