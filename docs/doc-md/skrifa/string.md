**skrifa > string**

# Module: string

## Contents

**Structs**

- [`Chars`](#chars) - Iterator over the characters of a string.
- [`LocalizedString`](#localizedstring) - String containing a name or other font metadata in a specific language.
- [`LocalizedStrings`](#localizedstrings) - Iterator over a collection of localized strings for a specific identifier.

---

## skrifa::string::Chars

*Struct*

Iterator over the characters of a string.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## skrifa::string::LocalizedString

*Struct*

String containing a name or other font metadata in a specific language.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(name: &Name<'a>, record: &NameRecord) -> Self`
- `fn language(self: &Self) -> Option<&str>` - Returns the BCP-47 language identifier for the localized string.
- `fn chars(self: &Self) -> Chars<'a>` - Returns an iterator over the characters of the localized string.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## skrifa::string::LocalizedStrings

*Struct*

Iterator over a collection of localized strings for a specific identifier.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(font: &FontRef<'a>, id: StringId) -> Self` - Creates a new localized string iterator from the given font and string identifier.
- `fn id(self: &Self) -> StringId` - Returns the informational string identifier for this iterator.
- `fn english_or_first(self: Self) -> Option<LocalizedString<'a>>` - Returns the best available English string or the first string in the sequence.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



