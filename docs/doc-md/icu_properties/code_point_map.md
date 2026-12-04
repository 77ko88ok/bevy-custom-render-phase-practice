**icu_properties > code_point_map**

# Module: code_point_map

## Contents

**Structs**

- [`CodePointMapData`](#codepointmapdata) - A wrapper around code point map data.
- [`CodePointMapDataBorrowed`](#codepointmapdataborrowed) - A borrowed wrapper around code point set data, returned by

**Traits**

- [`EnumeratedProperty`](#enumeratedproperty) - A Unicode character property that assigns a value to each code point.

---

## icu_properties::code_point_map::CodePointMapData

*Struct*

A wrapper around code point map data.

It is returned by APIs that return Unicode
property data in a map-like form, ex: enumerated property value data keyed
by code point. Access its data via the borrowed version,
[`CodePointMapDataBorrowed`].

**Generic Parameters:**
- T

**Methods:**

- `fn new() -> CodePointMapDataBorrowed<'static, T>` - Creates a new [`CodePointMapData`] for a [`EnumeratedProperty`].
- `fn try_new_unstable<impl DataProvider<T::DataMarker> + ?Sized>(provider: &impl Trait) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> CodePointMapDataBorrowed<T>` - Construct a borrowed version of this type that can be queried.
- `fn from_code_point_trie(trie: CodePointTrie<'static, T>) -> Self` - Construct a new one an owned [`CodePointTrie`]
- `fn as_code_point_trie(self: &Self) -> Option<&CodePointTrie<T>>` - Convert this type to a [`CodePointTrie`] as a borrowed value.
- `fn to_code_point_trie(self: &Self) -> CodePointTrie<T>` - Convert this type to a [`CodePointTrie`], borrowing if possible,

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::code_point_map::CodePointMapDataBorrowed

*Struct*

A borrowed wrapper around code point set data, returned by
[`CodePointSetData::as_borrowed()`]. More efficient to query.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn iter_ranges_for_group(self: Self, group: GeneralCategoryGroup) -> impl Trait` - Yields an [`Iterator`] returning ranges of consecutive code points that
- `fn get(self: Self, ch: char) -> T` - Get the value this map has associated with code point `ch`
- `fn get32(self: Self, ch: u32) -> T` - See [`Self::get`].
- `fn iter_ranges(self: Self) -> impl Trait` - Yields an [`Iterator`] returning ranges of consecutive code points that
- `fn iter_ranges_for_value(self: Self, val: T) -> impl Trait` - Yields an [`Iterator`] returning ranges of consecutive code points that
- `fn iter_ranges_for_value_complemented(self: Self, val: T) -> impl Trait` - Yields an [`Iterator`] returning ranges of consecutive code points that
- `fn new() -> Self` - Creates a new [`CodePointMapDataBorrowed`] for a [`EnumeratedProperty`].
- `fn static_to_owned(self: Self) -> CodePointMapData<T>` - Cheaply converts a [`CodePointMapDataBorrowed<'static>`] into a [`CodePointMapData`].

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## icu_properties::code_point_map::EnumeratedProperty

*Trait*

A Unicode character property that assigns a value to each code point.

The descriptions of most properties are taken from [`TR44`], the documentation for the
Unicode Character Database.

<div class="stab unstable">
🚫 This trait is sealed; it cannot be implemented by user code. If an API requests an item that implements this
trait, please consider using a type from the implementors listed below.
</div>

[`TR44`]: https://www.unicode.org/reports/tr44

**Methods:**

- `NAME`: The name of this property
- `SHORT_NAME`: The abbreviated name of this property, if it exists, otherwise the name
- `for_char`: Convenience method for `CodePointMapData::new().get(ch)`



