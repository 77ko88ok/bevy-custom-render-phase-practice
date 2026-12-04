**icu_locale_core > extensions > unicode > value**

# Module: extensions::unicode::value

## Contents

**Structs**

- [`Value`](#value) - A value used in a list of [`Keywords`](super::Keywords).

---

## icu_locale_core::extensions::unicode::value::Value

*Struct*

A value used in a list of [`Keywords`](super::Keywords).

The value has to be a sequence of one or more alphanumerical strings
separated by `-`.
Each part of the sequence has to be no shorter than three characters and no
longer than 8.


# Examples

```
use icu::locale::extensions::unicode::{Value, value};
use writeable::assert_writeable_eq;

assert_writeable_eq!(value!("gregory"), "gregory");
assert_writeable_eq!(
    "islamic-civil".parse::<Value>().unwrap(),
    "islamic-civil"
);

// The value "true" has the special, empty string representation
assert_eq!(value!("true").to_string(), "");
```

**Tuple Struct**: `()`

**Methods:**

- `fn try_from_str(s: &str) -> Result<Self, ParseError>` - A constructor which str slice, parses it and
- `fn try_from_utf8(code_units: &[u8]) -> Result<Self, ParseError>` - See [`Self::try_from_str`]
- `fn as_single_subtag(self: &Self) -> Option<&Subtag>` - Returns a reference to a single [`Subtag`] if the [`Value`] contains exactly one
- `fn into_single_subtag(self: Self) -> Option<Subtag>` - Destructs into a single [`Subtag`] if the [`Value`] contains exactly one
- `fn push_subtag(self: & mut Self, subtag: Subtag)` - Appends a subtag to the back of a [`Value`].
- `fn subtag_count(self: &Self) -> usize` - Returns the number of subtags in the [`Value`].
- `fn new_empty() -> Self` - Creates an empty [`Value`], which corresponds to a "true" value.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the Value has no subtags.
- `fn remove_subtag(self: & mut Self, idx: usize) -> Option<Subtag>` - Removes and returns the subtag at position `index` within the value,
- `fn get_subtag(self: &Self, idx: usize) -> Option<&Subtag>` - Returns a reference to a subtag at index.
- `fn from_vec_unchecked(input: Vec<Subtag>) -> Self` - A constructor which takes a pre-sorted list of [`Value`] elements.
- `fn to_string(self: &Self) -> $crate::_internal::String` - Converts the given value to a `String`.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(input: NumberingSystem) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: LineBreakStyle) -> $crate::extensions::unicode::Value`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(input: CurrencyFormatStyle) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: RegionOverride) -> $crate::extensions::unicode::Value`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **From**
  - `fn from(input: CurrencyType) -> Value`
- **From**
  - `fn from(input: SentenceBreakSupressions) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: CalendarAlgorithm) -> $crate::extensions::unicode::Value`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(input: &DictionaryBreakScriptExclusions) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: RegionalSubdivision) -> $crate::extensions::unicode::Value`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(input: &TimeZoneShortId) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: LineBreakWordHandling) -> $crate::extensions::unicode::Value`
- **PartialEq**
  - `fn eq(self: &Self, other: &&str) -> bool`
- **From**
  - `fn from(input: CollationType) -> $crate::extensions::unicode::Value`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **From**
  - `fn from(input: EmojiPresentationStyle) -> $crate::extensions::unicode::Value`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(input: DictionaryBreakScriptExclusions) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: CommonVariantType) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: TimeZoneShortId) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: MeasurementSystem) -> $crate::extensions::unicode::Value`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(input: CollationCaseFirst) -> $crate::extensions::unicode::Value`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **From**
  - `fn from(input: FirstDay) -> $crate::extensions::unicode::Value`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(input: MeasurementUnitOverride) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: &NumberingSystem) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: CollationNumericOrdering) -> $crate::extensions::unicode::Value`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> core::fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> writeable::LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
- **From**
  - `fn from(input: HourCycle) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: &RegionOverride) -> $crate::extensions::unicode::Value`
- **From**
  - `fn from(input: &CurrencyType) -> Value`
- **From**
  - `fn from(input: &RegionalSubdivision) -> $crate::extensions::unicode::Value`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



