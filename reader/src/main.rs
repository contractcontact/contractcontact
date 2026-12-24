use contractcontact::{read, Date, Reading, Status};
use std::process::ExitCode;

const USAGE: &str =
    "contractcontact shows who to contact about a security problem in a Stellar contract.

Usage:
  contractcontact <contract.wasm>   read a contract file
  contractcontact --sample          read a small saved contract

To read a contract that is live, download it first:
  stellar contract fetch --id <CONTRACT> --network mainnet --out-file contract.wasm

Exit codes:
  0  a valid contact was found
  1  the contact is missing, expired or invalid
  2  wrong usage, or the file could not be read
";

/// Larger than any contract the network accepts.
const MAX_FILE: u64 = 10 << 20;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let wasm = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--sample"] => include_bytes!("../../testdata/found.wasm").to_vec(),
        [path] if !path.starts_with('-') => match load(path) {
            Ok(wasm) => wasm,
            Err(e) => {
                eprintln!("{path}: {e}");
                return ExitCode::from(2);
            }
        },
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let reading = read(&wasm, Date::today());
    print!("{}", text(&reading));
    ExitCode::from(u8::from(reading.status != Status::Found))
}

fn load(path: &str) -> std::io::Result<Vec<u8>> {
    if std::fs::metadata(path)?.len() > MAX_FILE {
        return Err(std::io::Error::other("the file is larger than 10 MB"));
    }
    std::fs::read(path)
}

fn text(r: &Reading) -> String {
    let mut out = format!("{}\n", r.status.as_str());
    let mut line = |name: &str, value: Option<String>| {
        if let Some(value) = value {
            out += &format!("  {name:<8} {value}\n");
        }
    };
    line("contact", r.contact.clone());
    line("policy", r.policy.clone());
    line("expires", r.expires.map(|d| d.to_string()));
    line("problem", r.problem.clone());
    out += match r.status {
        Status::Missing => "  The author of this contract did not leave a contact.\n",
        Status::Invalid => "",
        Status::Found | Status::Expired => {
            "  This is what the author claims. It does not prove who they are.\n"
        }
    };
    out
}
