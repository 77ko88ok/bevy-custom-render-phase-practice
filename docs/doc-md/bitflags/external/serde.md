**bitflags > external > serde**

# Module: external::serde

## Contents

**Functions**

- [`deserialize`](#deserialize) - Deserialize a set of flags from a human-readable string or their underlying bits.
- [`serialize`](#serialize) - Serialize a set of flags as a human-readable string or their underlying bits.

---

## bitflags::external::serde::deserialize

*Function*

Deserialize a set of flags from a human-readable string or their underlying bits.

Any unknown bits will be retained.

```rust
fn deserialize<'de, B, D>(deserializer: D) -> Result<B, <D as >::Error>
```



## bitflags::external::serde::serialize

*Function*

Serialize a set of flags as a human-readable string or their underlying bits.

Any unknown bits will be retained.

```rust
fn serialize<B, S>(flags: &B, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```



