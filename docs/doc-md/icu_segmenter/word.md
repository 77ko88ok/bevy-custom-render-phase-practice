**icu_segmenter > word**

# Module: word

## Contents

**Structs**

- [`WordBreakInvariantOptions`](#wordbreakinvariantoptions) - Locale-independent options to tailor word breaking behavior
- [`WordBreakIterator`](#wordbreakiterator) - Implements the [`Iterator`] trait over the word boundaries of the given string.
- [`WordBreakIteratorWithWordType`](#wordbreakiteratorwithwordtype) - Word break iterator that also returns the word type
- [`WordBreakOptions`](#wordbreakoptions) - Options to tailor word breaking behavior.
- [`WordSegmenter`](#wordsegmenter) - Supports loading word break data, and creating word break iterators for different string
- [`WordSegmenterBorrowed`](#wordsegmenterborrowed) - Segments a string into words (borrowed version).

**Enums**

- [`WordType`](#wordtype) - The word type tag that is returned by [`WordBreakIterator::word_type()`].

---

## icu_segmenter::word::WordBreakInvariantOptions

*Struct*

Locale-independent options to tailor word breaking behavior

Currently empty but may grow in the future

**Methods:**

- `fn default() -> Self` - `const` version of [`Default::default`]

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::word::WordBreakIterator

*Struct*

Implements the [`Iterator`] trait over the word boundaries of the given string.

Lifetimes:

- `'l` = lifetime of the segmenter object from which this iterator was created
- `'s` = lifetime of the string being segmented

The [`Iterator::Item`] is an [`usize`] representing index of a code unit
_after_ the boundary (for a boundary at the end of text, this index is the length
of the [`str`] or array of code units).

For examples of use, see [`WordSegmenter`].

**Generic Parameters:**
- 'data
- 's
- Y

**Tuple Struct**: `()`

**Methods:**

- `fn word_type(self: &Self) -> WordType` - Returns the word type of the segment preceding the current boundary.
- `fn iter_with_word_type(self: Self) -> WordBreakIteratorWithWordType<'data, 's, Y>` - Returns an iterator over pairs of boundary position and word type.
- `fn is_word_like(self: &Self) -> bool` - Returns `true` when the segment preceding the current boundary is word-like,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## icu_segmenter::word::WordBreakIteratorWithWordType

*Struct*

Word break iterator that also returns the word type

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



## icu_segmenter::word::WordBreakOptions

*Struct*

Options to tailor word breaking behavior.

**Generic Parameters:**
- 'a

**Fields:**
- `content_locale: Option<&'a icu_locale_core::LanguageIdentifier>` - Content locale for word segmenter
- `invariant_options: WordBreakInvariantOptions` - Options independent of the locale

**Methods:**

- `fn default() -> Self` - `const` version of [`Default::default`]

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



## icu_segmenter::word::WordSegmenter

*Struct*

Supports loading word break data, and creating word break iterators for different string
encodings.

Most segmentation methods live on [`WordSegmenterBorrowed`], which can be obtained via
[`WordSegmenter::new_auto()`] (etc) or [`WordSegmenter::as_borrowed()`].

Word segmenter is currently compatible with [Unicode Standard Annex #29][UAX29]
(version 18.0.0)
.

[UAX29]: https://www.unicode.org/reports/tr29/tr29-47.html

# Content Locale

You can optionally provide a _content locale_ to the [`WordSegmenter`] constructor. If you
have information on the language of the text being segmented, providing this hint can
produce higher-quality results.

If you have a content locale, use [`WordBreakOptions`] and a constructor beginning with `try_new`.
If you do not have a content locale use [`WordBreakInvariantOptions`] and a constructor
beginning with `new`.

# Examples

Segment a string:

```rust
use icu::segmenter::WordSegmenter;

let segmenter = WordSegmenter::new_auto(Default::default());

let breakpoints: Vec<usize> =
    segmenter.segment_str("Hello World").collect();
assert_eq!(&breakpoints, &[0, 5, 6, 11]);
```

Segment a Latin1 byte string with a content locale:

```rust
use icu::locale::langid;
use icu::segmenter::WordSegmenter;
use icu::segmenter::options::WordBreakOptions;

let mut options = WordBreakOptions::default();
let langid = &langid!("en");
options.content_locale = Some(langid);
let segmenter = WordSegmenter::try_new_auto(options).unwrap();

let breakpoints: Vec<usize> = segmenter
    .as_borrowed()
    .segment_latin1(b"Hello World")
    .collect();
assert_eq!(&breakpoints, &[0, 5, 6, 11]);
```

Successive boundaries can be used to retrieve the segments.
In particular, the first boundary is always 0, and the last one is the
length of the segmented text in code units.

```rust
# use icu::segmenter::{WordSegmenter, options::WordBreakInvariantOptions};
# let segmenter = WordSegmenter::new_auto(WordBreakInvariantOptions::default());
use itertools::Itertools;
let text = "Mark’d ye his words?";
let segments: Vec<&str> = segmenter
    .segment_str(text)
    .tuple_windows()
    .map(|(i, j)| &text[i..j])
    .collect();
assert_eq!(
    &segments,
    &["Mark’d", " ", "ye", " ", "his", " ", "words", "?"]
);
```

Not all segments delimited by word boundaries are words; some are interword
segments such as spaces and punctuation.
The [`WordBreakIterator::word_type()`] of a boundary can be used to
classify the preceding segment; [`WordBreakIterator::iter_with_word_type()`]
associates each boundary with its status.
```rust
# use itertools::Itertools;
# use icu::segmenter::WordSegmenter;
# use icu::segmenter::options::{WordType, WordBreakInvariantOptions};
# let segmenter = WordSegmenter::new_auto(WordBreakInvariantOptions::default());
# let text = "Mark’d ye his words?";
let words: Vec<&str> = segmenter
    .segment_str(text)
    .iter_with_word_type()
    .tuple_windows()
    .filter(|(_, (_, segment_type))| segment_type.is_word_like())
    .map(|((i, _), (j, _))| &text[i..j])
    .collect();
assert_eq!(&words, &["Mark’d", "ye", "his", "words"]);
```

**Tuple Struct**: `()`

**Methods:**

- `fn new_dictionary(options: WordBreakInvariantOptions) -> WordSegmenterBorrowed<'static>` - Construct a [`WordSegmenter`] with an invariant locale and compiled dictionary data for
- `fn try_new_dictionary(options: WordBreakOptions) -> Result<Self, DataError>`
- `fn try_new_dictionary_unstable<D>(provider: &D, options: WordBreakOptions) -> Result<Self, DataError>` - A version of [`Self::new_dictionary`] that uses custom data provided by a [`DataProvider`].
- `fn new_for_non_complex_scripts(_options: WordBreakInvariantOptions) -> WordSegmenterBorrowed<'static>` - Construct a [`WordSegmenter`] with an invariant locale and no support for
- `fn try_new_for_non_complex_scripts(options: WordBreakOptions) -> Result<Self, DataError>`
- `fn try_new_for_non_complex_scripts_unstable<D>(provider: &D, options: WordBreakOptions) -> Result<Self, DataError>` - A version of [`Self::new_for_non_complex_scripts`] that uses custom data provided by a [`DataProvider`].
- `fn load_dictionary_unstable<D>(self: & mut Self, provider: &D) -> Result<(), DataError>` - Loads dictionary data for a [`WordSegmenter`] constructed with
- `fn as_borrowed(self: &Self) -> WordSegmenterBorrowed` - Constructs a borrowed version of this type for more efficient querying.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::word::WordSegmenterBorrowed

*Struct*

Segments a string into words (borrowed version).

See [`WordSegmenter`] for examples.

**Generic Parameters:**
- 'data

**Tuple Struct**: `()`

**Methods:**

- `fn load_dictionary(self: & mut Self)` - Loads dictionary data for a [`WordSegmenter`] constructed with
- `fn static_to_owned(self: Self) -> WordSegmenter` - Cheaply converts a [`WordSegmenterBorrowed<'static>`] into a [`WordSegmenter`].
- `fn segment_str<'s>(self: Self, input: &'s str) -> WordBreakIterator<'data, 's, Utf8>` - Creates a word break iterator for an `str` (a UTF-8 string).
- `fn segment_utf8<'s>(self: Self, input: &'s [u8]) -> WordBreakIterator<'data, 's, PotentiallyIllFormedUtf8>` - Creates a word break iterator for a potentially ill-formed UTF8 string
- `fn segment_latin1<'s>(self: Self, input: &'s [u8]) -> WordBreakIterator<'data, 's, Latin1>` - Creates a word break iterator for a Latin-1 (8-bit) string.
- `fn segment_utf16<'s>(self: Self, input: &'s [u16]) -> WordBreakIterator<'data, 's, Utf16>` - Creates a word break iterator for a UTF-16 string.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_segmenter::word::WordType

*Enum*

The word type tag that is returned by [`WordBreakIterator::word_type()`].

[`WordBreakIterator::word_type()`]: WordBreakIterator::word_type

**Variants:**
- `None` - No category tag.
- `Number` - Number category tag.
- `Letter` - Letter category tag, including CJK.

**Methods:**

- `fn is_word_like(self: &Self) -> bool` - Whether the segment is word-like; word-like segments include numbers, as

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



