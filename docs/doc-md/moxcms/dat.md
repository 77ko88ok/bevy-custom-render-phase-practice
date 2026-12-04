**moxcms > dat**

# Module: dat

## Contents

**Structs**

- [`ColorDateTime`](#colordatetime)

---

## moxcms::dat::ColorDateTime

*Struct*

**Fields:**
- `year: u16`
- `month: u16`
- `day_of_the_month: u16`
- `hours: u16`
- `minutes: u16`
- `seconds: u16`

**Methods:**

- `fn new_from_slice(slice: &[u8]) -> Result<ColorDateTime, CmsError>` - Parses slice for date time
- `fn now() -> Self` - Creates a new `ColorDateTime` from the current system time (UTC)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



