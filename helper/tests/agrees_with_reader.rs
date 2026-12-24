//! The helper checks a contact while a contract is being built, and the reader
//! checks it again later. If they disagreed, a contract could build without a
//! warning and then show "invalid" to everybody.

use contractcontact::{read, Date, Status};
use contractcontact_helper::{is_contact, is_date, is_https};

fn wasm(notes: &[(&str, &str)]) -> Vec<u8> {
    let mut content = Vec::new();
    for (key, value) in notes {
        content.extend([0; 4]);
        for s in [key, value] {
            content.extend((s.len() as u32).to_be_bytes());
            content.extend(s.as_bytes());
            content.extend(vec![0; (4 - s.len() % 4) % 4]);
        }
    }
    let mut body = vec![14];
    body.extend(b"contractmetav0");
    body.extend(content);
    let mut out = b"\0asm\x01\0\0\0\0".to_vec();
    out.extend([(body.len() & 0x7f) as u8 | 0x80, (body.len() >> 7) as u8]);
    out.extend(body);
    out
}

fn reader_accepts(notes: &[(&str, &str)]) -> bool {
    let day = Date::new(2020, 1, 1).unwrap();
    matches!(
        read(&wasm(notes), day).status,
        Status::Found | Status::Expired
    )
}

#[test]
fn contacts_and_links() {
    let long = format!("https://example.org/{}", "a".repeat(236));
    let too_long = format!("{long}a");
    for s in [
        "mailto:security@example.org",
        "mailto:a@b.c",
        "mailto:@example.org",
        "mailto:a@",
        "mailto:a@example",
        "mailto:a@b@example.org",
        "mailto:a?b@example.org",
        "mailto:a b@example.org",
        "mailto:",
        "security@example.org",
        "https://example.org",
        "https://example.org/a?b#c",
        "https://example.org?x",
        "https://",
        "https://example",
        "https://example.org:443",
        "https://a@example.org",
        "https://-a.org",
        "https://a-.org",
        "https://a..org",
        "https://example.org.",
        "http://example.org",
        "javascript:alert(1)",
        "https://exämple.org",
        "",
        &long,
        &too_long,
    ] {
        assert_eq!(
            is_contact(s),
            reader_accepts(&[("security_contact", s)]),
            "contact {s:?}"
        );
        let with_policy = [
            ("security_contact", "https://example.org"),
            ("security_policy", s),
        ];
        assert_eq!(is_https(s), reader_accepts(&with_policy), "policy {s:?}");
    }
    assert!(
        is_contact("mailto:security@example.org") && is_contact(&long) && !is_contact(&too_long)
    );
}

#[test]
fn dates() {
    for s in [
        "2027-12-31",
        "2028-02-29",
        "2027-02-29",
        "2027-04-31",
        "2027-13-01",
        "2027-00-01",
        "2027-01-00",
        "2027/01/01",
        "20x7-01-01",
        "2027-1-1",
        "",
    ] {
        assert_eq!(is_date(s), Date::parse(s).is_some(), "{s:?}");
    }
}
