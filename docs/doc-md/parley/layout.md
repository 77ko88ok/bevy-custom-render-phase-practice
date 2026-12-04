**parley > layout**

# Module: layout

## Contents

**Structs**

- [`ContentWidths`](#contentwidths) - Lower and upper bounds on layout width based on its contents.
- [`Decoration`](#decoration) - Underline or strikethrough decoration.
- [`IndentOptions`](#indentoptions) - Options controlling text-indent behavior, corresponding to CSS `text-indent` keywords.
- [`Style`](#style) - Style properties.

---

## parley::layout::ContentWidths

*Struct*

Lower and upper bounds on layout width based on its contents.

**Fields:**
- `min: f32` - The minimum content width. This is the width of the layout if _all_ soft line-breaking
- `max: f32` - The maximum content width. This is the width of the layout if _no_ soft line-breaking

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::Decoration

*Struct*

Underline or strikethrough decoration.

**Generic Parameters:**
- B

**Fields:**
- `brush: B` - Brush used to draw the decoration.
- `offset: Option<f32>` - Offset of the decoration from the baseline. If `None`, use the metrics
- `size: Option<f32>` - Thickness of the decoration. If `None`, use the metrics of the

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::IndentOptions

*Struct*

Options controlling text-indent behavior, corresponding to CSS `text-indent` keywords.

**Fields:**
- `each_line: bool` - If `true`, indent also applies after every hard line break, not just to the first line.
- `hanging: bool` - If `true`, inverts which lines are indented: continuation lines are indented

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parley::layout::Style

*Struct*

Style properties.

**Generic Parameters:**
- B

**Fields:**
- `brush: B` - Brush for drawing glyphs.
- `underline: Option<Decoration<B>>` - Underline decoration.
- `strikethrough: Option<Decoration<B>>` - Strikethrough decoration.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



