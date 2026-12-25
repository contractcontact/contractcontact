//! Reads a bucket: one of the files that together hold the whole state of the
//! network. Only contracts and their code are kept.
//!
//! The layout is Stellar's XDR. A value that is not known here stops the
//! survey, because skipping it would give a wrong total that looks right.

use std::io::{ErrorKind, Read};

/// What one entry says. `None` means that it was deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// The hash of the code, and the code.
    Code([u8; 32], Option<Vec<u8>>),
    /// The contract, and where its code comes from.
    Contract([u8; 32], Option<Runs>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runs {
    Code([u8; 32]),
    /// The network's own code for assets such as USDC.
    Asset,
    /// Code that another contract chooses.
    Borrowed,
}

/// Far more than the network allows for one entry.
const MAX_RECORD: usize = 16 << 20;

/// Calls `each` for every contract and code in the bucket, in order.
pub fn read(
    mut from: impl Read,
    mut each: impl FnMut(Entry) -> Result<(), String>,
) -> Result<(), String> {
    let mut record = Vec::new();
    loop {
        let mut mark = [0; 4];
        match from.read(&mut mark[..1]) {
            Ok(0) => return Ok(()),
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        }
        let cut = |_| "the bucket ends in the middle of an entry".to_string();
        from.read_exact(&mut mark[1..]).map_err(cut)?;
        let mark = u32::from_be_bytes(mark);
        let len = (mark & 0x7fff_ffff) as usize;
        if mark >> 31 == 0 || len > MAX_RECORD {
            return Err("the bucket has a broken entry length".into());
        }
        record.resize(len, 0);
        from.read_exact(&mut record).map_err(cut)?;
        if let Some(entry) = entry(&record)? {
            each(entry)?;
        }
    }
}

fn entry(record: &[u8]) -> Result<Option<Entry>, String> {
    let mut x = Xdr(record);
    match x.int()? {
        -1 => Ok(None), // the description of the bucket itself
        0 | 2 => {
            x.int()?; // when it last changed
            live(x)
        }
        1 => dead(x),
        other => Err(format!("an entry of an unknown kind ({other})")),
    }
}

const CONTRACT_DATA: i32 = 6;
const CONTRACT_CODE: i32 = 7;
const LAST_KNOWN: i32 = 9;

const ADDRESS_CONTRACT: i32 = 1;
const VALUE_INSTANCE: i32 = 19;
const KEY_INSTANCE: i32 = 20;

fn live(mut x: Xdr) -> Result<Option<Entry>, String> {
    match x.int()? {
        CONTRACT_DATA => {
            x.expect(0, "contract data")?;
            let Some(contract) = instance_key(&mut x)? else {
                return Ok(None);
            };
            x.int()?; // how long it is stored
            x.expect(VALUE_INSTANCE, "a contract")?;
            let runs = match x.int()? {
                0 => Runs::Code(x.hash()?),
                1 => Runs::Asset,
                2 => Runs::Borrowed,
                other => return Err(format!("a contract with an unknown kind of code ({other})")),
            };
            Ok(Some(Entry::Contract(contract, Some(runs))))
        }
        CONTRACT_CODE => {
            match x.int()? {
                0 => {}
                1 => {
                    // Two empty extensions and ten numbers about the cost.
                    x.expect(0, "contract code")?;
                    x.expect(0, "contract code")?;
                    x.take(40)?;
                }
                other => return Err(format!("contract code of an unknown version ({other})")),
            }
            let hash = x.hash()?;
            let len = x.int()? as u32 as usize;
            let code = x.take(len)?.to_vec();
            x.take((4 - len % 4) % 4)?;
            // One extension follows. If anything else is left, the layout has
            // changed and the code was perhaps read from the wrong place.
            match x.int()? {
                0 => {}
                1 => {
                    // Who pays for the entry: present or not, then an account.
                    if x.int()? == 1 {
                        x.take(36)?;
                    }
                    x.int()?;
                }
                _ => return Err("contract code with an unknown ending".into()),
            }
            if !x.0.is_empty() {
                return Err("contract code with something after its end".into());
            }
            Ok(Some(Entry::Code(hash, Some(code))))
        }
        kind => other(kind),
    }
}

fn dead(mut x: Xdr) -> Result<Option<Entry>, String> {
    match x.int()? {
        CONTRACT_DATA => Ok(instance_key(&mut x)?.map(|c| Entry::Contract(c, None))),
        CONTRACT_CODE => Ok(Some(Entry::Code(x.hash()?, None))),
        kind => other(kind),
    }
}

/// Accounts, balances and so on. They are not what we count.
fn other(kind: i32) -> Result<Option<Entry>, String> {
    if (0..=LAST_KNOWN).contains(&kind) {
        Ok(None)
    } else {
        Err(format!("network data of an unknown type ({kind})"))
    }
}

/// Contracts store many things. Only one of them is the contract itself.
fn instance_key(x: &mut Xdr) -> Result<Option<[u8; 32]>, String> {
    if x.int()? != ADDRESS_CONTRACT {
        return Ok(None);
    }
    let contract = x.hash()?;
    Ok((x.int()? == KEY_INSTANCE).then_some(contract))
}

struct Xdr<'a>(&'a [u8]);

impl<'a> Xdr<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let (head, tail) = self
            .0
            .split_at_checked(n)
            .ok_or("an entry ends too early")?;
        self.0 = tail;
        Ok(head)
    }

    fn int(&mut self) -> Result<i32, String> {
        let b = self.take(4)?;
        Ok(i32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn hash(&mut self) -> Result<[u8; 32], String> {
        Ok(self.take(32)?.try_into().expect("it has 32 bytes"))
    }

    fn expect(&mut self, want: i32, what: &str) -> Result<(), String> {
        match self.int()? {
            got if got == want => Ok(()),
            got => Err(format!("{what} in an unknown form ({got})")),
        }
    }
}
