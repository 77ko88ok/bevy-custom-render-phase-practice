**icu_locale_core > extensions > transform > Transform**

# Module: extensions::transform::Transform

## Contents

**Functions**

- [`try_from_str`](#try_from_str) - A constructor which takes a str slice, parses it and

---

## icu_locale_core::extensions::transform::Transform::try_from_str

*Function*

A constructor which takes a str slice, parses it and
produces a well-formed [`Transform`].

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



