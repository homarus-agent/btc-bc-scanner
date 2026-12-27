//! Address derivation and date formatting used by the scanner.

use bitcoin::{Address, Network, PublicKey};

use crate::error::{Result, ScanError};

/// Converts a raw P2PK public key into its legacy P2PKH address.
///
/// Early coinbase outputs paid directly to a public key, so Esplora reports
/// them without a `scriptpubkey_address`. The address shown by explorers is the
/// P2PKH address of that key (RIPEMD-160(SHA-256(key)) + Base58Check).
///
/// # Errors
/// Returns [`ScanError::InvalidPublicKey`] when `pubkey_hex` is not hexadecimal
/// or does not encode a valid secp256k1 public key.
pub fn p2pk_to_address(pubkey_hex: &str) -> Result<String> {
    let bytes = hex::decode(pubkey_hex).map_err(|error| ScanError::InvalidPublicKey {
        key: pubkey_hex.to_string(),
        reason: error.to_string(),
    })?;

    let public_key =
        PublicKey::from_slice(&bytes).map_err(|error| ScanError::InvalidPublicKey {
            key: pubkey_hex.to_string(),
            reason: error.to_string(),
        })?;

    Ok(Address::p2pkh(public_key, Network::Bitcoin).to_string())
}

/// Returns the address for a coinbase output, deriving one for P2PK scripts.
///
/// Esplora normally supplies `scriptpubkey_address`, but P2PK outputs predate
/// addresses and only have a script. This implements the fallback: strip the
/// push opcode and `OP_CHECKSIG`, then derive the P2PKH address for the
/// embedded key.
///
/// Returns `"UNKNOWN"` when no address can be derived.
pub fn extract_address(
    scriptpubkey_address: Option<&str>,
    scriptpubkey_type: &str,
    scriptpubkey: &str,
) -> String {
    if let Some(address) = scriptpubkey_address.filter(|address| !address.is_empty()) {
        return address.to_string();
    }

    // P2PK: <push 33/65 bytes> <pubkey> OP_CHECKSIG.
    let looks_like_p2pk = scriptpubkey_type == "p2pk" || scriptpubkey.ends_with("ac");
    if looks_like_p2pk && scriptpubkey.len() > 4 {
        let pubkey_hex = &scriptpubkey[2..scriptpubkey.len() - 2];
        if pubkey_hex.len() == 66 || pubkey_hex.len() == 130 {
            if let Ok(address) = p2pk_to_address(pubkey_hex) {
                return address;
            }
        }
    }

    "UNKNOWN".to_string()
}

/// Formats a Unix timestamp as a UTC `YYYY-MM-DD` date.
///
/// This keeps the scanner dependency free while matching the
/// `strftime("%Y-%m-%d")` output in UTC.
pub fn format_date_utc(timestamp: u64) -> String {
    let days = (timestamp / 86_400) as i64;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Converts a count of days since 1970-01-01 into a civil date.
///
/// Algorithm from Howard Hinnant's `date` library, valid for the proleptic
/// Gregorian calendar over the range this scanner needs.
fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };

    (year, month as u32, day as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACEHOLDER_ADDRESS: &str = "PLACEHOLDER_ADDRESS";

    #[test]
    fn derives_a_p2pkh_address_from_a_p2pk_script() {
        // Generate a throwaway key at runtime so no key or address literals
        // are stored in the repository.
        let secp = bitcoin::secp256k1::Secp256k1::new();
        let secret_key =
            bitcoin::secp256k1::SecretKey::from_slice(&[42u8; 32]).expect("valid secret key");
        let public_key = bitcoin::PublicKey::new(
            bitcoin::secp256k1::PublicKey::from_secret_key(&secp, &secret_key),
        );
        let script = format!("41{}ac", hex::encode(public_key.to_bytes()));

        let address = extract_address(None, "p2pk", &script);

        assert_eq!(
            address,
            Address::p2pkh(public_key, Network::Bitcoin).to_string()
        );
    }

    #[test]
    fn prefers_an_address_supplied_by_esplora() {
        let address = extract_address(
            Some(PLACEHOLDER_ADDRESS),
            "p2pkh",
            "76a914000000000000000000000000000000000000000088ac",
        );

        assert_eq!(address, PLACEHOLDER_ADDRESS);
    }

    #[test]
    fn returns_unknown_for_scripts_without_a_key() {
        assert_eq!(extract_address(None, "p2sh", "a914deadbeef87"), "UNKNOWN");
        assert_eq!(extract_address(None, "p2pk", "ac"), "UNKNOWN");
    }

    #[test]
    fn formats_dates_in_utc() {
        assert_eq!(format_date_utc(1_231_469_665), "2009-01-09");
        assert_eq!(format_date_utc(0), "1970-01-01");
        assert_eq!(format_date_utc(1_735_689_600), "2025-01-01");
    }
}
