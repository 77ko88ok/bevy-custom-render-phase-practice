**icu_locale_core > preferences > extensions > unicode > keywords > currency > CurrencyType**

# Module: preferences::extensions::unicode::keywords::currency::CurrencyType

## Contents

**Functions**

- [`from_raw_unchecked`](#from_raw_unchecked) - Unsafely creates a [`CurrencyType`] from its raw format
- [`into_raw`](#into_raw) - Deconstructs into a raw format to be consumed by
- [`try_from_raw`](#try_from_raw) - Safely creates a [`CurrencyType`] from its raw format
- [`try_from_str`](#try_from_str) - A constructor which takes a str slice, parses it and
- [`try_from_utf8`](#try_from_utf8) - See [`Self::try_from_str`]

---

## icu_locale_core::preferences::extensions::unicode::keywords::currency::CurrencyType::from_raw_unchecked

*Function*

Unsafely creates a [`CurrencyType`] from its raw format
as returned by [`Self::into_raw`]. Unlike [`Self::try_from_utf8`],
this constructor only takes normalized values.

# Safety

This function is safe iff [`Self::try_from_raw`] returns an `Ok`. This is the case
for inputs that are correctly normalized.

```rust
fn from_raw_unchecked(v: [u8; 3]) -> Self
```



## icu_locale_core::preferences::extensions::unicode::keywords::currency::CurrencyType::into_raw

*Function*

Deconstructs into a raw format to be consumed by
[`from_raw_unchecked`](Self::from_raw_unchecked()) or
[`try_from_raw`](Self::try_from_raw()).

```rust
fn into_raw(self: Self) -> [u8; 3]
```



## icu_locale_core::preferences::extensions::unicode::keywords::currency::CurrencyType::try_from_raw

*Function*

Safely creates a [`CurrencyType`] from its raw format
as returned by [`Self::into_raw`]. Unlike [`Self::try_from_utf8`],
this constructor only takes normalized values.

```rust
fn try_from_raw(raw: [u8; 3]) -> Result<Self, crate::parser::errors::ParseError>
```



## icu_locale_core::preferences::extensions::unicode::keywords::currency::CurrencyType::try_from_str

*Function*

A constructor which takes a str slice, parses it and
produces a well-formed [`CurrencyType`].

# Examples

```
use icu_locale_core::preferences :: extensions :: unicode :: keywords ::CurrencyType;

assert!(CurrencyType::try_from_str("usd").is_ok());
assert!(CurrencyType::try_from_str("dollar").is_err());
```

```rust
fn try_from_str(s: &str) -> Result<Self, crate::parser::errors::ParseError>
```



## icu_locale_core::preferences::extensions::unicode::keywords::currency::CurrencyType::try_from_utf8

*Function*

See [`Self::try_from_str`]

```rust
fn try_from_utf8(code_units: &[u8]) -> Result<Self, crate::parser::errors::ParseError>
```



