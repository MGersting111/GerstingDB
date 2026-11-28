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

## Decision

Entry layout, little-endian:

- `put`: `op (1 byte) | key_len (u32) | key | value_len (u32) | value`
- `delete`: `op (1 byte) | key_len (u32) | key`

No timestamp: the order in the file is the order of events. Only changes are
logged, not `get`. Write to the log first, then update the in-memory map.
A cut-off entry at the end of the log is discarded on replay.

## Consequences

- Any byte sequence is a valid key or value.
- Keys and values are limited to 4 GiB; encoding fails loudly above that.
- Without a checksum, a half-written entry is only detected if it is the last
  one. If anything is appended after it, the reader misparses silently. So on
  recovery the file must be truncated after the last valid entry.
- Corruption in the middle of the file cannot be detected. A per-entry checksum
  (CRC) is needed later.
- Open: when to call `fsync` (per entry or batched).
