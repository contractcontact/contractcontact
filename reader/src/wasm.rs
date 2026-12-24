//! Finds the notes in a contract file, as SEP-46 describes.

const SECTION: &[u8] = b"contractmetav0";

/// Returns the content of all `contractmetav0` sections, joined in the order
/// they appear.
pub fn meta_section(wasm: &[u8]) -> Result<Vec<u8>, String> {
    let mut rest = wasm
        .strip_prefix(b"\0asm\x01\0\0\0")
        .ok_or("this is not a contract file (no Wasm header)")?;
    let mut out = Vec::new();
    while let Some((&id, after)) = rest.split_first() {
        rest = after;
        let mut section = take_sized(&mut rest)?;
        if id == 0 && take_sized(&mut section)? == SECTION {
            out.extend_from_slice(section);
        }
    }
    Ok(out)
}

/// Reads a length and then that many bytes.
fn take_sized<'a>(rest: &mut &'a [u8]) -> Result<&'a [u8], String> {
    let len = leb128(rest)?;
    let (head, tail) = rest
        .split_at_checked(len)
        .ok_or("the contract file ends too early")?;
    *rest = tail;
    Ok(head)
}

/// Reads Wasm's variable-length number, at most 32 bits.
fn leb128(rest: &mut &[u8]) -> Result<usize, String> {
    let mut value = 0u64;
    for shift in [0, 7, 14, 21, 28] {
        let (&byte, tail) = rest
            .split_first()
            .ok_or("the contract file ends too early")?;
        *rest = tail;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            let value =
                u32::try_from(value).map_err(|_| "the contract file has a broken length")?;
            return Ok(value as usize);
        }
    }
    Err("the contract file has a broken length".to_string())
}
