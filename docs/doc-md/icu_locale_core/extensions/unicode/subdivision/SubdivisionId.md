**icu_locale_core > extensions > unicode > subdivision > SubdivisionId**

# Module: extensions::unicode::subdivision::SubdivisionId

## Contents

**Functions**

- [`try_from_str`](#try_from_str) - A constructor which takes a str slice, parses it and

---

## icu_locale_core::extensions::unicode::subdivision::SubdivisionId::try_from_str

*Function*

A constructor which takes a str slice, parses it and
produces a well-formed [`SubdivisionId`].

# Examples

```
use icu::locale::extensions::unicode::SubdivisionId;
use writeable::assert_writeable_eq;

let subdivision = SubdivisionId::try_from_str("gbeng").unwrap();

assert_writeable_eq!(subdivision, "gbeng");
assert_writeable_eq!(subdivision.region, "GB");
assert_writeable_eq!(subdivision.suffix, "eng");
```

When the value can't be parsed:

```
use icu::locale::ParseError;
use icu::locale::extensions::unicode::SubdivisionId;

// Value is too short
assert!(matches!(
    SubdivisionId::try_from_str("zz"),
    Err(ParseError::InvalidExtension),
));

// Value is too long
assert!(matches!(
    SubdivisionId::try_from_str("abcdefg"),
    Err(ParseError::InvalidExtension),
));

// Value does not start with a valid region code
assert!(matches!(
    SubdivisionId::try_from_str("a0zzzz"),
    Err(ParseError::InvalidExtension),
));
assert!(matches!(
    SubdivisionId::try_from_str("0azzzz"),
    Err(ParseError::InvalidExtension),
));
```

```rust
fn try_from_str(s: &str) -> Result<Self, ParseError>
```



