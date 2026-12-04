**writeable > parts_write_adapter**

# Module: parts_write_adapter

## Contents

**Structs**

- [`CoreWriteAsPartsWrite`](#corewriteaspartswrite) - A wrapper around a type implementing [`fmt::Write`] that implements [`PartsWrite`].
- [`WithPart`](#withpart) - A [`Writeable`] that writes out the given part.

---

## writeable::parts_write_adapter::CoreWriteAsPartsWrite

*Struct*

A wrapper around a type implementing [`fmt::Write`] that implements [`PartsWrite`].

**Generic Parameters:**
- W

**Tuple Struct**: `(W)`

**Trait Implementations:**

- **PartsWrite**
  - `fn with_part<impl FnMut(&mut Self::SubPartsWrite) -> fmt::Result>(self: & mut Self, _part: Part, f: impl Trait) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Write**
  - `fn write_str(self: & mut Self, s: &str) -> fmt::Result`
  - `fn write_char(self: & mut Self, c: char) -> fmt::Result`



## writeable::parts_write_adapter::WithPart

*Struct*

A [`Writeable`] that writes out the given part.

# Examples

```
use writeable::adapters::WithPart;
use writeable::assert_writeable_parts_eq;
use writeable::Part;

// Simple usage:

const PART: Part = Part {
    category: "foo",
    value: "bar",
};

assert_writeable_parts_eq!(
    WithPart {
        writeable: "Hello World",
        part: PART
    },
    "Hello World",
    [(0, 11, PART)],
);

// Can be nested:

const PART2: Part = Part {
    category: "foo2",
    value: "bar2",
};

assert_writeable_parts_eq!(
    WithPart {
        writeable: WithPart {
            writeable: "Hello World",
            part: PART
        },
        part: PART2
    },
    "Hello World",
    [(0, 11, PART), (0, 11, PART2)],
);
```

**Generic Parameters:**
- T

**Fields:**
- `part: Part` - The [`Part`]
- `writeable: T` - The value

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> fmt::Result`
  - `fn write_to_parts<W>(self: &Self, sink: & mut W) -> fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> Cow<str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



