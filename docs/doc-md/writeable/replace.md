**writeable > replace**

# Module: replace

## Contents

**Structs**

- [`Replace`](#replace) - A [`Writeable`] adapter that replaces occurrences of a needle with a replacement.

---

## writeable::replace::Replace

*Struct*

A [`Writeable`] adapter that replaces occurrences of a needle with a replacement.

This adapter performs the replacement in a streaming fashion during `write_to`,
requiring zero allocations.

# Examples

```
use writeable::adapters::Replace;
use writeable::assert_writeable_eq;
use writeable::concat_writeable;

let source = concat_writeable!("I 💖 🦀", " and 🦀 loves me!");
let replace = Replace {
    source,
    needle: "🦀",
    replacement: "Rust",
};

assert_writeable_eq!(replace, "I 💖 Rust and Rust loves me!");
```

**Generic Parameters:**
- A
- B
- C

**Fields:**
- `source: A` - The source writeable.
- `needle: B` - The needle to search for.
- `replacement: C` - The replacement writeable.

**Methods:**

- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> LengthHint`



