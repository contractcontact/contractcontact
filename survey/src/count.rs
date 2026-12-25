//! Puts the parts together and counts.

use crate::bucket::Runs;
use crate::part::{parse, Code, Line, END};
use contractcontact::{Date, Status};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::BufRead;

/// A note is named in the result only if this many different codes have it. A
/// rarer one could point at a single project.
pub const COMMON: usize = 10;

#[derive(Default)]
pub struct State {
    codes: HashMap<[u8; 32], Option<Code>>,
    contracts: HashMap<[u8; 32], Option<Runs>>,
}

impl State {
    /// Adds a part. They must come newest first: the first one that mentions
    /// an entry is right about it, and older ones are out of date.
    pub fn add(&mut self, part: impl BufRead) -> Result<(), String> {
        let mut complete = false;
        for line in part.lines() {
            let line = line.map_err(|e| e.to_string())?;
            if complete {
                return Err("there is text after the end".into());
            }
            if line == END {
                complete = true;
                continue;
            }
            match parse(&line).ok_or("a line cannot be understood")? {
                Line::Code(hash, code) => {
                    self.codes.entry(hash).or_insert(code);
                }
                Line::Contract(id, runs) => {
                    self.contracts.entry(id).or_insert(runs);
                }
            }
        }
        if complete {
            Ok(())
        } else {
            Err("it is not complete".into())
        }
    }

    pub fn count(&self, today: Date) -> Totals {
        let mut t = Totals::default();
        let mut keys: BTreeMap<&str, usize> = BTreeMap::new();
        for code in self.codes.values().flatten() {
            t.codes += 1;
            match status(code, today) {
                None => t.unreadable += 1,
                Some(Status::Found) => t.found += 1,
                Some(Status::Missing) => t.missing += 1,
                Some(Status::Expired) => t.expired += 1,
                Some(Status::Invalid) => t.invalid += 1,
            }
            let has = |test: fn(&str) -> bool| usize::from(code.keys.iter().any(|k| test(k)));
            t.other_contact += has(|k| {
                let k = k.to_ascii_lowercase();
                !k.starts_with("security_") && (k.contains("contact") || k.contains("email"))
            });
            t.source_repo += has(|k| k == "source_repo");
            t.home_domain += has(|k| k == "home_domain");
            for key in &code.keys {
                *keys.entry(key).or_default() += 1;
            }
        }
        let mut used = HashSet::new();
        for runs in self.contracts.values().flatten() {
            t.contracts += 1;
            match runs {
                Runs::Asset => t.asset += 1,
                Runs::Borrowed => t.borrowed += 1,
                Runs::Code(hash) => match self.codes.get(hash) {
                    Some(Some(code)) => {
                        used.insert(hash);
                        if status(code, today) == Some(Status::Found) {
                            t.contracts_with_contact += 1;
                        }
                    }
                    _ => t.code_archived += 1,
                },
            }
        }
        t.codes_in_use = used.len();
        t.common_notes = keys
            .into_iter()
            .filter(|(key, n)| *n >= COMMON && *key != "(other)")
            .map(|(key, n)| (key.to_string(), n))
            .collect();
        t.common_notes
            .sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        t
    }
}

/// A part may be older than today, so a contact can have expired since.
fn status(code: &Code, today: Date) -> Option<Status> {
    match (code.status, code.expires) {
        (Some(Status::Found), Some(last)) if last < today => Some(Status::Expired),
        (status, _) => status,
    }
}

/// Only numbers and the names of common notes. There is no field for a
/// contract, so that none can be shown by mistake.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub contracts: usize,
    pub asset: usize,
    pub borrowed: usize,
    pub code_archived: usize,
    pub contracts_with_contact: usize,
    pub codes: usize,
    pub codes_in_use: usize,
    pub found: usize,
    pub missing: usize,
    pub expired: usize,
    pub invalid: usize,
    pub unreadable: usize,
    pub other_contact: usize,
    pub source_repo: usize,
    pub home_domain: usize,
    pub common_notes: Vec<(String, usize)>,
}

impl Totals {
    pub fn json(&self, ledger: u32, date: Date) -> String {
        let notes: Vec<String> = self
            .common_notes
            .iter()
            .map(|(key, n)| format!("    {{ \"note\": \"{key}\", \"codes\": {n} }}"))
            .collect();
        let notes = if notes.is_empty() {
            "[]".to_string()
        } else {
            format!("[\n{}\n  ]", notes.join(",\n"))
        };
        format!(
            r#"{{
  "network": "mainnet",
  "ledger": {ledger},
  "date": "{date}",
  "codes": {{
    "total": {},
    "in_use": {},
    "found": {},
    "missing": {},
    "expired": {},
    "invalid": {},
    "unreadable": {}
  }},
  "contracts": {{
    "total": {},
    "with_contact": {},
    "asset": {},
    "borrowed_code": {},
    "archived_code": {}
  }},
  "other_notes": {{
    "another_contact": {},
    "source_repo": {},
    "home_domain": {}
  }},
  "common_notes": {notes}
}}
"#,
            self.codes,
            self.codes_in_use,
            self.found,
            self.missing,
            self.expired,
            self.invalid,
            self.unreadable,
            self.contracts,
            self.contracts_with_contact,
            self.asset,
            self.borrowed,
            self.code_archived,
            self.other_contact,
            self.source_repo,
            self.home_domain,
        )
    }
}
