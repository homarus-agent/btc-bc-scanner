//! Coinbase reward scanning and CSV output.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::address::{extract_address, format_date_utc};
use crate::client::Esplora;
use crate::error::{Result, ScanError};

/// One unspent early coinbase reward, as written to the CSV.
#[derive(Debug, Clone, Serialize)]
pub struct RewardRow {
    /// Height of the block that mined the reward.
    pub block_height: u64,
    /// UTC date of the block, `YYYY-MM-DD`.
    pub date_utc: String,
    /// P2PKH address derived from the output's public key.
    pub address: String,
    /// Transaction id of the coinbase transaction.
    pub coinbase_txid: String,
    /// Reward value in satoshis, as reported by the API.
    pub value_sats: u64,
    /// Esplora script type, for example `p2pk`.
    pub script_type: String,
}

/// Parameters controlling a scan.
#[derive(Debug, Clone)]
pub struct ScanConfig {
    /// Stop once this many unspent rewards have been found.
    pub target: usize,
    /// First block height to inspect (genesis is unspendable and skipped).
    pub start_height: u64,
    /// Last block height to inspect.
    pub max_height: u64,
}

/// The rows found by a scan and the last height inspected.
#[derive(Debug, Clone)]
pub struct ScanOutcome {
    /// Unspent rewards in discovery order.
    pub rows: Vec<RewardRow>,
    /// The last block height actually inspected, if any.
    pub last_scanned_height: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct Tx {
    vout: Vec<Vout>,
    #[serde(default)]
    status: TxStatus,
}

#[derive(Debug, Default, Deserialize)]
struct TxStatus {
    #[serde(default)]
    block_time: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct Vout {
    #[serde(default)]
    scriptpubkey: String,
    #[serde(default)]
    scriptpubkey_type: String,
    #[serde(default)]
    scriptpubkey_address: Option<String>,
    value: u64,
}

#[derive(Debug, Deserialize)]
struct Outspend {
    #[serde(default = "default_spent")]
    spent: bool,
}

/// Esplora omits `spent` for outputs it has no record of; treat that as spent.
fn default_spent() -> bool {
    true
}

/// Scans coinbase outputs until `config.target` unspent ones are found.
///
/// Every coinbase output is considered regardless of its value; each row
/// records the value reported by the API. `on_row` is called with the running
/// count and the newly found row, so callers can print progress without
/// duplicating the scan loop.
///
/// # Errors
/// Returns [`ScanError`] when an API request fails, a response is malformed, or
/// a block has no coinbase output.
pub fn scan<F>(client: &Esplora, config: &ScanConfig, mut on_row: F) -> Result<ScanOutcome>
where
    F: FnMut(usize, &RewardRow),
{
    let mut rows = Vec::with_capacity(config.target);
    let mut height = config.start_height;
    let mut last_scanned_height = None;

    while rows.len() < config.target && height <= config.max_height {
        let block_hash = client.get_text(&format!("/block-height/{height}"))?;
        let coinbase_txid = client.get_text(&format!("/block/{block_hash}/txid/0"))?;
        let tx: Tx = client.get_json(&format!("/tx/{coinbase_txid}"))?;

        let output = tx
            .vout
            .first()
            .ok_or(ScanError::MissingCoinbase { height })?;

        let outspend: Outspend = client.get_json(&format!("/tx/{coinbase_txid}/outspend/0"))?;

        if !outspend.spent {
            let date_utc = tx
                .status
                .block_time
                .map(format_date_utc)
                .unwrap_or_default();
            let address = extract_address(
                output.scriptpubkey_address.as_deref(),
                &output.scriptpubkey_type,
                &output.scriptpubkey,
            );

            rows.push(RewardRow {
                block_height: height,
                date_utc,
                address,
                coinbase_txid,
                value_sats: output.value,
                script_type: output.scriptpubkey_type.clone(),
            });

            if let Some(row) = rows.last() {
                on_row(rows.len(), row);
            }
        }

        last_scanned_height = Some(height);
        height += 1;
    }

    Ok(ScanOutcome {
        rows,
        last_scanned_height,
    })
}

/// Writes `rows` to `path` as a CSV with the scanner's column layout.
///
/// # Errors
/// Returns [`ScanError::Csv`] or [`ScanError::Io`] when the file cannot be
/// written.
pub fn write_csv(path: &Path, rows: &[RewardRow]) -> Result<()> {
    let mut writer = csv::WriterBuilder::new()
        .terminator(csv::Terminator::CRLF)
        .from_path(path)?;
    for row in rows {
        writer.serialize(row)?;
    }
    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(height: u64) -> RewardRow {
        RewardRow {
            block_height: height,
            date_utc: "2009-01-09".to_string(),
            address: "PLACEHOLDER_ADDRESS".to_string(),
            coinbase_txid: "0e3e2357e806b6cdb1f70b54c3a3a17b6714ee1f0e68bebb44a74b1efd512098"
                .to_string(),
            value_sats: 5_000_000_000,
            script_type: "p2pk".to_string(),
        }
    }

    #[test]
    fn writes_the_expected_csv_columns() {
        let path = std::env::temp_dir().join(format!(
            "btc-bc-scanner-test-{}-{}.csv",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock after epoch")
                .as_nanos()
        ));

        write_csv(&path, &[row(1)]).expect("writes");
        let contents = std::fs::read_to_string(&path).expect("reads");
        let _ = std::fs::remove_file(&path);

        assert_eq!(
            contents,
            "block_height,date_utc,address,coinbase_txid,value_sats,script_type\r\n\
             1,2009-01-09,PLACEHOLDER_ADDRESS,\
             0e3e2357e806b6cdb1f70b54c3a3a17b6714ee1f0e68bebb44a74b1efd512098,5000000000,p2pk\r\n"
        );
    }

    #[test]
    fn treats_missing_outspend_status_as_spent() {
        let outspend: Outspend = serde_json::from_str("{}").expect("parses");

        assert!(outspend.spent);
        assert!(
            !serde_json::from_str::<Outspend>("{\"spent\":false}")
                .expect("parses")
                .spent
        );
    }
}
