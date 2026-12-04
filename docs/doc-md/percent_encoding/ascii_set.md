**percent_encoding > ascii_set**

# Module: ascii_set

## Contents

**Structs**

- [`AsciiSet`](#asciiset) - Represents a set of characters or bytes in the ASCII range.

**Constants**

- [`CONTROLS`](#controls) - The set of 0x00 to 0x1F (C0 controls), and 0x7F (DEL).
- [`NON_ALPHANUMERIC`](#non_alphanumeric) - Everything that is not an ASCII letter or digit.

---

## percent_encoding::ascii_set::AsciiSet

*Struct*

Represents a set of characters or bytes in the ASCII range.

This is used in [`percent_encode`] and [`utf8_percent_encode`].
This is similar to [percent-encode sets](https://url.spec.whatwg.org/#percent-encoded-bytes).

Use the `add` method of an existing set to define a new set. For example:

[`percent_encode`]: crate::percent_encode
[`utf8_percent_encode`]: crate::utf8_percent_encode

```
use percent_encoding::{AsciiSet, CONTROLS};

/// https://url.spec.whatwg.org/#fragment-percent-encode-set
const FRAGMENT: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'<').add(b'>').add(b'`');
```

**Methods:**

- `fn add(self: &Self, byte: u8) -> Self`
- `fn remove(self: &Self, byte: u8) -> Self`
- `fn union(self: &Self, other: Self) -> Self` - Return the union of two sets.
- `fn complement(self: &Self) -> Self` - Return the negation of the set.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Not**
  - `fn not(self: Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Add**
  - `fn add(self: Self, other: Self) -> Self`



## percent_encoding::ascii_set::CONTROLS

*Constant*: `&AsciiSet`

The set of 0x00 to 0x1F (C0 controls), and 0x7F (DEL).

Note that this includes the newline and tab characters, but not the space 0x20.

<https://url.spec.whatwg.org/#c0-control-percent-encode-set>



## percent_encoding::ascii_set::NON_ALPHANUMERIC

*Constant*: `&AsciiSet`

Everything that is not an ASCII letter or digit.

This is probably more eager than necessary in any context.



