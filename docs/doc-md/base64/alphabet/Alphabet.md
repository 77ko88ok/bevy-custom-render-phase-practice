**base64 > alphabet > Alphabet**

# Module: alphabet::Alphabet

## Contents

**Functions**

- [`new_with_padding`](#new_with_padding) - Create an `Alphabet` from a string of 64 unique printable ASCII bytes, with a custom

---

## base64::alphabet::Alphabet::new_with_padding

*Function*

Create an `Alphabet` from a string of 64 unique printable ASCII bytes, with a custom
padding symbol.

The padding symbol must not appear in the alphabet.

This is meant for strange alphabets that don't use `=` as the padding symbol.

```rust
fn new_with_padding(alphabet: &str, padding: Symbol) -> Result<Self, ParseAlphabetError>
```



