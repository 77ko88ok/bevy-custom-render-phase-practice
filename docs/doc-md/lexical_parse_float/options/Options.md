**lexical_parse_float > options > Options**

# Module: options::Options

## Contents

**Functions**

- [`nan_string`](#nan_string) - Get the string representation for `NaN`.

---

## lexical_parse_float::options::Options::nan_string

*Function*

Get the string representation for `NaN`.

The first character must start with `N` or `n` and all characters must
be valid ASCII letters (`A-Z` or `a-z`). If set to `None`, then parsing
[`NaN`][f64::NAN] returns an error. Defaults to `NaN`.

# Examples

```rust
use lexical_parse_float::options::Options;

assert_eq!(Options::new().nan_string(), Some(b"NaN".as_ref()));
```

```rust
fn nan_string(self: &Self) -> Option<&'static [u8]>
```



