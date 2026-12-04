**icu_properties > code_point_set**

# Module: code_point_set

## Contents

**Structs**

- [`CodePointSetData`](#codepointsetdata) - A set of Unicode code points. Access its data via the borrowed version,
- [`CodePointSetDataBorrowed`](#codepointsetdataborrowed) - A borrowed wrapper around code point set data, returned by

**Traits**

- [`BinaryProperty`](#binaryproperty) - A binary Unicode character property.

---

## icu_properties::code_point_set::BinaryProperty

*Trait*

A binary Unicode character property.

The descriptions of most properties are taken from [`TR44`], the documentation for the
Unicode Character Database.  Some properties are instead defined in [`TR18`], the
documentation for Unicode regular expressions. In particular, Annex C of this document
defines properties for POSIX compatibility.

<div class="stab unstable">
🚫 This trait is sealed; it cannot be implemented by user code. If an API requests an item that implements this
trait, please consider using a type from the implementors listed below.
</div>

[`TR44`]: https://www.unicode.org/reports/tr44
[`TR18`]: https://www.unicode.org/reports/tr18

**Methods:**

- `NAME`: The name of this property
- `SHORT_NAME`: The abbreviated name of this property, if it exists, otherwise the name
- `for_char`: Convenience method for `CodePointSetData::new().contains(ch)`



## icu_properties::code_point_set::CodePointSetData

*Struct*

A set of Unicode code points. Access its data via the borrowed version,
[`CodePointSetDataBorrowed`].

# Example
```rust
use icu::properties::CodePointSetData;
use icu::properties::props::Alphabetic;

let alphabetic = CodePointSetData::new::<Alphabetic>();

assert!(!alphabetic.contains('3'));
assert!(!alphabetic.contains('੩'));  // U+0A69 GURMUKHI DIGIT THREE
assert!(alphabetic.contains('A'));
assert!(alphabetic.contains('Ä'));  // U+00C4 LATIN CAPITAL LETTER A WITH DIAERESIS
```

**Methods:**

- `fn new_for_ecma262(prop: &[u8]) -> Option<crate::CodePointSetDataBorrowed<'static>>` - Returns a type capable of looking up values for a property specified as a string, as long as it is a
- `fn try_new_for_ecma262_unstable<P>(provider: &P, prop: &[u8]) -> Option<Result<Self, DataError>>` - A version of [`Self::new_for_ecma262`] that uses custom data provided by a [`DataProvider`].
- `fn new<P>() -> CodePointSetDataBorrowed<'static>` - Creates a new [`CodePointSetDataBorrowed`] for a [`BinaryProperty`].
- `fn try_new_unstable<P, impl DataProvider<P::DataMarker> + ?Sized>(provider: &impl Trait) -> Result<CodePointSetData, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> CodePointSetDataBorrowed` - Construct a borrowed version of this type that can be queried.
- `fn from_code_point_inversion_list(set: CodePointInversionList<'static>) -> Self` - Construct a new owned [`CodePointInversionList`]
- `fn as_code_point_inversion_list(self: &Self) -> Option<&CodePointInversionList>` - Convert this type to a [`CodePointInversionList`] as a borrowed value.
- `fn to_code_point_inversion_list(self: &Self) -> CodePointInversionList` - Convert this type to a [`CodePointInversionList`], borrowing if possible,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::code_point_set::CodePointSetDataBorrowed

*Struct*

A borrowed wrapper around code point set data, returned by
[`CodePointSetData::as_borrowed()`]. More efficient to query.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new<P>() -> Self` - Creates a new [`CodePointSetData`] for a [`BinaryProperty`].
- `fn static_to_owned(self: Self) -> CodePointSetData` - Cheaply converts a [`CodePointSetDataBorrowed<'static>`] into a [`CodePointSetData`].
- `fn contains(self: Self, ch: char) -> bool` - Check if the set contains a character
- `fn contains32(self: Self, ch: u32) -> bool` - See [`Self::contains`].
- `fn iter_ranges(self: Self) -> impl Trait` - included in the [`CodePointSetData`]
- `fn iter_ranges_complemented(self: Self) -> impl Trait` - *not* included in the [`CodePointSetData`]

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



