**icu_segmenter > sentence**

# Module: sentence

## Contents

**Structs**

- [`SentenceBreakInvariantOptions`](#sentencebreakinvariantoptions) - Locale-independent options to tailor sentence breaking behavior
- [`SentenceBreakIterator`](#sentencebreakiterator) - Implements the [`Iterator`] trait over the sentence boundaries of the given string.
- [`SentenceBreakOptions`](#sentencebreakoptions) - Options to tailor sentence breaking behavior.
- [`SentenceSegmenter`](#sentencesegmenter) - Supports loading sentence break data, and creating sentence break iterators for different string
- [`SentenceSegmenterBorrowed`](#sentencesegmenterborrowed) - Segments a string into sentences (borrowed version).

---

## icu_segmenter::sentence::SentenceBreakInvariantOptions

*Struct*

Locale-independent options to tailor sentence breaking behavior

Currently empty but may grow in the future

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_segmenter::sentence::SentenceBreakIterator

*Struct*

Implements the [`Iterator`] trait over the sentence boundaries of the given string.

Lifetimes:

- `'data` = lifetime of the segmenter object from which this iterator was created
- `'s` = lifetime of the string being segmented

The [`Iterator::Item`] is an [`usize`] representing index of a code unit
_after_ the boundary (for a boundary at the end of text, this index is the length
of the [`str`] or array of code units).

For examples of use, see [`SentenceSegmenter`].

**Generic Parameters:**
- 'data
- 's
- Y

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## icu_segmenter::sentence::SentenceBreakOptions

*Struct*

Options to tailor sentence breaking behavior.

**Generic Parameters:**
- 'a

**Fields:**
- `content_locale: Option<&'a icu_locale_core::LanguageIdentifier>` - Content locale for sentence segmenter.
- `invariant_options: SentenceBreakInvariantOptions` - Options independent of the locale

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_segmenter::sentence::SentenceSegmenter

*Struct*

Supports loading sentence break data, and creating sentence break iterators for different string
encodings.

Most segmentation methods live on [`SentenceSegmenterBorrowed`], which can be obtained via
[`SentenceSegmenter::new()`] or [`SentenceSegmenter::as_borrowed()`].

Sentence segmenter is currently compatible with [Unicode Standard Annex #29][UAX29]
(version 18.0.0)
.

[UAX29]: https://www.unicode.org/reports/tr29/tr29-47.html

# Content Locale

You can optionally provide a _content locale_ to the [`SentenceSegmenter`] constructor. If you
have information on the language of the text being segmented, providing this hint can
produce higher-quality results.

If you have a content locale, use [`SentenceBreakOptions`] and a constructor begining with `new`.
If you do not have a content locale use [`SentenceBreakInvariantOptions`] and a constructor
beginning with `try_new`.

# Examples

Segment a string:

```rust
use icu::segmenter::SentenceSegmenter;

let segmenter = SentenceSegmenter::new(Default::default());

let breakpoints: Vec<usize> =
    segmenter.segment_str("Hello World").collect();
assert_eq!(&breakpoints, &[0, 11]);
```

Segment a Latin1 byte string with a content locale:

```rust
use icu::locale::langid;
use icu::segmenter::SentenceSegmenter;
use icu::segmenter::options::SentenceBreakOptions;

let mut options = SentenceBreakOptions::default();
let langid = &langid!("en");
options.content_locale = Some(langid);
let segmenter = SentenceSegmenter::try_new(options).unwrap();

let breakpoints: Vec<usize> = segmenter
    .as_borrowed()
    .segment_latin1(b"Hello World")
    .collect();
assert_eq!(&breakpoints, &[0, 11]);
```

Successive boundaries can be used to retrieve the sentences.
In particular, the first boundary is always 0, and the last one is the
length of the segmented text in code units.

```rust
# use icu::segmenter::{SentenceSegmenter, options::SentenceBreakInvariantOptions};
# let segmenter = SentenceSegmenter::new(SentenceBreakInvariantOptions::default());
use itertools::Itertools;
let text = "Ceci tuera cela. Le livre tuera l’édifice.";
let sentences: Vec<&str> = segmenter
    .segment_str(text)
    .tuple_windows()
    .map(|(i, j)| &text[i..j])
    .collect();
assert_eq!(
    &sentences,
    &["Ceci tuera cela. ", "Le livre tuera l’édifice."]
);
```

**Tuple Struct**: `()`

**Methods:**

- `fn new(_options: SentenceBreakInvariantOptions) -> SentenceSegmenterBorrowed<'static>` - Constructs a [`SentenceSegmenterBorrowed`] with an invariant locale and compiled data.
- `fn try_new(options: SentenceBreakOptions) -> Result<Self, DataError>` - Constructs a [`SentenceSegmenter`] for a given options and using compiled data.
- `fn try_new_unstable<D>(provider: &D, options: SentenceBreakOptions) -> Result<Self, DataError>` - A version of [`Self::try_new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> SentenceSegmenterBorrowed` - Constructs a borrowed version of this type for more efficient querying.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::sentence::SentenceSegmenterBorrowed

*Struct*

Segments a string into sentences (borrowed version).

See [`SentenceSegmenter`] for examples.

**Generic Parameters:**
- 'data

**Tuple Struct**: `()`

**Methods:**

- `fn static_to_owned(self: Self) -> SentenceSegmenter` - Cheaply converts a [`SentenceSegmenterBorrowed<'static>`] into a [`SentenceSegmenter`].
- `fn segment_str<'s>(self: Self, input: &'s str) -> SentenceBreakIterator<'data, 's, Utf8>` - Creates a sentence break iterator for an `str` (a UTF-8 string).
- `fn segment_utf8<'s>(self: Self, input: &'s [u8]) -> SentenceBreakIterator<'data, 's, PotentiallyIllFormedUtf8>` - Creates a sentence break iterator for a potentially ill-formed UTF8 string
- `fn segment_latin1<'s>(self: Self, input: &'s [u8]) -> SentenceBreakIterator<'data, 's, Latin1>` - Creates a sentence break iterator for a Latin-1 (8-bit) string.
- `fn segment_utf16<'s>(self: Self, input: &'s [u16]) -> SentenceBreakIterator<'data, 's, Utf16>` - Creates a sentence break iterator for a UTF-16 string.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



