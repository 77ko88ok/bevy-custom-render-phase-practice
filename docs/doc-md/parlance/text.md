**parlance > text**

# Module: text

## Contents

**Enums**

- [`BaseDirection`](#basedirection) - The paragraph's base direction.
- [`LineBreak`](#linebreak) - Strictness of line-breaking rules, named for the CSS property.
- [`OverflowWrap`](#overflowwrap) - Control over "emergency" line-breaking.
- [`TextWrapMode`](#textwrapmode) - Control over non-"emergency" line-breaking.
- [`WordBreak`](#wordbreak) - Control over word breaking, named for the CSS property.

---

## parlance::text::BaseDirection

*Enum*

The paragraph's base direction.

**Variants:**
- `Auto` - Choose direction automatically (commonly "first-strong").
- `Ltr` - Left-to-right.
- `Rtl` - Right-to-left.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parlance::text::LineBreak

*Enum*

Strictness of line-breaking rules, named for the CSS property.

See: <https://www.w3.org/TR/css-text-3/#line-break-property>

**Variants:**
- `Loose` - The least restrictive set of line-breaking rules.
- `Normal` - The most common set of line-breaking rules.
- `Strict` - The most stringent set of line-breaking rules. This is the default.
- `Anywhere` - A soft wrap opportunity around every typographic character unit (grapheme cluster).

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parlance::text::OverflowWrap

*Enum*

Control over "emergency" line-breaking.

See: <https://www.w3.org/TR/css-text-3/#overflow-wrap-property>

**Variants:**
- `Normal` - Even with extremely long words, lines can only break at places specified in [`WordBreak`].
- `Anywhere` - Words may be broken at an arbitrary point if needed.
- `BreakWord` - Like `Anywhere`, but treated differently for min-content sizing in some engines.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## parlance::text::TextWrapMode

*Enum*

Control over non-"emergency" line-breaking.

See: <https://www.w3.org/TR/css-text-4/#text-wrap-mode>

**Variants:**
- `Wrap` - Wrap as needed to prevent overflow.
- `NoWrap` - Do not wrap at soft-wrap opportunities.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## parlance::text::WordBreak

*Enum*

Control over word breaking, named for the CSS property.

See: <https://www.w3.org/TR/css-text-3/#word-break-property>

**Variants:**
- `Normal` - Customary rules.
- `BreakAll` - Breaking is allowed within "words".
- `KeepAll` - Breaking is forbidden within "words".

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



