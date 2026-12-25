//! Reads the notes themselves. Each one is an `SCMetaEntry` in Stellar's XDR
//! format: the number 0, then a key and a value.

/// The key and the value of one note.
pub type Note = (Vec<u8>, Vec<u8>);

pub fn entries(mut rest: &[u8]) -> Result<Vec<Note>, String> {
    let mut out = Vec::new();
    while !rest.is_empty() {
        match u32(&mut rest)? {
            0 => out.push((string(&mut rest)?, string(&mut rest)?)),
            kind => {
                return Err(format!(
                    "the contract has a note of an unknown kind ({kind})"
                ))
            }
        }
    }
    Ok(out)
}

fn take<'a>(rest: &mut &'a [u8], n: usize) -> Result<&'a [u8], String> {
    let (head, tail) = rest
        .split_at_checked(n)
        .ok_or("the notes in the contract end too early")?;
    *rest = tail;
    Ok(head)
}

fn u32(rest: &mut &[u8]) -> Result<u32, String> {
    let b = take(rest, 4)?;
    Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// A string is its length, its bytes, and zeros up to a multiple of four.
fn string(rest: &mut &[u8]) -> Result<Vec<u8>, String> {
    let len = u32(rest)? as usize;
    let value = take(rest, len)?.to_vec();
    take(rest, (4 - len % 4) % 4)?;
    Ok(value)
}
