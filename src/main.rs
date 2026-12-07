//! CLI wrapper around the early Bitcoin reward scanner.

use std::env;
use std::path::PathBuf;
use std::process;
use std::time::Duration;

use btc_bc_scanner::{scan, write_csv, Esplora, ScanConfig};

const DEFAULT_API: &str = "https://blockstream.info/api";
const DEFAULT_OUTPUT: &str = "early_bitcoin_unspent_coinbase_rewards.csv";
const DEFAULT_START_HEIGHT: u64 = 1;
const DEFAULT_MAX_HEIGHT: u64 = 60_000;
const DEFAULT_DELAY_MS: u64 = 250;

#[derive(Debug)]
struct Args {
    target: usize,
    output: PathBuf,
    start_height: u64,
    max_height: u64,
    delay_ms: u64,
    api: Option<String>,
}

fn main() {
    let program = program_name();
    let raw_args: Vec<String> = env::args().skip(1).collect();

    let args = match parse_args(&program, &raw_args) {
        Ok(Some(args)) => args,
        Ok(None) => return,
        Err(message) => {
            eprintln!("{program}: error: {message}");
            eprintln!("Try '{program} --help' for more information.");
            process::exit(2);
        }
    };

    if let Err(error) = run(&args) {
        eprintln!("Error: {error}");
        process::exit(1);
    }
}

fn run(args: &Args) -> btc_bc_scanner::Result<()> {
    let api = args
        .api
        .clone()
        .or_else(|| env::var("BTCX_API_URL").ok())
        .unwrap_or_else(|| DEFAULT_API.to_string());
    let root = api
        .split(',')
        .map(str::trim)
        .find(|value| !value.is_empty())
        .unwrap_or(DEFAULT_API)
        .to_string();

    let timeout = env_var_u64("BTCX_HTTP_TIMEOUT", 30);
    let client = Esplora::new(
        root,
        Duration::from_secs(timeout),
        Duration::from_millis(args.delay_ms),
    )?;

    println!(
        "Scanning from block {} for {} unspent coinbase outputs...",
        args.start_height, args.target
    );

    let config = ScanConfig {
        target: args.target,
        start_height: args.start_height,
        max_height: args.max_height,
    };

    let outcome = scan(&client, &config, |count, row| {
        println!(
            "  [{count}/{}] block {}: {}",
            args.target, row.block_height, row.address
        );
    })?;

    write_csv(&args.output, &outcome.rows)?;

    let last_height = outcome
        .last_scanned_height
        .unwrap_or_else(|| args.start_height.saturating_sub(1));

    println!(
        "\nWrote {} rows to {} (scanned up to block {}).",
        outcome.rows.len(),
        args.output.display(),
        last_height
    );

    if outcome.rows.len() < args.target {
        println!("Target not reached; raise --max-height to scan further.");
    }

    Ok(())
}

/// Parses the command line, returning `None` when help was printed.
fn parse_args(program: &str, args: &[String]) -> std::result::Result<Option<Args>, String> {
    let mut parsed = Args {
        target: 100,
        output: PathBuf::from(DEFAULT_OUTPUT),
        start_height: DEFAULT_START_HEIGHT,
        max_height: DEFAULT_MAX_HEIGHT,
        delay_ms: DEFAULT_DELAY_MS,
        api: None,
    };

    let mut index = 0;
    let mut positional_target = false;

    while index < args.len() {
        let arg = args[index].as_str();

        match arg {
            "-h" | "--help" => {
                println!("{}", usage(program));
                return Ok(None);
            }
            "-o" | "--output" => {
                parsed.output = PathBuf::from(next_value(args, &mut index, arg)?);
            }
            "--start-height" => {
                parsed.start_height = parse_u64(next_value(args, &mut index, arg)?, arg)?;
            }
            "--max-height" => {
                parsed.max_height = parse_u64(next_value(args, &mut index, arg)?, arg)?;
            }
            "--delay-ms" => {
                parsed.delay_ms = parse_u64(next_value(args, &mut index, arg)?, arg)?;
            }
            "--api" => {
                parsed.api = Some(next_value(args, &mut index, arg)?.to_string());
            }
            _ if arg.starts_with("--output=") => {
                parsed.output = PathBuf::from(&arg["--output=".len()..]);
            }
            _ if arg.starts_with("--start-height=") => {
                parsed.start_height = parse_u64(&arg["--start-height=".len()..], "--start-height")?;
            }
            _ if arg.starts_with("--max-height=") => {
                parsed.max_height = parse_u64(&arg["--max-height=".len()..], "--max-height")?;
            }
            _ if arg.starts_with("--delay-ms=") => {
                parsed.delay_ms = parse_u64(&arg["--delay-ms=".len()..], "--delay-ms")?;
            }
            _ if arg.starts_with("--api=") => {
                parsed.api = Some(arg["--api=".len()..].to_string());
            }
            _ if arg.starts_with('-') && arg.len() > 1 => {
                return Err(format!("unrecognized arguments: {arg}"));
            }
            _ => {
                if positional_target {
                    return Err(format!("unrecognized arguments: {arg}"));
                }
                parsed.target = parse_positive_usize(arg, "TARGET")?;
                positional_target = true;
            }
        }

        index += 1;
    }

    if parsed.target == 0 {
        return Err("TARGET must be a positive integer".to_string());
    }

    Ok(Some(parsed))
}

