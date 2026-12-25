use crate::bucket::{read, Entry, Runs};
use crate::count::{State, Totals, COMMON};
use crate::part::{parse, write, Line, END};
use contractcontact::{Date, Status};

const FOUND: &[u8] = include_bytes!("../../testdata/found.wasm");

fn today() -> Date {
    Date::new(2026, 12, 25).unwrap()
}

/// Builds entries as the network writes them.
struct Bucket(Vec<u8>);

impl Bucket {
    fn new() -> Self {
        // The description that comes first: kind, version, no extension.
        Bucket(Vec::new()).record(&[&int(-1), &int(30), &int(0)])
    }

    fn record(mut self, parts: &[&[u8]]) -> Self {
        let body = parts.concat();
        self.0
            .extend((body.len() as u32 | 0x8000_0000).to_be_bytes());
        self.0.extend(body);
        self
    }

    fn code(self, id: u8, wasm: &[u8]) -> Self {
        let zeros = vec![0; (4 - wasm.len() % 4) % 4];
        // Live, changed in ledger 9, code, version 1 with its costs.
        self.record(&[
            &[int(0), int(9), int(7), int(1), int(0), int(0)].concat(),
            &[7; 40],
            &[id; 32],
            &int(wasm.len() as i32),
            wasm,
            &zeros,
            &int(0),
        ])
    }

    fn contract(self, id: u8, runs: &[&[u8]]) -> Self {
        let head = [int(2), int(9), int(6), int(0), int(1)].concat();
        let key = [int(20), int(1), int(19)].concat();
        // After the code comes the contract's own storage, which is skipped.
        self.record(&[&head, &[id; 32], &key, &runs.concat(), &[1; 24]])
    }

    fn deleted_contract(self, id: u8) -> Self {
        let head = [int(1), int(6), int(1)].concat();
        self.record(&[&head, &[id; 32], &int(20), &int(1)])
    }

    fn part(&self) -> String {
        let mut out = String::new();
        read(&self.0[..], |e| {
            out += &write(e, today());
            Ok(())
        })
        .unwrap();
        out + END + "\n"
    }
}

fn int(n: i32) -> Vec<u8> {
    n.to_be_bytes().to_vec()
}

fn note(key: &str, value: &str) -> Vec<u8> {
    let string = |s: &str| {
        let mut out = int(s.len() as i32);
        out.extend(s.as_bytes());
        out.resize(out.len().next_multiple_of(4), 0);
        out
    };
    let name = b"\x0econtractmetav0".to_vec();
    let section = [name, int(0), string(key), string(value)].concat();
    let len = u8::try_from(section.len()).unwrap();
    assert!(len < 128);
    [b"\0asm\x01\0\0\0\0".to_vec(), vec![len], section].concat()
}

fn count(newest_first: &[Bucket]) -> Totals {
    let mut state = State::default();
    for b in newest_first {
        state.add(b.part().as_bytes()).unwrap();
    }
    state.count(today())
}

#[test]
fn contracts_and_codes_are_counted_apart() {
    let t = count(&[Bucket::new()
        .code(1, FOUND)
        .code(2, &note("rsver", "1.90.0"))
        .code(3, b"not a contract")
        .contract(10, &[&int(0), &[1; 32]])
        .contract(11, &[&int(0), &[1; 32]])
        .contract(12, &[&int(0), &[2; 32]])
        .contract(13, &[&int(0), &[99; 32]])
        .contract(14, &[&int(1)])
        .contract(15, &[&int(2), &int(1), &[5; 32]])]);
    assert_eq!((t.codes, t.codes_in_use), (3, 2));
    assert_eq!((t.found, t.missing, t.unreadable), (1, 1, 1));
    // Two contracts with one code: the code counts once, the contracts twice.
    assert_eq!((t.contracts, t.contracts_with_contact), (6, 2));
    assert_eq!((t.asset, t.borrowed, t.code_archived), (1, 1, 1));
}

#[test]
fn the_newest_bucket_is_right() {
    let new = Bucket::new()
        .deleted_contract(10)
        .contract(11, &[&int(0), &[1; 32]]);
    let old = Bucket::new()
        .code(1, FOUND)
        .contract(10, &[&int(0), &[1; 32]])
        .contract(11, &[&int(1)]);
    let t = count(&[new, old]);
    assert_eq!((t.contracts, t.asset, t.contracts_with_contact), (1, 0, 1));
}

