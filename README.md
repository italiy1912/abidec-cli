# abidec-cli

`abidec-cli` is a small command-line decoder for static ABI return data. It reads one or more 32-byte words and prints each value as a readable type.

## Quick start

```sh
git clone https://github.com/italiy1912/abidec-cli
cd abidec-cli
cargo run -- uint256 0x000000000000000000000000000000000000000000000000000000000000002a
```

```text
uint256 = 42
```

## Arguments and flags

| Item | Meaning |
| --- | --- |
| `<types>` | Comma-separated list: `uint256`, `address`, `bool`, `bytes32`. |
| `<hex-data>` | Return data with or without a `0x` prefix. |
| `-h`, `--help` | Print usage and exit with code 0. |
| no arguments | Print usage and exit with code 2. |

The decoder does not read environment variables or config files. Every run is a direct conversion from the two arguments.

## Supported types

- `uint256` and `uint`: unsigned 256-bit integer, printed in decimal.
- `address`: 20-byte address, printed as lowercase `0x` hex.
- `bool`: one word that must be exactly zero or one.
- `bytes32`: 32 raw bytes, printed as lowercase `0x` hex.

Dynamic types such as `string`, `bytes`, and arrays are not supported because they need offset and length handling.

## Sample input and output

```sh
cargo run -- uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a0000000000000000000000001111111111111111111111111111111111111111
```

```text
uint256 = 42
address = 0x1111111111111111111111111111111111111111
```

## How decoding works

The hex string is split into 32-byte words. Each word is matched with the type in the same position. An address must have zeroes in its first 12 bytes, and a bool must have zeroes in its first 31 bytes with a final byte of `0` or `1`.

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Decoding succeeded, or help was requested. |
| `1` | Input could not be decoded. |
| `2` | The command line was incomplete or malformed. |

## Tests

```sh
cargo test
```
