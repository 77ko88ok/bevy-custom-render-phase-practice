**parley > layout > alignment**

# Module: layout::alignment

## Contents

**Structs**

- [`AlignmentOptions`](#alignmentoptions) - Additional options to fine tune alignment

**Enums**

- [`Alignment`](#alignment) - Alignment of a layout.

---

## parley::layout::alignment::Alignment

*Enum*

Alignment of a layout.

**Variants:**
- `Start` - This is [`Alignment::Left`] for LTR text and [`Alignment::Right`] for RTL text.
- `End` - This is [`Alignment::Right`] for LTR text and [`Alignment::Left`] for RTL text.
- `Left` - Align content to the left edge.
- `Center` - Align each line centered within the container.
- `Right` - Align content to the right edge.
- `Justify` - Justify each line by spacing out content, except for the last line.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parley::layout::alignment::AlignmentOptions

*Struct*

Additional options to fine tune alignment

**Fields:**
- `align_when_overflowing: bool` - If set to `true`, "end" and "center" alignment will apply even if the line contents are

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



