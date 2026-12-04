**ron > error**

# Module: error

## Contents

**Structs**

- [`Position`](#position)
- [`Span`](#span) - Spans select a range of text between two positions.
- [`SpannedError`](#spannederror) - This type represents all possible errors that can occur when

**Enums**

- [`Error`](#error)

**Type Aliases**

- [`Result`](#result)
- [`SpannedResult`](#spannedresult)

---

## ron::error::Error

*Enum*

**Variants:**
- `Fmt`
- `Io(alloc::string::String)`
- `Message(alloc::string::String)`
- `Eof`
- `ExpectedArray`
- `ExpectedArrayEnd`
- `ExpectedAttribute`
- `ExpectedAttributeEnd`
- `ExpectedBoolean`
- `ExpectedComma`
- `ExpectedChar`
- `ExpectedByteLiteral`
- `ExpectedFloat`
- `FloatUnderscore`
- `ExpectedInteger`
- `ExpectedOption`
- `ExpectedOptionEnd`
- `ExpectedMap`
- `ExpectedMapColon`
- `ExpectedMapEnd`
- `ExpectedDifferentStructName{ expected: &'static str, found: alloc::string::String }`
- `ExpectedStructLike`
- `ExpectedNamedStructLike(&'static str)`
- `ExpectedStructLikeEnd`
- `ExpectedUnit`
- `ExpectedString`
- `ExpectedByteString`
- `ExpectedStringEnd`
- `ExpectedIdentifier`
- `InvalidEscape(&'static str)`
- `IntegerOutOfBounds`
- `InvalidIntegerDigit{ digit: char, base: u8 }`
- `NoSuchExtension(alloc::string::String)`
- `UnclosedBlockComment`
- `UnclosedLineComment`
- `UnderscoreAtBeginning`
- `UnexpectedChar(char)`
- `Utf8Error(core::Utf8Error)`
- `TrailingCharacters`
- `InvalidValueForType{ expected: alloc::string::String, found: alloc::string::String }`
- `ExpectedDifferentLength{ expected: alloc::string::String, found: usize }`
- `NoSuchEnumVariant{ expected: &'static [&'static str], found: alloc::string::String, outer: Option<alloc::string::String> }`
- `NoSuchStructField{ expected: &'static [&'static str], found: alloc::string::String, outer: Option<alloc::string::String> }`
- `MissingStructField{ field: &'static str, outer: Option<alloc::string::String> }`
- `DuplicateStructField{ field: &'static str, outer: Option<alloc::string::String> }`
- `InvalidIdentifier(alloc::string::String)`
- `SuggestRawIdentifier(alloc::string::String)`
- `ExpectedRawValue`
- `ExceededRecursionLimit`
- `ExpectedStructName(alloc::string::String)`
- `ExpectedRangeSyntax`

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(e: Utf8Error) -> Self`
- **From**
  - `fn from(e: SpannedError) -> Self`
- **Error**
  - `fn custom<T>(msg: T) -> Self`
  - `fn invalid_type(unexp: de::Unexpected, exp: &dyn de::Expected) -> Self`
  - `fn invalid_value(unexp: de::Unexpected, exp: &dyn de::Expected) -> Self`
  - `fn invalid_length(len: usize, exp: &dyn de::Expected) -> Self`
  - `fn unknown_variant(variant: &str, expected: &'static [&'static str]) -> Self`
  - `fn unknown_field(field: &str, expected: &'static [&'static str]) -> Self`
  - `fn missing_field(field: &'static str) -> Self`
  - `fn duplicate_field(field: &'static str) -> Self`
- **Error**
  - `fn custom<T>(msg: T) -> Self`
- **From**
  - `fn from(_: fmt::Error) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(e: io::Error) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## ron::error::Position

*Struct*

**Fields:**
- `line: usize`
- `col: usize`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## ron::error::Result

*Type Alias*: `core::result::Result<T, E>`



## ron::error::Span

*Struct*

Spans select a range of text between two positions.
Spans are used in [`SpannedError`] to indicate the start and end positions
of the parser cursor before and after it encountered an error in parsing.

**Fields:**
- `start: Position`
- `end: Position`

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## ron::error::SpannedError

*Struct*

This type represents all possible errors that can occur when
serializing or deserializing RON data.

**Fields:**
- `code: Error`
- `span: Span`

**Traits:** Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## ron::error::SpannedResult

*Type Alias*: `core::result::Result<T, SpannedError>`



