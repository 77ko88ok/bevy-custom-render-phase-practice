**skrifa > outline > pen**

# Module: outline::pen

## Contents

**Enums**

- [`PathStyle`](#pathstyle) - Style for path conversion.

---

## skrifa::outline::pen::PathStyle

*Enum*

Style for path conversion.

The order to process points in a glyf point stream is ambiguous when the
first point is off-curve. Major implementations differ. Which one would
you like to match?

**If you add a new one make sure to update the fuzzer.**

**Variants:**
- `FreeType` - If the first point is off-curve, check if the last is on-curve
- `HarfBuzz` - If the first point is off-curve, check if the second is on-curve.

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



