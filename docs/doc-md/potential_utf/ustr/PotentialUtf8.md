**potential_utf > ustr > PotentialUtf8**

# Module: ustr::PotentialUtf8

## Contents

**Functions**

- [`try_as_str`](#try_as_str) - Attempt to convert a [`PotentialUtf8`] to a `str`.

---

## potential_utf::ustr::PotentialUtf8::try_as_str

*Function*

Attempt to convert a [`PotentialUtf8`] to a `str`.

# Examples

```
use potential_utf::PotentialUtf8;

static A: &PotentialUtf8 = PotentialUtf8::from_bytes(b"abc");

let b = A.try_as_str().unwrap();
assert_eq!(b, "abc");
```

```rust
fn try_as_str(self: &Self) -> Result<&str, core::str::Utf8Error>
```



