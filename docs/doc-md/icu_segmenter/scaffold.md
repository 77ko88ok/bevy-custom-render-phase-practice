**icu_segmenter > scaffold**

# Module: scaffold

## Contents

**Structs**

- [`Latin1`](#latin1) - [`RuleBreakType`] for Latin-1 strings
- [`PotentiallyIllFormedUtf8`](#potentiallyillformedutf8) - [`RuleBreakType`] for potentially ill-formed UTF-8 strings
- [`Utf16`](#utf16) - [`RuleBreakType`] for UTF-16 strings
- [`Utf8`](#utf8) - [`RuleBreakType`] for UTF-8 strings

**Traits**

- [`LineBreakType`](#linebreaktype) - A trait allowing for `LineBreakIterator` to be generalized to multiple string iteration methods.
- [`RuleBreakType`](#rulebreaktype) - A trait allowing for `RuleBreakIterator` to be generalized to multiple string
- [`WordBreakType`](#wordbreaktype) - A trait allowing for [`WordBreakIterator`](crate::iterators::WordBreakIterator) to be generalized to multiple

---

## icu_segmenter::scaffold::Latin1

*Struct*

[`RuleBreakType`] for Latin-1 strings

**Unit Struct**

**Traits:** RuleBreakType, LineBreakType, WordBreakType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::scaffold::LineBreakType

*Trait*

A trait allowing for `LineBreakIterator` to be generalized to multiple string iteration methods.

This is implemented by ICU4X for several common string types.

<div class="stab unstable">
🚫 This trait is sealed; it cannot be implemented by user code. If an API requests an item that implements this
trait, please consider using a type from the implementors listed below.
</div>



## icu_segmenter::scaffold::PotentiallyIllFormedUtf8

*Struct*

[`RuleBreakType`] for potentially ill-formed UTF-8 strings

**Unit Struct**

**Traits:** WordBreakType, RuleBreakType, LineBreakType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::scaffold::RuleBreakType

*Trait*

A trait allowing for `RuleBreakIterator` to be generalized to multiple string
encoding methods and granularity such as grapheme cluster, word, etc.

<div class="stab unstable">
🚫 This trait is sealed; it cannot be implemented by user code. If an API requests an item that implements this
trait, please consider using a type from the implementors listed below.
</div>

**Methods:**

- `IterAttr`: The iterator over characters.
- `CharType`: The character type.



## icu_segmenter::scaffold::Utf16

*Struct*

[`RuleBreakType`] for UTF-16 strings

**Unit Struct**

**Traits:** WordBreakType, RuleBreakType, LineBreakType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::scaffold::Utf8

*Struct*

[`RuleBreakType`] for UTF-8 strings

**Unit Struct**

**Traits:** WordBreakType, LineBreakType, RuleBreakType

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_segmenter::scaffold::WordBreakType

*Trait*

A trait allowing for [`WordBreakIterator`](crate::iterators::WordBreakIterator) to be generalized to multiple
string iteration methods.

This is implemented by ICU4X for several common string types.

<div class="stab unstable">
🚫 This trait is sealed; it cannot be implemented by user code. If an API requests an item that implements this
trait, please consider using a type from the implementors listed below.
</div>



