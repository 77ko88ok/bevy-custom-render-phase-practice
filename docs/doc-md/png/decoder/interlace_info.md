**png > decoder > interlace_info**

# Module: decoder::interlace_info

## Contents

**Structs**

- [`NullInfo`](#nullinfo)

**Enums**

- [`InterlaceInfo`](#interlaceinfo) - Describes which interlacing algorithm applies to a decoded row.

---

## png::decoder::interlace_info::InterlaceInfo

*Enum*

Describes which interlacing algorithm applies to a decoded row.

PNG (2003) specifies two interlace modes, but reserves future extensions.

See also [Reader.next_interlaced_row](crate::Reader::next_interlaced_row).

**Variants:**
- `Null(NullInfo)` - The `null` method means no interlacing.
- `Adam7(crate::adam7::Adam7Info)` - [The `Adam7` algorithm](https://en.wikipedia.org/wiki/Adam7_algorithm) derives its name

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## png::decoder::interlace_info::NullInfo

*Struct*



