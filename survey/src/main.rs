//! Counts how many contracts on Stellar carry a security contact.

mod bucket;
mod count;
mod part;

use contractcontact::Date;
use std::io::{BufReader, BufWriter, Write};
use std::process::ExitCode;

const USAGE: &str = "survey counts how many contracts carry a security contact.
Use survey/run.sh, which downloads the state of the network and runs both steps.

  survey scan < BUCKET > PART
      reads one uncompressed bucket and writes down what matters

  survey total --ledger N --date YYYY-MM-DD PART...
      counts, and prints totals only. The parts must be given newest first
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["scan"] => scan(),
        ["total", "--ledger", ledger, "--date", date, ref parts @ ..] if !parts.is_empty() => {
            match (ledger.parse(), Date::parse(date)) {
                (Ok(ledger), Some(date)) => total(ledger, date, parts),
                _ => Err("the ledger or the date is wrong".to_string()),
            }
        }
        _ => {
            eprint!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn scan() -> Result<(), String> {
    let today = Date::today();
    let input = BufReader::with_capacity(1 << 20, std::io::stdin().lock());
    let mut output = BufWriter::new(std::io::stdout().lock());
    let mut put = |text: &str| output.write_all(text.as_bytes()).map_err(|e| e.to_string());
    bucket::read(input, |entry| put(&part::write(entry, today)))?;
    put(&format!("{}\n", part::END))?;
    output.flush().map_err(|e| e.to_string())
}

fn total(ledger: u32, date: Date, parts: &[&str]) -> Result<(), String> {
    let mut state = count::State::default();
    for path in parts {
        let file = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
        state
            .add(BufReader::new(file))
            .map_err(|e| format!("{path}: {e}"))?;
    }
    print!("{}", state.count(date).json(ledger, date));
    Ok(())
}

#[cfg(test)]
mod tests;
