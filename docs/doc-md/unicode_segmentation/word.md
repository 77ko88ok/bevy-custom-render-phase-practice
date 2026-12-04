**unicode_segmentation > word**

# Module: word

## Contents

**Structs**

- [`UWordBoundIndices`](#uwordboundindices) - External iterator for word boundaries and byte offsets.
- [`UWordBounds`](#uwordbounds) - External iterator for a string's
- [`UnicodeWordIndices`](#unicodewordindices) - An iterator over the substrings of a string which, after splitting the string on
- [`UnicodeWords`](#unicodewords) - An iterator over the substrings of a string which, after splitting the string on

---

## unicode_segmentation::word::UWordBoundIndices

*Struct*

External iterator for word boundaries and byte offsets.

This struct is created by the [`split_word_bound_indices`] method on the
[`UnicodeSegmentation`] trait. See its documentation for more.

[`split_word_bound_indices`]: trait.UnicodeSegmentation.html#tymethod.split_word_bound_indices
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Methods:**

- `fn as_str(self: &Self) -> &'a str` - View the underlying data (the part yet to be iterated) as a slice of the original string.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<(usize, &'a str)>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(usize, &'a str)>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## unicode_segmentation::word::UWordBounds

*Struct*

External iterator for a string's
[word boundaries](http://www.unicode.org/reports/tr29/#Word_Boundaries).

This struct is created by the [`split_word_bounds`] method on the [`UnicodeSegmentation`]
trait. See its documentation for more.

[`split_word_bounds`]: trait.UnicodeSegmentation.html#tymethod.split_word_bounds
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Methods:**

- `fn as_str(self: &Self) -> &'a str` - View the underlying data (the part yet to be iterated) as a slice of the original string.

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<&'a str>`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn next(self: & mut Self) -> Option<&'a str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## unicode_segmentation::word::UnicodeWordIndices

*Struct*

An iterator over the substrings of a string which, after splitting the string on
[word boundaries](http://www.unicode.org/reports/tr29/#Word_Boundaries),
contain any characters with the
[Alphabetic](http://unicode.org/reports/tr44/#Alphabetic)
property, or with
[General_Category=Number](http://unicode.org/reports/tr44/#General_Category_Values).
This iterator also provides the byte offsets for each substring.

This struct is created by the [`unicode_word_indices`] method on the [`UnicodeSegmentation`] trait. See
its documentation for more.

[`unicode_word_indices`]: trait.UnicodeSegmentation.html#tymethod.unicode_word_indices
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## unicode_segmentation::word::UnicodeWords

*Struct*

An iterator over the substrings of a string which, after splitting the string on
[word boundaries](http://www.unicode.org/reports/tr29/#Word_Boundaries),
contain any characters with the
[Alphabetic](http://unicode.org/reports/tr44/#Alphabetic)
property, or with
[General_Category=Number](http://unicode.org/reports/tr44/#General_Category_Values).

This struct is created by the [`unicode_words`] method on the [`UnicodeSegmentation`] trait. See
its documentation for more.

[`unicode_words`]: trait.UnicodeSegmentation.html#tymethod.unicode_words
[`UnicodeSegmentation`]: trait.UnicodeSegmentation.html

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



