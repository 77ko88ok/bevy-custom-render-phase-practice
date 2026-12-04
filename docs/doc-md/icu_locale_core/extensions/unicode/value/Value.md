**icu_locale_core > extensions > unicode > value > Value**

# Module: extensions::unicode::value::Value

## Contents

**Functions**

- [`try_from_str`](#try_from_str) - A constructor which str slice, parses it and

---

## icu_locale_core::extensions::unicode::value::Value::try_from_str

*Function*

A constructor which str slice, parses it and
produces a well-formed [`Value`].

# Examples

```
use icu::locale::extensions::unicode::Value;

Value::try_from_str("buddhist").expect("Parsing failed.");
```

# `alloc` Cargo feature

Without the `alloc` Cargo feature, this only supports parsing
up to two (non-`true`) subtags, and will return an error for
longer strings.

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



