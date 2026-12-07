//! Minimal blocking Esplora client with retry and backoff.

use std::thread::sleep;
use std::time::Duration;

use reqwest::blocking::Client;
use serde::de::DeserializeOwned;

use crate::error::{Result, ScanError};

/// How many times a request is attempted before giving up.
const RETRIES: u32 = 5;

/// A small blocking client for one Esplora API root.
pub struct Esplora {
    client: Client,
    root: String,
    delay: Duration,
}

impl Esplora {
    /// Builds a client for `root`, applying `timeout` to each request.
    ///
    /// A `delay` is slept after every successful request to stay polite to the
    /// public API.
    ///
    /// # Errors
    /// Returns [`ScanError::Request`] if the underlying HTTP client cannot be
    /// constructed.
    pub fn new(root: impl Into<String>, timeout: Duration, delay: Duration) -> Result<Self> {
        let client = Client::builder()
            .timeout(timeout)
            .user_agent("btc-bc-scanner/1.0")
            .build()
            .map_err(|error| ScanError::Request(format!("failed to build HTTP client: {error}")))?;

        Ok(Self {
            client,
            root: root.into().trim_end_matches('/').to_string(),
            delay,
        })
    }

    /// GETs `path` and returns the trimmed response body.
    ///
    /// # Errors
    /// Returns [`ScanError::Request`] when every attempt fails.
    pub fn get_text(&self, path: &str) -> Result<String> {
        Ok(self.get(path)?.trim().to_string())
    }

    /// GETs `path` and deserialises the response body as JSON.
    ///
    /// # Errors
    /// Returns [`ScanError::Request`] when every attempt fails, or
    /// [`ScanError::Json`] when the body is not the expected shape.
    pub fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = self.url(path);
        let body = self.get(path)?;
        serde_json::from_str(&body).map_err(|source| ScanError::Json { url, source })
    }

    fn get(&self, path: &str) -> Result<String> {
        let url = self.url(path);
        let mut last_error = String::new();

        for attempt in 0..RETRIES {
            match self.client.get(&url).send() {
                Ok(response) if response.status().is_success() => match response.text() {
                    Ok(body) => {
                        if !self.delay.is_zero() {
                            sleep(self.delay);
                        }
                        return Ok(body);
                    }
                    Err(error) => {
                        last_error = format!("request to {url} failed: {error}");
                    }
                },
                Ok(response) => {
                    let status = response.status();
                    let body = response.text().unwrap_or_default();
                    last_error = format!("HTTP {status} from {url}: {}", one_line(&body));
                }
                Err(error) => {
                    last_error = format!("request to {url} failed: {error}");
                }
            }

            let wait = 1u64 << attempt;
            eprintln!("  request failed ({last_error}); retrying in {wait}s...");
            sleep(Duration::from_secs(wait));
        }

        Err(ScanError::Request(format!(
            "Giving up on {url}: {last_error}"
        )))
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.root, path)
    }
}

/// Collapses a response body into a single short line for error messages.
fn one_line(text: &str) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() > 200 {
        let truncated: String = compact.chars().take(200).collect();
        format!("{truncated}...")
    } else {
        compact
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_trailing_slashes_from_the_root() {
        let client = Esplora::new(
            "https://example.invalid/api/",
            Duration::from_secs(1),
            Duration::from_millis(0),
        )
        .expect("client builds");

        assert_eq!(
            client.url("/block-height/1"),
            "https://example.invalid/api/block-height/1"
        );
    }

    #[test]
    fn collapses_multiline_error_bodies() {
        assert_eq!(one_line("  bad\n gateway \t"), "bad gateway");
    }
}
