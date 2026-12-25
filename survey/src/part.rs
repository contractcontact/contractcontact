//! What one bucket says, as a small text file. A bucket never changes, so its
//! part can be kept: a survey that was stopped goes on where it was, and the
//! next one reads only the buckets that are new.

use crate::bucket::{Entry, Runs};
use contractcontact::{notes, read, Date, Status};

/// The last line. A part without it was cut off and is refused.
pub const END: &str = "end";

/// What is worth keeping about one piece of code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    /// Nothing if the notes in the code could not be read at all.
    pub status: Option<Status>,
    pub expires: Option<Date>,
    /// The names of all notes, sorted, each one once.
    pub keys: Vec<String>,
}

pub fn look(wasm: &[u8], today: Date) -> Code {
    let Ok(notes) = notes(wasm) else {
        return Code {
            status: None,
            expires: None,
            keys: Vec::new(),
        };
    };
    let reading = read(wasm, today);
    let mut keys: Vec<String> = notes.iter().map(|(key, _)| plain(key)).collect();
    keys.sort();
    keys.dedup();
    Code {
        status: Some(reading.status),
        expires: reading.expires,
        keys,
    }
}

/// Anybody can write anything into a note, so only simple names are kept.
fn plain(key: &[u8]) -> String {
    let ok = !key.is_empty()
        && key.len() <= 32
        && key
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(b));
    if ok {
        String::from_utf8_lossy(key).into_owned()
    } else {
        "(other)".to_string()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Code([u8; 32], Option<Code>),
    Contract([u8; 32], Option<Runs>),
}

pub fn write(entry: Entry, today: Date) -> String {
    match entry {
        Entry::Code(hash, None) => format!("code {} deleted\n", hex(&hash)),
        Entry::Code(hash, Some(wasm)) => {
            let code = look(&wasm, today);
            let status = code.status.map_or("unreadable", Status::as_str);
            let expires = code.expires.map_or("-".to_string(), |d| d.to_string());
            let keys = code.keys.join(",");
            format!("code {} {status} {expires} {keys}\n", hex(&hash))
        }
        Entry::Contract(id, runs) => {
            let runs = match runs {
                None => "deleted".to_string(),
                Some(Runs::Asset) => "asset".to_string(),
                Some(Runs::Borrowed) => "borrowed".to_string(),
                Some(Runs::Code(hash)) => hex(&hash),
            };
            format!("contract {} {runs}\n", hex(&id))
        }
    }
}

pub fn parse(line: &str) -> Option<Line> {
    let words: Vec<&str> = line.split(' ').collect();
    Some(match words[..] {
        ["code", hash, "deleted"] => Line::Code(unhex(hash)?, None),
        ["code", hash, status, expires, keys] => {
            let status = match status {
                "unreadable" => None,
                "found" => Some(Status::Found),
                "missing" => Some(Status::Missing),
                "expired" => Some(Status::Expired),
                "invalid" => Some(Status::Invalid),
                _ => return None,
            };
            let expires = match expires {
                "-" => None,
                date => Some(Date::parse(date)?),
            };
            let keys = keys.split(',').filter(|k| !k.is_empty());
            Line::Code(
                unhex(hash)?,
                Some(Code {
                    status,
                    expires,
                    keys: keys.map(str::to_string).collect(),
                }),
            )
        }
        ["contract", id, runs] => {
            let runs = match runs {
                "deleted" => None,
                "asset" => Some(Runs::Asset),
                "borrowed" => Some(Runs::Borrowed),
                hash => Some(Runs::Code(unhex(hash)?)),
            };
            Line::Contract(unhex(id)?, runs)
        }
        _ => return None,
    })
}

fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}
