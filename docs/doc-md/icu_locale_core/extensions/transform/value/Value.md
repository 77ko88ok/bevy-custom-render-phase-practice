**icu_locale_core > extensions > transform > value > Value**

# Module: extensions::transform::value::Value

## Contents

**Functions**

- [`try_from_str`](#try_from_str) - A constructor which takes a str slice, parses it and

---

## icu_locale_core::extensions::transform::value::Value::try_from_str

*Function*

A constructor which takes a str slice, parses it and
produces a well-formed [`Value`].

✨ *Enabled with the `alloc` Cargo feature.*

# Examples

```
use icu::locale::extensions::transform::Value;

let value = Value::try_from_str("hybrid").expect("Parsing failed.");
```

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