#[test]
fn everything_else_in_a_bucket_is_skipped() {
    let account = [int(0), int(9), int(0)].concat();
    let balance = [int(0), int(9), int(6), int(0), int(1)].concat();
    let b = Bucket::new()
        .record(&[&account, &[3; 80]])
        // Data of a contract that is not the contract itself.
        .record(&[&balance, &[8; 32], &int(16), &[0; 40]])
        // The same, but it belongs to an account.
        .record(&[
            &int(0),
            &int(9),
            &int(6),
            &int(0),
            &int(0),
            &int(0),
            &[8; 32],
        ]);
    assert_eq!(count(&[b]), Totals::default());
}

#[test]
fn an_unknown_layout_stops_the_survey() {
    let code = |ending: &[u8]| {
        let head = [int(0), int(9), int(7), int(0)].concat();
        Bucket::new().record(&[&head, &[1; 32], &int(4), b"\0asm", ending])
    };
    assert!(read(&code(&int(0)).0[..], |_| Ok(())).is_ok());
    let cut = Bucket::new().code(1, FOUND).0;
    for (name, bytes) in [
        ("new kind of entry", Bucket::new().record(&[&int(5)]).0),
        (
            "new type of data",
            Bucket::new().record(&[&int(0), &int(9), &int(10)]).0,
        ),
        ("new kind of code", Bucket::new().contract(1, &[&int(3)]).0),
        (
            "new version of code",
            Bucket::new()
                .record(&[&int(0), &int(9), &int(7), &int(2)])
                .0,
        ),
        (
            "something after the code",
            code(&[int(0), int(0)].concat()).0,
        ),
        ("nothing after the code", code(&[]).0),
        ("cut off in an entry", cut[..cut.len() - 1].to_vec()),
        ("cut off in a length", vec![0x80, 0]),
        ("length without its mark", vec![0, 0, 0, 4, 0, 0, 0, 0]),
        ("huge length", vec![0xff; 4]),
    ] {
        assert!(read(&bytes[..], |_| Ok(())).is_err(), "{name}");
    }
}

#[test]
fn a_part_that_was_cut_off_is_refused() {
    let whole = Bucket::new().code(1, FOUND).contract(2, &[&int(1)]).part();
    assert!(State::default().add(whole.as_bytes()).is_ok());
    let without_end = whole.strip_suffix("end\n").unwrap();
    for bad in ["", without_end, "nonsense\nend\n", "end\nend\n"] {
        assert!(State::default().add(bad.as_bytes()).is_err(), "{bad:?}");
    }
}

#[test]
fn a_part_says_the_same_after_reading_it_back() {
    let line = write(Entry::Code([4; 32], Some(FOUND.to_vec())), today());
    let Some(Line::Code(hash, Some(code))) = parse(line.trim_end()) else {
        panic!("{line}");
    };
    assert_eq!((hash, code.status), ([4; 32], Some(Status::Found)));
    assert_eq!(code.expires, Date::new(2027, 12, 31));
    for runs in [
        None,
        Some(Runs::Asset),
        Some(Runs::Borrowed),
        Some(Runs::Code([6; 32])),
    ] {
        let line = write(Entry::Contract([5; 32], runs), today());
        assert_eq!(parse(line.trim_end()), Some(Line::Contract([5; 32], runs)));
    }
}

#[test]
fn a_kept_part_does_not_hide_that_a_contact_expired() {
    let mut state = State::default();
    state
        .add(Bucket::new().code(1, FOUND).part().as_bytes())
        .unwrap();
    let t = state.count(Date::new(2028, 1, 1).unwrap());
    assert_eq!((t.found, t.expired), (0, 1));
}

/// We publish totals and never single contracts.
#[test]
fn the_result_names_no_contract() {
    let rare = "GOOGLEBANK_CONTACT";
    let mut b = Bucket::new()
        .code(200, &note(rare, "x"))
        .code(201, &note("a b\"}", "x"))
        .contract(0xab, &[&int(0), &[200; 32]]);
    for id in 0..COMMON as u8 {
        b = b.code(id, &note("source_repo", "github:example/example"));
    }
    let t = count(&[b]);
    let json = t.json(5, today());
    assert_eq!((t.source_repo, t.other_contact), (COMMON, 1));
    assert!(json.contains(r#"{ "note": "source_repo", "codes": 10 }"#));
    for secret in [rare, "example/example", "abab", "c8c8", "a b", "(other)"] {
        assert!(!json.contains(secret), "{secret} is in\n{json}");
    }
}
