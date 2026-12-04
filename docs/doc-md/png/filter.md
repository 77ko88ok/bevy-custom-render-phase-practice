**png > filter**

# Module: filter

## Contents

**Enums**

- [`Filter`](#filter) - The byte level filter applied to scanlines to prepare them for compression.

---

## png::filter::Filter

*Enum*

The byte level filter applied to scanlines to prepare them for compression.

Compression in general benefits from repetitive data. The filter is a content-aware method of
compressing the range of occurring byte values to help the compression algorithm. Note that
this does not operate on pixels but on raw bytes of a scanline.

Details on how each filter works can be found in the [PNG Book](http://www.libpng.org/pub/png/book/chapter09.html).

The default filter is `Adaptive`, which uses heuristics to select the best filter for every row.

**Variants:**
- `NoFilter`
- `Sub`
- `Up`
- `Avg`
- `Paeth`
- `Adaptive`
- `MinEntropy`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



