#[derive(Debug, PartialEq)]
pub enum Action{
    Put{ key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8>}
}

const OP_PUT: u8 = 1;
const OP_DELETE: u8 = 2;

impl Action {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Action::Put { key, value } => {
                out.push(OP_PUT);
                push_bytes(&mut out, key);
                push_bytes(&mut out, value);
            }
            Action::Delete { key } => {
                out.push(OP_DELETE);
                push_bytes(&mut out, key);
            }
        }
        out
    }
}

// writes a u32 length prefix followed by the bytes
fn push_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).expect("key or value larger than 4 GiB");
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(bytes);
}

/// Reads one entry from the start of `buf`.
/// Returns the action and the number of bytes it occupied, or `None` if `buf`
/// does not start with a complete, valid entry (empty, cut off, or unknown op).
pub fn decode(buf: &[u8]) -> Option<(Action, usize)> {
    let op = *buf.first()?;
    let mut pos = 1;
    match op {
        OP_PUT => {
            let key = read_bytes(buf, &mut pos)?;
            let value = read_bytes(buf, &mut pos)?;
            Some((Action::Put { key, value }, pos))
        }
        OP_DELETE => {
            let key = read_bytes(buf, &mut pos)?;
            Some((Action::Delete { key }, pos))
        }
        _ => None,
    }
}

// reads a u32 length prefix and that many bytes, advancing `pos`
fn read_bytes(buf: &[u8], pos: &mut usize) -> Option<Vec<u8>> {
    let len_end = pos.checked_add(4)?;
    let len = u32::from_le_bytes(buf.get(*pos..len_end)?.try_into().ok()?) as usize;
    let end = len_end.checked_add(len)?;
    let bytes = buf.get(len_end..end)?.to_vec(); // None if the entry is cut off
    *pos = end;
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_roundtrip() {
        let action = Action::Put { key: b"foo".to_vec(), value: b"bar".to_vec() };
        let bytes = action.encode();
        assert_eq!(decode(&bytes), Some((action, bytes.len())));
    }

    #[test]
    fn delete_roundtrip() {
        let action = Action::Delete { key: b"foo".to_vec() };
        let bytes = action.encode();
        assert_eq!(decode(&bytes), Some((action, bytes.len())));
    }

    #[test]
    fn cut_off_entry_is_none() {
        let bytes = Action::Put { key: b"foo".to_vec(), value: b"bar".to_vec() }.encode();
        for cut in 0..bytes.len() {
            assert_eq!(decode(&bytes[..cut]), None);
        }
    }
}