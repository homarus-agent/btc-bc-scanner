# BTC BC Scanner

Educational and proof-of-concept (PoC) code.

`btc-bc-scanner` walks early Bitcoin blocks through a Blockstream Esplora API
and writes a CSV of unspent coinbase outputs. It checks whether each coinbase
output (`txid:0`) is unspent and derives P2PKH addresses for P2PK outputs,
which is how early coinbase rewards are reported. Every output value is
recorded as reported by the API.

## Build

```bash
cargo build --release -p btc-bc-scanner
```

## Usage

```bash
# Find 100 rewards (the default) and write the default CSV.
./target/release/btc-bc-scanner

# Find 250 rewards.
./target/release/btc-bc-scanner 250

# Choose a custom output filename.
./target/release/btc-bc-scanner 100 --output 100-unspent-btc.csv

# Start scanning at block 5000 instead of block 1.
./target/release/btc-bc-scanner 100 --start-height 5000

# Scan blocks 1 through 1000 for at most 100 rewards.
./target/release/btc-bc-scanner 100 --start-height 1 --max-height 1000

# Scan blocks 299 through 400 for at most 101 rewards.
./target/release/btc-bc-scanner 101 --start-height 299 --max-height 400 --output 199-300-unspent-btc.csv
```

## Options

| Option | Description |
| --- | --- |
| `TARGET` | Number of unspent rewards to find (positional, default `100`). |
| `-h`, `--help` | Show the help message and exit. |
| `-o`, `--output PATH` | CSV output path (default `early_bitcoin_unspent_coinbase_rewards.csv`). |
| `--start-height N` | First block height to scan (default `1`). |
| `--max-height N` | Last block height to scan (default `60000`). |
| `--delay-ms N` | Delay after each successful API request, in milliseconds (default `250`). |
| `--api URL` | Esplora API root. If comma-separated, the first non-empty entry is used. Overrides `BTCX_API_URL` (default `https://blockstream.info/api`). |

Flags that take a value also accept the `--flag=value` form, for example
`--start-height=5000`. `--help` lists every option at runtime.

Requests are retried up to 5 times with exponential backoff before failing.

## Environment variables

| Variable | Description |
| --- | --- |
| `BTCX_API_URL` | Esplora API root, used when `--api` is not given. |
| `BTCX_HTTP_TIMEOUT` | HTTP timeout in seconds (default `30`). |

## Output

The CSV columns are `block_height`, `date_utc`, `address`, `coinbase_txid`,
`value_sats`, and `script_type`. Output CSV files and local `seeds.txt` files
are ignored by git.

## Donations

If you find this project useful, you can support its development with Bitcoin.

```
bc1q6jskxdgjevhs407gw0th2k3tkzg092hsymu72d
```

Scan or tap:

![Bitcoin donation QR code](bc1q6jskxdgjevhs407gw0th2k3tkzg092hsymu72d.png)

## Disclaimer

Educational software, provided as-is with no warranties. Use at your own risk.