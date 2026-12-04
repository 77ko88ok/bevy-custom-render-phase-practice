**icu_locale_core > extensions > unicode > keywords > Keywords**

# Module: extensions::unicode::keywords::Keywords

## Contents

**Functions**

- [`try_from_str`](#try_from_str) - A constructor which takes a str slice, parses it and

---

## icu_locale_core::extensions::unicode::keywords::Keywords::try_from_str

*Function*

A constructor which takes a str slice, parses it and
produces a well-formed [`Keywords`].

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



