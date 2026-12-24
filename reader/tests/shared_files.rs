//! Every file in testdata/ must give the answer in expected.json. Readers in
//! other languages run the same files, so that all of them agree.

use contractcontact::{read, Date, Status};
use std::{collections::BTreeSet, fs, path::Path};

/// Reads the simple JSON that testdata/make.py writes: for each file, one flat
/// object of texts. This avoids a dependency only for tests.
fn expected(json: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for line in json.lines() {
        let words: Vec<&str> = line.split('"').collect();
        match words[..] {
            [_, name, ": {"] => out.push((name.to_string(), Vec::new())),
            [_, key, ": ", value, _] => out
                .last_mut()
                .unwrap()
                .1
                .push((key.to_string(), value.to_string())),
            _ => {}
        }
    }
    out
}

#[test]
fn every_shared_file_gives_the_expected_answer() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata");
    let cases = expected(&fs::read_to_string(dir.join("expected.json")).unwrap());
    let today = Date::new(2026, 12, 24).unwrap();

    let named: BTreeSet<_> = cases.iter().map(|(name, _)| name.clone()).collect();
    let present: BTreeSet<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".wasm"))
        .collect();
    assert_eq!(named, present, "expected.json and the files do not match");

    for (name, fields) in cases {
        let got = read(&fs::read(dir.join(&name)).unwrap(), today);
        let field = |key: &str| {
            fields
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(
            Some(got.status.as_str().to_string()),
            field("status"),
            "{name}: {got:?}"
        );
        assert_eq!(got.contact, field("contact"), "{name}");
        assert_eq!(got.policy, field("policy"), "{name}");
        assert_eq!(
            got.expires.map(|d| d.to_string()),
            field("expires"),
            "{name}"
        );
        assert_eq!(
            got.problem.is_some(),
            got.status == Status::Invalid,
            "{name}"
        );
    }
}

#[test]
fn damaged_files_never_crash() {
    let good = include_bytes!("../../testdata/found.wasm");
    let today = Date::new(2026, 12, 24).unwrap();
    for i in 0..good.len() {
        read(&good[..i], today);
        for flip in [0x01, 0x80, 0xff] {
            let mut bad = good.to_vec();
            bad[i] ^= flip;
            read(&bad, today);
        }
    }
}
