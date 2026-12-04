**slotmap > KeyData**

# Module: KeyData

## Contents

**Functions**

- [`from_ffi`](#from_ffi) - Iff `value` is a value received from `k.as_ffi()`, returns a key equal

---

## slotmap::KeyData::from_ffi

*Function*

Iff `value` is a value received from `k.as_ffi()`, returns a key equal
to `k`. Otherwise the behavior is safe but unspecified.

```rust
fn from_ffi(value: u64) -> Self
```



