# 0002: Log entry format (length-prefixed, append-only)

Status: accepted

## Context

The in-memory store needs persistence. First step: an append-only log that is
replayed on startup (the log is the only source of truth for now). Keys and
values are arbitrary bytes (ADR 0001), so the reader must know where each one
ends.

## Options considered

- **Start/end markers or delimiters.** Simple, but any marker byte can also
  appear inside a key or value.
- **Length prefix.** Write the length first, then exactly that many bytes. Works
  for arbitrary bytes.
- **Length field size: `u32` vs `u64`.** `u64` costs 4 more bytes per length
  field and allows huge values. `u32` limits one key or value to 4 GiB, which is
  plenty (large values would need overflow pages in a page-based design anyway).
- **Checksum: now or later.** Without one, a half-written entry that is followed
  by another entry is misparsed silently. Adding it later changes the file
  format, so do it before writing real files.
- **Checksum placement:** at the start (like RocksDB) or at the end of an entry.
- **Checksum algorithm:** implement CRC32 myself or use the `crc32fast` crate.
  The algorithm itself teaches little about databases; where it is used does.

## Decision

Entry layout, little-endian:

- `put`: `crc (u32) | op (1 byte) | key_len (u32) | key | value_len (u32) | value`
- `delete`: `crc (u32) | op (1 byte) | key_len (u32) | key`

The CRC32 covers everything after the crc field (op, lengths and data), so a
corrupt length is detected too. It sits at the start of the entry. I use the
`crc32fast` crate.

No timestamp: the order in the file is the order of events. Only changes are
logged, not `get`. Write to the log first, then update the in-memory map.
An entry that is cut off or fails the checksum is discarded on replay, and
replay stops there.

## Consequences

- Any byte sequence is a valid key or value.
- Keys and values are limited to 4 GiB; encoding fails loudly above that.
- Half-written entries and flipped bytes are detected, even if more data follows
  them. CRC protects against accidental damage, not against tampering.
- Each entry is 4 bytes larger.
- Replay cannot find the next entry after a bad one, because lengths are the
  only way to locate it. Everything after the first bad entry is ignored.
- On recovery the file should still be truncated after the last valid entry,
  otherwise new entries are appended behind garbage and are never read again.
- Open: when to call `fsync` (per entry or batched).