/// Returns the value after a flag and advances the index past it.
fn next_value<'a>(
    args: &'a [String],
    index: &mut usize,
    flag: &str,
) -> std::result::Result<&'a str, String> {
    *index += 1;
    args.get(*index)
        .map(String::as_str)
        .ok_or_else(|| format!("argument {flag}: expected one argument"))
}

fn parse_u64(value: &str, flag: &str) -> std::result::Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("argument {flag}: invalid integer value: '{value}'"))
}

fn parse_positive_usize(value: &str, label: &str) -> std::result::Result<usize, String> {
    value
        .parse::<usize>()
        .ok()
        .filter(|parsed| *parsed > 0)
        .ok_or_else(|| format!("{label}: invalid positive integer value: '{value}'"))
}

/// Positive integer environment variable with a fallback.
fn env_var_u64(name: &str, default: u64) -> u64 {
    env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

fn program_name() -> String {
    env::args()
        .next()
        .map(|arg| {
            std::path::Path::new(&arg)
                .file_name()
                .map_or_else(|| arg.clone(), |name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

fn usage(program: &str) -> String {
    format!(
        "usage: {program} [OPTIONS] [TARGET]\n\n\
         Builds a CSV of early Bitcoin coinbase outputs that are still unspent,\n\
         using a Blockstream Esplora API.\n\n\
         positional arguments:\n  \
         TARGET                 number of unspent rewards to find (default: 100)\n\n\
         options:\n  \
         -h, --help             show this help message and exit\n  \
         -o, --output PATH      CSV output path\n                         \
         (default: {DEFAULT_OUTPUT})\n  \
         --start-height N       first block height to scan (default: {DEFAULT_START_HEIGHT})\n  \
         --max-height N         last block height to scan (default: {DEFAULT_MAX_HEIGHT})\n  \
         --delay-ms N           delay between API calls in milliseconds\n                         \
         (default: {DEFAULT_DELAY_MS})\n  \
         --api URL              Esplora API root; a comma-separated list uses\n                         \
         its first entry (default: $BTCX_API_URL or {DEFAULT_API})\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().copied().map(String::from).collect()
    }

    #[test]
    fn defaults_match_the_documented_values() {
        let parsed = parse_args("tool", &[]).expect("parses").expect("not help");

        assert_eq!(parsed.target, 100);
        assert_eq!(parsed.output, PathBuf::from(DEFAULT_OUTPUT));
        assert_eq!(parsed.start_height, DEFAULT_START_HEIGHT);
        assert_eq!(parsed.max_height, DEFAULT_MAX_HEIGHT);
        assert_eq!(parsed.delay_ms, DEFAULT_DELAY_MS);
        assert!(parsed.api.is_none());
    }

    #[test]
    fn accepts_a_positional_target_and_an_alternate_output() {
        let parsed = parse_args("tool", &args(&["250", "--output", "early_unspent_btc.csv"]))
            .expect("parses")
            .expect("not help");

        assert_eq!(parsed.target, 250);
        assert_eq!(parsed.output, PathBuf::from("early_unspent_btc.csv"));
    }

    #[test]
    fn accepts_equals_style_flags() {
        let parsed = parse_args(
            "tool",
            &args(&["--start-height=10", "--max-height=20", "--delay-ms=0"]),
        )
        .expect("parses")
        .expect("not help");

        assert_eq!(parsed.start_height, 10);
        assert_eq!(parsed.max_height, 20);
        assert_eq!(parsed.delay_ms, 0);
    }

    #[test]
    fn rejects_unknown_flags_and_bad_targets() {
        assert!(parse_args("tool", &args(&["--nope"])).is_err());
        assert!(parse_args("tool", &args(&["0"])).is_err());
        assert!(parse_args("tool", &args(&["1", "2"])).is_err());
    }

    #[test]
    fn prints_help_without_parsing_further() {
        assert!(parse_args("tool", &args(&["--help"]))
            .expect("help is not an error")
            .is_none());
    }
}
