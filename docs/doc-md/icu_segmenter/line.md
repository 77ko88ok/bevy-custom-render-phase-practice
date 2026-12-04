**icu_segmenter > line**

# Module: line

## Contents

**Structs**

- [`LineBreakIterator`](#linebreakiterator) - Implements the [`Iterator`] trait over the line break opportunities of the given string.
- [`LineBreakOptions`](#linebreakoptions) - Options to tailor line-breaking behavior.
- [`LineSegmenter`](#linesegmenter) - Supports loading line break data, and creating line break iterators for different string
- [`LineSegmenterBorrowed`](#linesegmenterborrowed) - Segments a string into lines (borrowed version).

**Enums**

- [`LineBreakStrictness`](#linebreakstrictness) - An enum specifies the strictness of line-breaking rules. It can be passed as
- [`LineBreakWordOption`](#linebreakwordoption) - An enum specifies the line break opportunities between letters. It can be

---

## icu_segmenter::line::LineBreakIterator

*Struct*

Implements the [`Iterator`] trait over the line break opportunities of the given string.

Lifetimes:

- `'l` = lifetime of the [`LineSegmenter`] object from which this iterator was created
- `'s` = lifetime of the string being segmented

The [`Iterator::Item`] is an [`usize`] representing index of a code unit
_after_ the break (for a break at the end of text, this index is the length
of the [`str`] or array of code units).

For examples of use, see [`LineSegmenter`].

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



## icu_segmenter::line::LineBreakOptions

*Struct*

Options to tailor line-breaking behavior.

**Generic Parameters:**
- 'a

**Fields:**
- `strictness: Option<LineBreakStrictness>` - Strictness of line-breaking rules. See [`LineBreakStrictness`].
- `word_option: Option<LineBreakWordOption>` - Line break opportunities between letters. See [`LineBreakWordOption`].
- `content_locale: Option<&'a icu_locale_core::LanguageIdentifier>` - Content locale for line segmenter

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



## icu_segmenter::line::LineBreakStrictness

*Enum*

An enum specifies the strictness of line-breaking rules. It can be passed as
an argument when creating a line segmenter.

Each enum value has the same meaning with respect to the `line-break`
property values in the CSS Text spec. See the details in
<https://drafts.csswg.org/css-text-3/#line-break-property>.

**Variants:**
- `Loose` - Breaks text using the least restrictive set of line-breaking rules.
- `Normal` - Breaks text using the most common set of line-breaking rules.
- `Strict` - Breaks text using the most stringent set of line-breaking rules.
- `Anywhere` - Breaks text assuming there is a soft wrap opportunity around every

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



## icu_segmenter::line::LineBreakWordOption

*Enum*

An enum specifies the line break opportunities between letters. It can be
passed as an argument when creating a line segmenter.

Each enum value has the same meaning with respect to the `word-break`
property values in the CSS Text spec. See the details in
<https://drafts.csswg.org/css-text-3/#word-break-property>

**Variants:**
- `Normal` - Words break according to their customary rules. See the details in
- `BreakAll` - Breaking is allowed within "words".
- `KeepAll` - Breaking is forbidden within "word".

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## icu_segmenter::line::LineSegmenter

*Struct*

Supports loading line break data, and creating line break iterators for different string
encodings.

Most segmentation methods live on [`LineSegmenterBorrowed`], which can be obtained via
[`LineSegmenter::new_auto()`] (etc) or [`LineSegmenter::as_borrowed()`].

The segmenter returns mandatory breaks (as defined by [definition LD7][LD7] of
Unicode Standard Annex #14, _Unicode Line Breaking Algorithm_) as well as
line break opportunities ([definition LD3][LD3]).
It does not distinguish them.  Callers requiring that distinction can check
the `Line_Break` property of the code point preceding the break against those
listed in rules [LB4][LB4] and [LB5][LB5], special-casing the end of text
according to [LB3][LB3].

For consistency with the grapheme, word, and sentence segmenters, there is
always a breakpoint returned at index 0, but this breakpoint is not a
meaningful line break opportunity.

Line segmenter is currently compatible with [Unicode Standard Annex #14][UAX14] (version 15.1.0).
The `*_17_*` constructors, which require the `unstable` Cargo feature, implement version 17.0.0.
The `*_neo_*` constructors, which require the `unstable` Cargo feature, implement version
18.0.0
.

[UAX14]: https://www.unicode.org/reports/tr14/tr14-55.html

[LD3]: https://www.unicode.org/reports/tr14/#LD3
[LD7]: https://www.unicode.org/reports/tr14/#LD7
[LB3]: https://www.unicode.org/reports/tr14/#LB3
[LB4]: https://www.unicode.org/reports/tr14/#LB4
[LB5]: https://www.unicode.org/reports/tr14/#LB5

```rust
# use icu::segmenter::LineSegmenter;
#
# let segmenter = LineSegmenter::new_auto(Default::default());
#
let text = "Summary\r\nThis annex…";
let breakpoints: Vec<usize> = segmenter.segment_str(text).collect();
// 9 and 22 are mandatory breaks, 14 is a line break opportunity.
assert_eq!(&breakpoints, &[0, 9, 14, 22]);

// There is a break opportunity between emoji, but not within the ZWJ sequence 🏳️‍🌈.
let flag_equation = "🏳️➕🌈🟰🏳️\u{200D}🌈";
let possible_first_lines: Vec<&str> =
    segmenter.segment_str(flag_equation).skip(1).map(|i| &flag_equation[..i]).collect();
assert_eq!(
    &possible_first_lines,
    &[
        "🏳️",
        "🏳️➕",
        "🏳️➕🌈",
        "🏳️➕🌈🟰",
        "🏳️➕🌈🟰🏳️‍🌈"
    ]
);
```

# Examples

Segment a string with default options:

```rust
use icu::segmenter::LineSegmenter;

let segmenter = LineSegmenter::new_auto(Default::default());

let breakpoints: Vec<usize> =
    segmenter.segment_str("Hello World").collect();
assert_eq!(&breakpoints, &[0, 6, 11]);
```

Segment a string with CSS option overrides:

```rust
use icu::segmenter::LineSegmenter;
use icu::segmenter::options::{
    LineBreakOptions, LineBreakStrictness, LineBreakWordOption,
};

let mut options = LineBreakOptions::default();
options.strictness = Some(LineBreakStrictness::Strict);
options.word_option = Some(LineBreakWordOption::BreakAll);
options.content_locale = None;
let segmenter = LineSegmenter::new_auto(options);

let breakpoints: Vec<usize> =
    segmenter.segment_str("Hello World").collect();
assert_eq!(&breakpoints, &[0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11]);
```

Segment a Latin1 byte string:

```rust
use icu::segmenter::LineSegmenter;

let segmenter = LineSegmenter::new_auto(Default::default());

let breakpoints: Vec<usize> =
    segmenter.segment_latin1(b"Hello World").collect();
assert_eq!(&breakpoints, &[0, 6, 11]);
```

Separate mandatory breaks from the break opportunities:

```rust
use icu::properties::{CodePointMapData, props::LineBreak};
use icu::segmenter::LineSegmenter;

# let segmenter = LineSegmenter::new_auto(Default::default());
#
let text = "Summary\r\nThis annex…";

let mandatory_breaks: Vec<usize> = segmenter
    .segment_str(text)
    .filter(|&i| {
        text[..i].chars().next_back().is_some_and(|c| {
            matches!(
                CodePointMapData::<LineBreak>::new().get(c),
                LineBreak::MandatoryBreak
                    | LineBreak::CarriageReturn
                    | LineBreak::LineFeed
                    | LineBreak::NextLine
            ) || i == text.len()
        })
    })
    .collect();
assert_eq!(&mandatory_breaks, &[9, 22]);
```

**Tuple Struct**: `()`

**Methods:**

- `fn new_dictionary(options: LineBreakOptions) -> LineSegmenterBorrowed<'static>` - Constructs a [`LineSegmenter`] with an invariant locale, custom [`LineBreakOptions`], and
- `fn try_new_dictionary_unstable<D>(provider: &D, options: LineBreakOptions) -> Result<Self, DataError>` - A version of [`Self::new_dictionary`] that uses custom data provided by a [`DataProvider`].
- `fn new_for_non_complex_scripts(options: LineBreakOptions) -> LineSegmenterBorrowed<'static>` - Constructs a [`LineSegmenter`] with an invariant locale, custom [`LineBreakOptions`], and
- `fn try_new_for_non_complex_scripts_unstable<D>(provider: &D, options: LineBreakOptions) -> Result<Self, DataError>` - A version of [`Self::new_for_non_complex_scripts`] that uses custom data provided by a [`DataProvider`].
- `fn load_dictionary_unstable<D>(self: & mut Self, provider: &D) -> Result<(), DataError>` - Loads dictionary data for a [`LineSegmenter`] constructed with
- `fn as_borrowed(self: &Self) -> LineSegmenterBorrowed` - Constructs a borrowed version of this type for more efficient querying.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::line::LineSegmenterBorrowed

*Struct*

Segments a string into lines (borrowed version).

See [`LineSegmenter`] for examples.

**Generic Parameters:**
- 'data

**Tuple Struct**: `()`

**Methods:**

- `fn segment_str<'s>(self: Self, input: &'s str) -> LineBreakIterator<'data, 's, Utf8>` - Creates a line break iterator for an `str` (a UTF-8 string).
- `fn segment_utf8<'s>(self: Self, input: &'s [u8]) -> LineBreakIterator<'data, 's, PotentiallyIllFormedUtf8>` - Creates a line break iterator for a potentially ill-formed UTF8 string
- `fn segment_latin1<'s>(self: Self, input: &'s [u8]) -> LineBreakIterator<'data, 's, Latin1>` - Creates a line break iterator for a Latin-1 (8-bit) string.
- `fn segment_utf16<'s>(self: Self, input: &'s [u16]) -> LineBreakIterator<'data, 's, Utf16>` - Creates a line break iterator for a UTF-16 string.
- `fn load_dictionary(self: & mut Self)` - Loads dictionary data for a [`LineSegmenter`] constructed with
- `fn static_to_owned(self: Self) -> LineSegmenter` - Cheaply converts a [`LineSegmenterBorrowed<'static>`] into a [`LineSegmenter`].

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



