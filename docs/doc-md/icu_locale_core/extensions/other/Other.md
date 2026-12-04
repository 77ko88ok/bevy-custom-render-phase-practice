**icu_locale_core > extensions > other > Other**

# Module: extensions::other::Other

## Contents

**Functions**

- [`try_from_str`](#try_from_str) - A constructor which takes a str slice, parses it and

---

## icu_locale_core::extensions::other::Other::try_from_str

*Function*

A constructor which takes a str slice, parses it and
produces a well-formed [`Other`].

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



