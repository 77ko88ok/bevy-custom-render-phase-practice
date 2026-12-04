**icu_properties > emoji**

# Module: emoji

## Contents

**Structs**

- [`EmojiSetData`](#emojisetdata) - A wrapper around `UnicodeSet` data (characters and strings)
- [`EmojiSetDataBorrowed`](#emojisetdataborrowed) - A borrowed wrapper around code point set data, returned by

**Traits**

- [`EmojiSet`](#emojiset) - An Emoji set as defined by [`Unicode Technical Standard #51`](https://unicode.org/reports/tr51/#Emoji_Sets>).

---

## icu_properties::emoji::EmojiSet

*Trait*

An Emoji set as defined by [`Unicode Technical Standard #51`](https://unicode.org/reports/tr51/#Emoji_Sets>).

<div class="stab unstable">
🚫 This trait is sealed; it cannot be implemented by user code. If an API requests an item that implements this
trait, please consider using a type from the implementors listed below.
</div>

**Methods:**

- `NAME`: The name of this property
- `SHORT_NAME`: The abbreviated name of this property, if it exists, otherwise the name
- `for_char`: Convenience method for `EmojiSetData::new().contains(ch)`
- `for_str`: Convenience method for `EmojiSetData::new().contains_str(s)`



## icu_properties::emoji::EmojiSetData

*Struct*

A wrapper around `UnicodeSet` data (characters and strings)

**Methods:**

- `fn new<P>() -> EmojiSetDataBorrowed<'static>` - Creates a new [`EmojiSetDataBorrowed`] for a [`EmojiSet`].
- `fn try_new_unstable<P, impl DataProvider<P::DataMarker> + ?Sized>(provider: &impl Trait) -> Result<EmojiSetData, DataError>` - A version of `new()` that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> EmojiSetDataBorrowed` - Construct a borrowed version of this type that can be queried.
- `fn from_code_point_inversion_list_string_list(set: CodePointInversionListAndStringList<'static>) -> Self` - Construct a new owned [`CodePointInversionListAndStringList`]
- `fn as_code_point_inversion_list_string_list(self: &Self) -> Option<&CodePointInversionListAndStringList>` - Convert this type to a [`CodePointInversionListAndStringList`] as a borrowed value.
- `fn to_code_point_inversion_list_string_list(self: &Self) -> CodePointInversionListAndStringList` - Convert this type to a [`CodePointInversionListAndStringList`], borrowing if possible,

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::emoji::EmojiSetDataBorrowed

*Struct*

A borrowed wrapper around code point set data, returned by
[`EmojiSetData::as_borrowed()`]. More efficient to query.

**Generic Parameters:**
- 'a

**Methods:**

- `fn contains_str(self: Self, s: &str) -> bool` - Check if the set contains the string. Strings consisting of one character
- `fn contains_utf8(self: Self, s: &[u8]) -> bool` - See [`Self::contains_str`].
- `fn contains(self: Self, ch: char) -> bool` - Check if the set contains the code point.
- `fn contains32(self: Self, cp: u32) -> bool` - See [`Self::contains`].
- `fn new<P>() -> Self` - Creates a new [`EmojiSetDataBorrowed`] for a [`EmojiSet`].
- `fn static_to_owned(self: Self) -> EmojiSetData` - Cheaply converts a [`EmojiSetDataBorrowed<'static>`] into a [`EmojiSetData`].

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



