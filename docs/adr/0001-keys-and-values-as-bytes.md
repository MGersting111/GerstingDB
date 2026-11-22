# 0001: Keys and values are opaque bytes

Status: accepted

## Context

The storage engine needs a type for keys and values. I want as little logic as
possible at the lowest level. The engine should not care whether a value is a
string, an integer or something else. I also want to persist data to disk later,
which is simpler if everything is already bytes.

## Options considered

- **A) Opaque bytes (`Vec<u8>`).** Minimal engine, simple file format (length +
  bytes). Used by RocksDB, LevelDB and TiKV. Types and encoding are the
  responsibility of a higher layer.
- **B) Own value enum** (`Int`, `Text`, `Bytes`, ...). The engine can compare
  values by type without extra encoding. But it makes the engine and the file
  format more complex (type tags, cross-type comparison), and every new type
  changes the engine. SQLite goes in this direction.
- **C) Generic `Store<K: Ord, V>`.** Elegant in Rust, but on disk it ends up as
  bytes anyway, since the engine must know how to rebuild `K` from bytes.

## Decision

Option A. Keys and values are opaque bytes. The engine does not know about types.

## Consequences

- The engine stays small and the on-disk format is simple.
- Type information and encoding live in a higher layer (a future schema/SQL layer).
- The engine only knows byte order (lexicographic). For useful sorting, e.g. in
  indexes or SSTables, the higher layer must use an order-preserving encoding
  (e.g. big-endian integers). The complexity is moved up, not removed.
- If this turns out to be wrong, a later ADR can supersede this one.
