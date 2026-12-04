**blake3 > Hash**

# Module: Hash

## Contents

**Functions**

- [`from_hex`](#from_hex) - Decode a `Hash` from hexadecimal. Both uppercase and lowercase ASCII

---

## blake3::Hash::from_hex

*Function*

Decode a `Hash` from hexadecimal. Both uppercase and lowercase ASCII
bytes are supported.

Any byte outside the ranges `'0'...'9'`, `'a'...'f'`, and `'A'...'F'`
results in an error. An input length other than 64 also results in an
error.

Note that `Hash` also implements `FromStr`, so `Hash::from_hex("...")`
is equivalent to `"...".parse()`.

```rust
fn from_hex<impl AsRef<[u8]>>(hex: impl Trait) -> Result<Self, HexError>
```



