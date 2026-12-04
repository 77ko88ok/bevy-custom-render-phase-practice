**icu_locale_core > extensions > unicode > attributes > Attributes**

# Module: extensions::unicode::attributes::Attributes

## Contents

**Functions**

- [`try_from_str`](#try_from_str) - A constructor which takes a str slice, parses it and

---

## icu_locale_core::extensions::unicode::attributes::Attributes::try_from_str

*Function*

A constructor which takes a str slice, parses it and
produces a well-formed [`Attributes`].

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



