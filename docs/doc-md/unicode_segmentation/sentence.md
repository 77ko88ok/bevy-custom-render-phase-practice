**unicode_segmentation > sentence**

# Module: sentence

## Contents

**Structs**

- [`USentenceBoundIndices`](#usentenceboundindices) - External iterator for sentence boundaries and byte offsets.
- [`USentenceBounds`](#usentencebounds) - External iterator for a string's
- [`UnicodeSentences`](#unicodesentences) - An iterator over the substrings of a string which, after splitting the string on

---

## unicode_segmentation::sentence::USentenceBoundIndices

*Struct*

External iterator for sentence boundaries and byte offsets.

This struct is created by the [`split_sentence_bound_indices`] method on the
[`UnicodeSegmentation`] trait. See its documentation for more.

[`split_sentence_bound_indices`]: trait.UnicodeSegmentation.html#tymethod.split_sentence_bound_indices
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, &'a str)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## unicode_segmentation::sentence::USentenceBounds

*Struct*

External iterator for a string's
[sentence boundaries](http://www.unicode.org/reports/tr29/#Sentence_Boundaries).

This struct is created by the [`split_sentence_bounds`] method on the [`UnicodeSegmentation`]
trait. See its documentation for more.

[`split_sentence_bounds`]: trait.UnicodeSegmentation.html#tymethod.split_sentence_bounds
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn next(self: & mut Self) -> Option<&'a str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## unicode_segmentation::sentence::UnicodeSentences

*Struct*

An iterator over the substrings of a string which, after splitting the string on
[sentence boundaries](http://www.unicode.org/reports/tr29/#Sentence_Boundaries),
contain any characters with the
[Alphabetic](http://unicode.org/reports/tr44/#Alphabetic)
property, or with
[General_Category=Number](http://unicode.org/reports/tr44/#General_Category_Values).

This struct is created by the [`unicode_sentences`] method on the [`UnicodeSegmentation`]
trait. See its documentation for more.

[`unicode_sentences`]: trait.UnicodeSegmentation.html#tymethod.unicode_sentences
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a str>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



