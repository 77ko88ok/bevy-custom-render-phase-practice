**parlance > bidi**

# Module: bidi

## Contents

**Structs**

- [`BidiLevel`](#bidilevel) - Bidirectional text embedding level.

**Enums**

- [`BidiControl`](#bidicontrol) - An inline bidirectional text control.
- [`BidiDirection`](#bididirection) - Direction choice used by bidi controls.
- [`BidiOverride`](#bidioverride) - Direction choice used by bidi overrides.

---

## parlance::bidi::BidiControl

*Enum*

An inline bidirectional text control.

These map conceptually to Unicode bidi isolate/override controls. They are expressed as style
properties rather than literal control characters.

For background on bidi behavior see UAX #9:
<https://www.unicode.org/reports/tr9/>

**Variants:**
- `None` - No explicit control.
- `Isolate(BidiDirection)` - Isolate this span with the given direction.
- `Override(BidiOverride)` - Override directional resolution within this span.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## parlance::bidi::BidiDirection

*Enum*

Direction choice used by bidi controls.

**Variants:**
- `Auto` - Choose direction automatically.
- `Ltr` - Left-to-right.
- `Rtl` - Right-to-left.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## parlance::bidi::BidiLevel

*Struct*

Bidirectional text embedding level.

These are numbers indicating how deeply bidirectional embeddings are nested in the text, and the
default direction of text on that level. Even levels are left-to-right, odd levels are
right-to-left. Normally, the minimum level is 0 (left-to-right), and the maximum level,
according to [UAX #9 § 3.1.1 BD2][uax-bd2], is 125.

See [UAX #9 § 3.1][uax-definitions] for more information.

[uax-definitions]: https://unicode.org/reports/tr9/#Definitions
[uax-bd2]: https://unicode.org/reports/tr9/#BD2


**Tuple Struct**: `()`

**Methods:**

- `fn new(level: u8) -> Self` - Construct a new bidi level.
- `fn to_u8(self: Self) -> u8` - Get the numeric bidi level.
- `fn is_ltr(self: Self) -> bool` - Whether this level is left-to-right.
- `fn is_rtl(self: Self) -> bool` - Whether this level is right-to-left.
- `fn next_odd(self: Self) -> Self` - Get the next odd bidi level.
- `fn next_even(self: Self) -> Self` - Get the next even bidi level.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## parlance::bidi::BidiOverride

*Enum*

Direction choice used by bidi overrides.

**Variants:**
- `Ltr` - Force left-to-right.
- `Rtl` - Force right-to-left.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



