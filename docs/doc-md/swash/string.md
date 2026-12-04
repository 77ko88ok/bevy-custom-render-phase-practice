**swash > string**

# Module: string

## Contents

**Structs**

- [`Chars`](#chars) - Iterator over the characters in a localized string.
- [`LocalizedString`](#localizedstring) - Represents a single localized string in a font.
- [`LocalizedStrings`](#localizedstrings) - Iterator over a collection of localized strings.

**Enums**

- [`StringId`](#stringid) - Identifier for well-known localized strings in a font.

---

## swash::string::Chars

*Struct*

Iterator over the characters in a localized string.

**Generic Parameters:**
- 'a

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## swash::string::LocalizedString

*Struct*

Represents a single localized string in a font.

Localized strings contain an [identifier](StringId) that describes the
content of the string (such as family name, copyright notice, sample text, etc),
a language that specifies the audience for which the string is intended and
some encoded data containing the value of the string. A string with a
particular identifier can appear multiple times in a font with various
languages and encodings.

**Generic Parameters:**
- 'a

**Methods:**

- `fn id(self: &Self) -> StringId` - Returns the string identifier.
- `fn language(self: &Self) -> &str` - Returns the language of the string.
- `fn is_unicode(self: &Self) -> bool` - Returns true if the encoding for the string is unicode.
- `fn is_decodable(self: &Self) -> bool` - Returns true if the string can be decoded.
- `fn chars(self: &Self) -> Chars<'a>` - Returns an iterator over the sequence of characters representing the

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## swash::string::LocalizedStrings

*Struct*

Iterator over a collection of localized strings.

**Generic Parameters:**
- 'a

**Methods:**

- `fn find_by_id(self: &Self, id: StringId, language: Option<&str>) -> Option<LocalizedString<'a>>` - Searches for a string with the specified identifier, and if specified,

**Traits:** Copy

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Iterator**
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## swash::string::StringId

*Enum*

Identifier for well-known localized strings in a font.

**Variants:**
- `Copyright`
- `Family`
- `SubFamily`
- `UniqueId`
- `Full`
- `Version`
- `PostScript`
- `Trademark`
- `Manufacturer`
- `Designer`
- `Description`
- `VendorUrl`
- `DesignerUrl`
- `License`
- `LicenseUrl`
- `TypographicFamily`
- `TypographicSubFamily`
- `CompatibleFull`
- `SampleText`
- `PostScriptCid`
- `WwsFamily`
- `WwsSubFamily`
- `LightBackgroundPalette`
- `DarkBackgroundPalette`
- `VariationsPostScriptNamePrefix`
- `Other(u16)`

**Methods:**

- `fn from_raw(value: u16) -> Self`
- `fn to_raw(self: Self) -> u16`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



