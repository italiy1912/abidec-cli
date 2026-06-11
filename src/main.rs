mod abi;

use abi::{decode_static, parse_types, DecodeError, Value};
use std::env;
use std::process::ExitCode;

const USAGE: &str = "
abidec - decode static ABI return data

Usage:
  abidec <types> <hex-data>
  abidec --help

Types:
  uint256, address, bool, bytes32

Example:
  abidec uint256 0x000000000000000000000000000000000000000000000000000000000000002a
";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    if args[0] == "-h" || args[0] == "--help" {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        eprintln!("expected <types> and <hex-data>\n{USAGE}");
        return ExitCode::from(2);
    }
    match run(&args[0], &args[1]) {
        Ok(rows) => {
            for (name, value) in rows {
                println!("{name} = {value}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn run(types: &str, data: &str) -> Result<Vec<(&'static str, Value)>, DecodeError> {
    let parsed = parse_types(types)?;
    let values = decode_static(&parsed, data)?;
    Ok(parsed.iter().map(|kind| kind.name()).zip(values).collect())
}
