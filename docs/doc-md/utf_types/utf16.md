**utf_types > utf16**

# Module: utf16

## Contents

**Structs**

- [`Bmp`](#bmp) - A single-code-unit UTF-16 sequence representing a (non-surrogate)
- [`HighSurrogate`](#highsurrogate) - A high surrogate
- [`LowSurrogate`](#lowsurrogate) - A low surrogate
- [`Surrogate`](#surrogate) - A single surrogate code unit, which can be a high
- [`SurrogatePair`](#surrogatepair) - A two-code-unit UTF-16 sequence
- [`Utf16CodeUnitError`](#utf16codeuniterror) - A type for signaling UTF-16 errors.

**Enums**

- [`BmpOrSurrogate`](#bmporsurrogate) - Type for categorizing code units as either non-surrogates or surrogates.

**Traits**

- [`Utf16CodeUnitSequence`](#utf16codeunitsequence) - Common output conversions for both UTF-16 code unit sequences.

---

## utf_types::utf16::Bmp

*Struct*

A single-code-unit UTF-16 sequence representing a (non-surrogate)
character in the Basic Multilingual Plane.

**Methods:**

- `fn is(code_unit: u16) -> bool` - Whether `code_unit` is in range for this type (not a surrogate)
- `fn new_unchecked(code_unit: u16) -> Self` - Unchecked constructor
- `fn try_new(code_unit: u16) -> Result<Self, Utf16CodeUnitError>` - Fallible constructor
- `fn to_u16(self: Self) -> u16` - Convert to plain code unit
- `fn to_char(self: Self) -> char` - Convert to `char`
- `fn as_slice(self: &Self) -> &[u16]` - View as `&[u16]`

**Traits:** Copy, Eq, Utf16CodeUnitSequence

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &[u16]`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(code_unit: u16) -> Result<Self, Utf16CodeUnitError>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## utf_types::utf16::BmpOrSurrogate

*Enum*

Type for categorizing code units as either non-surrogates or surrogates.

**Variants:**
- `Bmp(Bmp)` - Non-surrogate code unit on the Basic Multilingual Plane
- `Surrogate(Surrogate)` - Surrogate

**Methods:**

- `fn new(code_unit: u16) -> Self` - Constructor

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## utf_types::utf16::HighSurrogate

*Struct*

A high surrogate

**Methods:**

- `fn is(code_unit: u16) -> bool` - Whether `code_unit` is a high surrogate.
- `fn new_unchecked(code_unit: u16) -> Self` - Unchecked constructor
- `fn try_new(code_unit: u16) -> Result<Self, Utf16CodeUnitError>` - Fallible constructor
- `fn to_u16(self: Self) -> u16` - Convert to plain code unit
- `fn to_surrogate(self: Self) -> Surrogate` - Convert to `Surrogate`
- `fn try_new_with_surrogate(surrogate: Surrogate) -> Result<Self, Utf16CodeUnitError>` - Fallible constructor given a surrogate

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(code_unit: u16) -> Result<Self, Utf16CodeUnitError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf_types::utf16::LowSurrogate

*Struct*

A low surrogate

**Methods:**

- `fn is(code_unit: u16) -> bool` - Whether `code_unit` is a low surrogate.
- `fn new_unchecked(code_unit: u16) -> Self` - Unchecked constructor
- `fn try_new(code_unit: u16) -> Result<Self, Utf16CodeUnitError>` - Fallible constructor
- `fn to_u16(self: Self) -> u16` - Convert to plain code unit
- `fn to_surrogate(self: Self) -> Surrogate` - Convert to `Surrogate`
- `fn try_new_with_surrogate(surrogate: Surrogate) -> Result<Self, Utf16CodeUnitError>` - Fallible constructor given a surrogate

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(code_unit: u16) -> Result<Self, Utf16CodeUnitError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## utf_types::utf16::Surrogate

*Struct*

A single surrogate code unit, which can be a high
surrogate or a low surrogate

**Methods:**

- `fn is(code_unit: u16) -> bool` - Whether `code_unit` is a surrogate.
- `fn new_unchecked(code_unit: u16) -> Self` - Unchecked constructor
- `fn try_new(code_unit: u16) -> Result<Self, Utf16CodeUnitError>` - Fallible constructor
- `fn to_u16(self: Self) -> u16` - Convert to plain code unit

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(code_unit: u16) -> Result<Self, Utf16CodeUnitError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## utf_types::utf16::SurrogatePair

*Struct*

A two-code-unit UTF-16 sequence

A high surrogate followed by a low surrogate representing
a Unicode scalar value outside the Basic Multilingual Plane.

**Methods:**

- `fn new(high: HighSurrogate, low: LowSurrogate) -> Self` - Constructor from a high surrogate and a low surrogate
- `fn to_typed_code_units(self: Self) -> (HighSurrogate, LowSurrogate)` - Convert to typed code unit tuple.
- `fn to_char(self: Self) -> char` - Convert to `char`
- `fn as_code_units(self: &Self) -> &[u16; 2]` - View as `&[u16; 2]`
- `fn as_slice(self: &Self) -> &[u16]` - View as `&[u16]`

**Traits:** Utf16CodeUnitSequence, Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u16]`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## utf_types::utf16::Utf16CodeUnitError

*Struct*

A type for signaling UTF-16 errors.

**Unit Struct**

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut Formatter) -> Result<(), core::fmt::Error>`



## utf_types::utf16::Utf16CodeUnitSequence

*Trait*

Common output conversions for both UTF-16 code unit sequences.



