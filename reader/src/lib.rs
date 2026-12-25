//! Reads the security contact that a Stellar contract carries.
//!
//! ```
//! use contractcontact::{read, Date, Status};
//!
//! let wasm = include_bytes!("../../testdata/found.wasm");
//! let result = read(wasm, Date::new(2026, 12, 24).unwrap());
//! assert_eq!(result.status, Status::Found);
//! assert_eq!(result.contact.as_deref(), Some("mailto:security@example.org"));
//! ```

mod date;
mod meta;
mod wasm;

pub use date::Date;
pub use meta::Note;

/// The keys defined by the draft in `standard/README.md`.
pub const CONTACT: &str = "security_contact";
pub const POLICY: &str = "security_policy";
pub const EXPIRES: &str = "security_expires";

/// The longest value that the draft allows, in bytes.
pub const MAX_LEN: usize = 256;

/// What was found. "Missing" and "invalid" are different on purpose: the first
/// means that the author said nothing, the second that they made a mistake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Found,
    Missing,
    Expired,
    Invalid,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Found => "found",
            Status::Missing => "missing",
            Status::Expired => "expired",
            Status::Invalid => "invalid",
        }
    }
}

/// The answer for one contract. Everything in it is a claim by the author of
/// the contract. It proves nothing about who they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub status: Status,
    /// Set when the status is `Found` or `Expired`.
    pub contact: Option<String>,
    pub policy: Option<String>,
    pub expires: Option<Date>,
    /// Says what is wrong when the status is `Invalid`.
    pub problem: Option<String>,
}

impl Reading {
    fn empty(status: Status) -> Self {
        Reading {
            status,
            contact: None,
            policy: None,
            expires: None,
            problem: None,
        }
    }

    fn invalid(problem: impl Into<String>) -> Self {
        Reading {
            problem: Some(problem.into()),
            ..Reading::empty(Status::Invalid)
        }
    }
}

/// All SEP-46 notes in a contract file, as they are. Nothing in them is checked.
pub fn notes(wasm: &[u8]) -> Result<Vec<Note>, String> {
    wasm::meta_section(wasm).and_then(|section| meta::entries(&section))
}

/// Reads the contact from a contract file. `today` is passed in so that the
/// answer does not depend on when a test runs.
pub fn read(wasm: &[u8], today: Date) -> Reading {
    let entries = match notes(wasm) {
        Ok(entries) => entries,
        Err(problem) => return Reading::invalid(problem),
    };

    // Two values for one key would let a contract show one contact to a person
    // and another to a tool, so neither is believed.
    let one = |key: &str| -> Result<Option<&str>, String> {
        let mut values = entries
            .iter()
            .filter(|(k, _)| k == key.as_bytes())
            .map(|(_, v)| v);
        let first = values.next();
        if values.next().is_some() {
            return Err(format!("{key} appears more than once"));
        }
        first.map(|v| clean(key, v)).transpose()
    };

    let parts = || -> Result<Reading, String> {
        let (contact, policy, expires) = (one(CONTACT)?, one(POLICY)?, one(EXPIRES)?);
        let Some(contact) = contact else {
            if policy.is_some() || expires.is_some() {
                return Err(format!(
                    "{CONTACT} is missing, but other security keys are present"
                ));
            }
            return Ok(Reading::empty(Status::Missing));
        };
        check_contact(contact)?;
        if let Some(policy) = policy {
            check_https(policy).map_err(|e| format!("{POLICY} {e}"))?;
        }
        let expires = expires
            .map(|e| Date::parse(e).ok_or(format!("{EXPIRES} must be a real date like 2027-12-31")))
            .transpose()?;
        Ok(Reading {
            // The last day still counts.
            status: if expires.is_some_and(|e| e < today) {
                Status::Expired
            } else {
                Status::Found
            },
            contact: Some(contact.to_string()),
            policy: policy.map(str::to_string),
            expires,
            problem: None,
        })
    };
    parts().unwrap_or_else(Reading::invalid)
}

/// Accepts only plain, visible ASCII. Anything else could hide or reorder text
/// when a wallet or a terminal shows it.
fn clean<'a>(key: &str, value: &'a [u8]) -> Result<&'a str, String> {
    if value.len() > MAX_LEN {
        return Err(format!("{key} is longer than {MAX_LEN} bytes"));
    }
    if !value.iter().all(u8::is_ascii_graphic) {
        return Err(format!(
            "{key} may contain only visible ASCII characters and no spaces"
        ));
    }
    std::str::from_utf8(value).map_err(|_| format!("{key} is not text"))
}

fn check_contact(value: &str) -> Result<(), String> {
    if let Some(address) = value.strip_prefix("mailto:") {
        let ok = address.split_once('@').is_some_and(|(name, domain)| {
            !name.is_empty() && is_host(domain) && !name.contains(['?', '&', ',', '%'])
        });
        return if ok {
            Ok(())
        } else {
            Err(format!("{CONTACT} is not a valid mail address"))
        };
    }
    check_https(value).map_err(|_| format!("{CONTACT} must start with mailto: or https://"))
}

fn check_https(value: &str) -> Result<(), String> {
    let host = value
        .strip_prefix("https://")
        .map(|rest| rest.split(['/', '?', '#']).next().unwrap_or(""));
    match host {
        Some(host) if is_host(host) => Ok(()),
        _ => Err("must be an https:// link".to_string()),
    }
}

/// A plain host name with a dot. This refuses `user@host` and ports, which can
/// make a link look as if it goes somewhere else.
fn is_host(host: &str) -> bool {
    host.contains('.')
        && host.split('.').all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}
