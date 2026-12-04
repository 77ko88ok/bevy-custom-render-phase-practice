**icu_segmenter > grapheme**

# Module: grapheme

## Contents

**Structs**

- [`GraphemeClusterBreakIterator`](#graphemeclusterbreakiterator) - Implements the [`Iterator`] trait over the grapheme cluster boundaries of the given string.
- [`GraphemeClusterSegmenter`](#graphemeclustersegmenter) - Segments a string into grapheme clusters.
- [`GraphemeClusterSegmenterBorrowed`](#graphemeclustersegmenterborrowed) - Segments a string into grapheme clusters (borrowed version).

---

## icu_segmenter::grapheme::GraphemeClusterBreakIterator

*Struct*

Implements the [`Iterator`] trait over the grapheme cluster boundaries of the given string.

Lifetimes:

- `'data` = lifetime of the segmenter object from which this iterator was created
- `'s` = lifetime of the string being segmented

The [`Iterator::Item`] is an [`usize`] representing index of a code unit
_after_ the boundary (for a boundary at the end of text, this index is the length
of the [`str`] or array of code units).

For examples of use, see [`GraphemeClusterSegmenter`].

**Generic Parameters:**
- 'data
- 's
- Y

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::grapheme::GraphemeClusterSegmenter

*Struct*

Segments a string into grapheme clusters.

Supports loading grapheme cluster break data, and creating grapheme cluster break iterators for
different string encodings.

Most segmentation methods live on [`GraphemeClusterSegmenterBorrowed`], which can be obtained via
[`GraphemeClusterSegmenter::new()`] or [`GraphemeClusterSegmenter::as_borrowed()`].

Grapheme cluster segmenter is currently compatible with [Unicode Standard Annex #29][UAX29]
(version 18.0.0)
.

[UAX29]: https://www.unicode.org/reports/tr29/tr29-47.html

# Examples

Segment a string:

```rust
use icu::segmenter::GraphemeClusterSegmenter;
let segmenter = GraphemeClusterSegmenter::new();

let breakpoints: Vec<usize> = segmenter.segment_str("Hello 🗺").collect();
// World Map (U+1F5FA) is encoded in four bytes in UTF-8.
assert_eq!(&breakpoints, &[0, 1, 2, 3, 4, 5, 6, 10]);
```

Segment a Latin1 byte string:

```rust
use icu::segmenter::GraphemeClusterSegmenter;
let segmenter = GraphemeClusterSegmenter::new();

let breakpoints: Vec<usize> =
    segmenter.segment_latin1(b"Hello World").collect();
assert_eq!(&breakpoints, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
```

Successive boundaries can be used to retrieve the grapheme clusters.
In particular, the first boundary is always 0, and the last one is the
length of the segmented text in code units.

```rust
# use icu::segmenter::GraphemeClusterSegmenter;
# let segmenter =
#     GraphemeClusterSegmenter::new();
use itertools::Itertools;
let text = "मांजर";
let grapheme_clusters: Vec<&str> = segmenter
    .segment_str(text)
    .tuple_windows()
    .map(|(i, j)| &text[i..j])
    .collect();
assert_eq!(&grapheme_clusters, &["मां", "ज", "र"]);
```

This segmenter applies all rules provided to the constructor.
Thus, if the data supplied by the provider comprises all
[grapheme cluster boundary rules][Rules] from Unicode Standard Annex #29,
_Unicode Text Segmentation_, which is the case of default data
(both test data and data produced by `icu_provider_source`), the `segment_*`
functions return extended grapheme cluster boundaries, as opposed to
legacy grapheme cluster boundaries.  See [_Section 3, Grapheme Cluster
Boundaries_][GC], and [_Table 1a, Sample Grapheme Clusters_][Sample_GC],
in Unicode Standard Annex #29, _Unicode Text Segmentation_.

[Rules]: https://www.unicode.org/reports/tr29/#Grapheme_Cluster_Boundary_Rules
[GC]: https://www.unicode.org/reports/tr29/#Grapheme_Cluster_Boundaries
[Sample_GC]: https://www.unicode.org/reports/tr29/#Table_Sample_Grapheme_Clusters

```rust
use icu::segmenter::GraphemeClusterSegmenter;
let segmenter =
    GraphemeClusterSegmenter::new();

// நி (TAMIL LETTER NA, TAMIL VOWEL SIGN I) is an extended grapheme cluster,
// but not a legacy grapheme cluster.
let ni = "நி";
let egc_boundaries: Vec<usize> = segmenter.segment_str(ni).collect();
assert_eq!(&egc_boundaries, &[0, ni.len()]);
```

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> GraphemeClusterSegmenterBorrowed<'static>` - Constructs a [`GraphemeClusterSegmenterBorrowed`] with an invariant locale from compiled data.
- `fn try_new_unstable<D>(provider: &D) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> GraphemeClusterSegmenterBorrowed` - Constructs a borrowed version of this type for more efficient querying.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::grapheme::GraphemeClusterSegmenterBorrowed

*Struct*

Segments a string into grapheme clusters (borrowed version).

See [`GraphemeClusterSegmenter`] for examples.

**Generic Parameters:**
- 'data

**Tuple Struct**: `()`

**Methods:**

- `fn segment_str<'s>(self: Self, input: &'s str) -> GraphemeClusterBreakIterator<'data, 's, Utf8>` - Creates a grapheme cluster break iterator for an `str` (a UTF-8 string).
- `fn segment_utf8<'s>(self: Self, input: &'s [u8]) -> GraphemeClusterBreakIterator<'data, 's, PotentiallyIllFormedUtf8>` - Creates a grapheme cluster break iterator for a potentially ill-formed UTF8 string
- `fn segment_latin1<'s>(self: Self, input: &'s [u8]) -> GraphemeClusterBreakIterator<'data, 's, Latin1>` - Creates a grapheme cluster break iterator for a Latin-1 (8-bit) string.
- `fn segment_utf16<'s>(self: Self, input: &'s [u16]) -> GraphemeClusterBreakIterator<'data, 's, Utf16>` - Creates a grapheme cluster break iterator for a UTF-16 string.
- `fn static_to_owned(self: Self) -> GraphemeClusterSegmenter` - Cheaply converts a [`GraphemeClusterSegmenterBorrowed<'static>`] into a [`GraphemeClusterSegmenter`].

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



