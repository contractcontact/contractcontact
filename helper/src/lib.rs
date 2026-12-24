//! Adds a security contact to a Stellar contract.
//!
//! ```ignore
//! contractcontact_helper::security_contact!(
//!     contact: "mailto:security@example.org",
//!     policy: "https://example.org/security",
//!     expires: "2027-12-31",
//! );
//! ```
//!
//! A badly written contact stops the build. That matters because a mistake in a
//! deployed contract can be expensive to correct, or impossible.
#![no_std]

/// Adds the contact as SEP-46 notes. Your contract must depend on
/// `soroban-sdk`, which does the actual writing.
#[macro_export]
macro_rules! security_contact {
    (contact: $contact:tt $(, policy: $policy:tt)? $(, expires: $expires:tt)? $(,)?) => {
        const _: () = assert!(
            $crate::is_contact($contact),
            "security contact must be mailto:name@example.org or an https:// link, at most 256 characters, without spaces"
        );
        soroban_sdk::contractmeta!(key = "security_contact", val = $contact);
        $(
            const _: () = assert!($crate::is_https($policy), "security policy must be an https:// link");
            soroban_sdk::contractmeta!(key = "security_policy", val = $policy);
        )?
        $(
            const _: () = assert!($crate::is_date($expires), "security expiry must be a real date like 2027-12-31");
            soroban_sdk::contractmeta!(key = "security_expires", val = $expires);
        )?
    };
}

const MAX_LEN: usize = 256;

/// These checks run while the contract is being compiled, so they use only what
/// `const fn` allows. A test compares them with the reader's checks.
pub const fn is_contact(s: &str) -> bool {
    let b = s.as_bytes();
    if !starts_with(b, b"mailto:") {
        return is_https(s);
    }
    let mut i = 7;
    while i < b.len() && b[i] != b'@' {
        if matches!(b[i], b'?' | b'&' | b',' | b'%') {
            return false;
        }
        i += 1;
    }
    i > 7 && i < b.len() && visible(b) && is_host(b, i + 1, b.len())
}

pub const fn is_https(s: &str) -> bool {
    let b = s.as_bytes();
    if !starts_with(b, b"https://") || !visible(b) {
        return false;
    }
    let mut end = 8;
    while end < b.len() && !matches!(b[end], b'/' | b'?' | b'#') {
        end += 1;
    }
    is_host(b, 8, end)
}

pub const fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let (year, month, day) = (number(b, 0, 4), number(b, 5, 7), number(b, 8, 10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    // A character that is not a digit makes number() far too large.
    year <= 9999 && day >= 1 && day <= days
}

const fn number(b: &[u8], mut i: usize, end: usize) -> u32 {
    let mut n = 0;
    while i < end {
        if !b[i].is_ascii_digit() {
            return 1_000_000;
        }
        n = n * 10 + (b[i] - b'0') as u32;
        i += 1;
    }
    n
}

const fn starts_with(b: &[u8], prefix: &[u8]) -> bool {
    let mut i = 0;
    while i < prefix.len() {
        if i >= b.len() || b[i] != prefix[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn visible(b: &[u8]) -> bool {
    let mut i = 0;
    while i < b.len() {
        if !b[i].is_ascii_graphic() {
            return false;
        }
        i += 1;
    }
    b.len() <= MAX_LEN
}

const fn is_host(b: &[u8], start: usize, end: usize) -> bool {
    let (mut i, mut label, mut dots) = (start, start, 0);
    while i <= end {
        if i == end || b[i] == b'.' {
            if i == label || b[label] == b'-' || b[i - 1] == b'-' {
                return false;
            }
            label = i + 1;
            dots += (i < end) as usize;
        } else if !(b[i].is_ascii_alphanumeric() || b[i] == b'-') {
            return false;
        }
        i += 1;
    }
    dots > 0
}
