### BTC BC Scanner

`btc-bc-scanner` walks early blocks through an Esplora API and writes a CSV
of unspent coinbase outputs. Every value is kept; the `value_sats` column holds
the amount the API reports for each output. It derives P2PKH addresses for P2PK
outputs, which is how early coinbase rewards are reported.

Build it:

```bash
cargo build --release -p btc-bc-scanner
```

Run it:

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

#### Options

| Option | Description |
| --- | --- |
| `TARGET` | Number of unspent rewards to find (positional, default `100`). |
| `-h`, `--help` | Show the help message and exit. |
| `-o`, `--output PATH` | CSV output path (default `early_bitcoin_unspent_coinbase_rewards.csv`). |
| `--start-height N` | First block height to scan (default `1`). Use this to start at a specific block. |
| `--max-height N` | Last block height to scan (default `60000`). |
| `--delay-ms N` | Delay between API calls in milliseconds (default `250`). |
| `--api URL` | Esplora API root. A comma-separated list uses its first entry. Overrides `BTCX_API_URL` (default `https://blockstream.info/api`). |

Flags that take a value also accept the `--flag=value` form, for example
`--start-height=5000`.

#### Environment variables

| Variable | Description |
| --- | --- |
| `BTCX_API_URL` | Esplora API root, used when `--api` is not given. |
| `BTCX_HTTP_TIMEOUT` | HTTP timeout in seconds (default `30`). |

`--help` lists every option at runtime.
