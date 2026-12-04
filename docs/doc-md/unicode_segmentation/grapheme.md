**unicode_segmentation > grapheme**

# Module: grapheme

## Contents

**Structs**

- [`GraphemeCursor`](#graphemecursor) - Cursor-based segmenter for grapheme clusters.
- [`GraphemeIndices`](#graphemeindices) - External iterator for grapheme clusters and byte offsets.
- [`Graphemes`](#graphemes) - External iterator for a string's

**Enums**

- [`GraphemeIncomplete`](#graphemeincomplete) - An error return indicating that not enough content was available in the

---

## unicode_segmentation::grapheme::GraphemeCursor

*Struct*

Cursor-based segmenter for grapheme clusters.

This allows working with ropes and other datastructures where the string is not contiguous or
fully known at initialization time.

**Methods:**

- `fn new(offset: usize, len: usize, is_extended: bool) -> GraphemeCursor` - Create a new cursor. The string and initial offset are given at creation
- `fn set_cursor(self: & mut Self, offset: usize)` - Set the cursor to a new location in the same string.
- `fn cur_cursor(self: &Self) -> usize` - The current offset of the cursor. Equal to the last value provided to
- `fn provide_context(self: & mut Self, chunk: &str, chunk_start: usize)` - Provide additional pre-context when it is needed to decide a boundary.
- `fn is_boundary(self: & mut Self, chunk: &str, chunk_start: usize) -> Result<bool, GraphemeIncomplete>` - Determine whether the current cursor location is a grapheme cluster boundary.
- `fn next_boundary(self: & mut Self, chunk: &str, chunk_start: usize) -> Result<Option<usize>, GraphemeIncomplete>` - Find the next boundary after the current cursor position. Only a part of
- `fn prev_boundary(self: & mut Self, chunk: &str, chunk_start: usize) -> Result<Option<usize>, GraphemeIncomplete>` - Find the previous boundary after the current cursor position. Only a part

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## unicode_segmentation::grapheme::GraphemeIncomplete

*Enum*

An error return indicating that not enough content was available in the
provided chunk to satisfy the query, and that more content must be provided.

**Variants:**
- `PreContext(usize)` - More pre-context is needed. The caller should call `provide_context`
- `PrevChunk` - When requesting `prev_boundary`, the cursor is moving past the beginning
- `NextChunk` - When requesting `next_boundary`, the cursor is moving past the end of the
- `InvalidOffset` - An error returned when the chunk given does not contain the cursor position.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## unicode_segmentation::grapheme::GraphemeIndices

*Struct*

External iterator for grapheme clusters and byte offsets.

This struct is created by the [`grapheme_indices`] method on the [`UnicodeSegmentation`]
trait. See its documentation for more.

[`grapheme_indices`]: trait.UnicodeSegmentation.html#tymethod.grapheme_indices
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Methods:**

- `fn as_str(self: &Self) -> &'a str` - View the underlying data (the part yet to be iterated) as a slice of the original string.

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, &'a str)>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, &'a str)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## unicode_segmentation::grapheme::Graphemes

*Struct*

External iterator for a string's
[grapheme clusters](http://www.unicode.org/reports/tr29/#Grapheme_Cluster_Boundaries).

This struct is created by the [`graphemes`] method on the [`UnicodeSegmentation`] trait. See its
documentation for more.

[`graphemes`]: trait.UnicodeSegmentation.html#tymethod.graphemes
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Methods:**

- `fn as_str(self: &Self) -> &'a str` - View the underlying data (the part yet to be iterated) as a slice of the original string.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<&'a str>`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn next(self: & mut Self) -> Option<&'a str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



