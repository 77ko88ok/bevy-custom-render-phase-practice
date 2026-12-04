**utf_types > utf8**

# Module: utf8

## Contents

**Structs**

- [`FourByteSequence`](#fourbytesequence) - Four-byte UTF-8 sequence
- [`PreparedThreeBytes`](#preparedthreebytes) - Wrapper for the first three bytes and a precomputed value.
- [`PreparedTwoBytes`](#preparedtwobytes) - Wrapper for the first two bytes and a precomputed value.
- [`ThreeByteSequence`](#threebytesequence) - Three-byte UTF-8 sequence
- [`TwoByteSequence`](#twobytesequence) - Two-byte UTF-8 sequence
- [`Utf8ByteError`](#utf8byteerror) - A type for signaling UTF-8 errors.

**Enums**

- [`Ascii`](#ascii) - A byte in the ASCII range (single-byte UTF-8 sequence).
- [`LeadForFourByte`](#leadforfourbyte) - A lead byte for a four-byte UTF-8 sequence (0xF0 to 0xF4, inclusive)
- [`LeadForMultiByte`](#leadformultibyte) - A lead byte for a multibyte sequence (two-byte, three-byte, or
- [`LeadForThreeByte`](#leadforthreebyte) - A lead byte for a three-byte UTF-8 sequence (0xE0 to 0xEF, inclusive)
- [`LeadForTwoByte`](#leadfortwobyte) - A lead byte for a two-byte UTF-8 sequence (0xC2 to 0xDF, inclusive)
- [`NonAscii`](#nonascii) - A byte in the non-ASCII range.
- [`UnconstrainedContinuation`](#unconstrainedcontinuation) - An unconstrained UTF-8 continuation byte (0x80 to 0xBF, inclusive)

**Traits**

- [`Utf8ByteSequence`](#utf8bytesequence) - Marker trait for all four UTF-8 byte sequences

---

## utf_types::utf8::Ascii

*Enum*

A byte in the ASCII range (single-byte UTF-8 sequence).

**Variants:**
- `B00`
- `B01`
- `B02`
- `B03`
- `B04`
- `B05`
- `B06`
- `B07`
- `B08`
- `B09`
- `B0a`
- `B0b`
- `B0c`
- `B0d`
- `B0e`
- `B0f`
- `B10`
- `B11`
- `B12`
- `B13`
- `B14`
- `B15`
- `B16`
- `B17`
- `B18`
- `B19`
- `B1a`
- `B1b`
- `B1c`
- `B1d`
- `B1e`
- `B1f`
- `B20`
- `B21`
- `B22`
- `B23`
- `B24`
- `B25`
- `B26`
- `B27`
- `B28`
- `B29`
- `B2a`
- `B2b`
- `B2c`
- `B2d`
- `B2e`
- `B2f`
- `B30`
- `B31`
- `B32`
- `B33`
- `B34`
- `B35`
- `B36`
- `B37`
- `B38`
- `B39`
- `B3a`
- `B3b`
- `B3c`
- `B3d`
- `B3e`
- `B3f`
- `B40`
- `B41`
- `B42`
- `B43`
- `B44`
- `B45`
- `B46`
- `B47`
- `B48`
- `B49`
- `B4a`
- `B4b`
- `B4c`
- `B4d`
- `B4e`
- `B4f`
- `B50`
- `B51`
- `B52`
- `B53`
- `B54`
- `B55`
- `B56`
- `B57`
- `B58`
- `B59`
- `B5a`
- `B5b`
- `B5c`
- `B5d`
- `B5e`
- `B5f`
- `B60`
- `B61`
- `B62`
- `B63`
- `B64`
- `B65`
- `B66`
- `B67`
- `B68`
- `B69`
- `B6a`
- `B6b`
- `B6c`
- `B6d`
- `B6e`
- `B6f`
- `B70`
- `B71`
- `B72`
- `B73`
- `B74`
- `B75`
- `B76`
- `B77`
- `B78`
- `B79`
- `B7a`
- `B7b`
- `B7c`
- `B7d`
- `B7e`
- `B7f`

**Methods:**

- `fn is(byte: u8) -> bool` - Whether `byte` is in range for this type.
- `fn new_unchecked(ascii: u8) -> Self` - Unchecked constructor
- `fn try_new(byte: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn to_u8(self: Self) -> u8` - Convert to plain byte
- `fn to_char(self: Self) -> char` - Convert to `char`
- `fn as_bytes(self: &Self) -> &[u8; 1]` - View as `&[u8; 1]`
- `fn as_str(self: &Self) -> &str` - View as `&str`

**Traits:** Utf8ByteSequence, Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(byte: u8) -> Result<Self, Utf8ByteError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf_types::utf8::FourByteSequence

*Struct*

Four-byte UTF-8 sequence

**Methods:**

- `fn is_with_prepared(prepared: PreparedThreeBytes, fourth: u8) -> bool` - Whether `prepared` and `fourth` form a well-formed four-byte UTF-8 sequence.
- `fn is(first: u8, second: u8, third: u8, fourth: u8) -> bool` - Whether the bytes form a well-formed four-byte UTF-8 sequence.
- `fn new_unchecked(first: u8, second: u8, third: u8, fourth: u8) -> Self` - Unchecked constructor
- `fn try_new(first: u8, second: u8, third: u8, fourth: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn try_new_with_prepared(prepared: PreparedThreeBytes, fourth: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor with prepared bytes
- `fn to_typed_bytes(self: Self) -> (LeadForFourByte, UnconstrainedContinuation, UnconstrainedContinuation, UnconstrainedContinuation)` - Convert to typed byte tuple.
- `fn to_char(self: Self) -> char` - Convert to `char`
- `fn as_bytes(self: &Self) -> &[u8; 4]` - View as `&[u8; 4]`
- `fn as_str(self: &Self) -> &str` - View as `&str`

**Traits:** Copy, Eq, Utf8ByteSequence

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## utf_types::utf8::LeadForFourByte

*Enum*

A lead byte for a four-byte UTF-8 sequence (0xF0 to 0xF4, inclusive)

**Variants:**
- `Bf0`
- `Bf1`
- `Bf2`
- `Bf3`
- `Bf4`

**Methods:**

- `fn is(byte: u8) -> bool` - Whether `byte` is in range for this type.
- `fn new_unchecked(lead: u8) -> Self` - Unchecked constructor
- `fn try_new(byte: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn to_u8(self: Self) -> u8` - Convert to plain byte
- `fn to_non_ascii(self: Self) -> NonAscii` - Convert to `NonAscii`
- `fn to_lead_for_multi_byte(self: Self) -> LeadForMultiByte` - Convert to `LeadForMultiByte`
- `fn low_three(self: Self) -> u8` - Obtain the least-significant three bits (i.e. the non-tag bits).
- `fn low_three_u32(self: Self) -> u32` - Obtain the least-significant three bits (i.e. the non-tag bits) as `u32`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(byte: u8) -> Result<Self, Utf8ByteError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(non_ascii: NonAscii) -> Result<Self, Utf8ByteError>`
- **TryFrom**
  - `fn try_from(lead: LeadForMultiByte) -> Result<Self, Utf8ByteError>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## utf_types::utf8::LeadForMultiByte

*Enum*

A lead byte for a multibyte sequence (two-byte, three-byte, or
four-byte).

**Variants:**
- `Bc2`
- `Bc3`
- `Bc4`
- `Bc5`
- `Bc6`
- `Bc7`
- `Bc8`
- `Bc9`
- `Bca`
- `Bcb`
- `Bcc`
- `Bcd`
- `Bce`
- `Bcf`
- `Bd0`
- `Bd1`
- `Bd2`
- `Bd3`
- `Bd4`
- `Bd5`
- `Bd6`
- `Bd7`
- `Bd8`
- `Bd9`
- `Bda`
- `Bdb`
- `Bdc`
- `Bdd`
- `Bde`
- `Bdf`
- `Be0`
- `Be1`
- `Be2`
- `Be3`
- `Be4`
- `Be5`
- `Be6`
- `Be7`
- `Be8`
- `Be9`
- `Bea`
- `Beb`
- `Bec`
- `Bed`
- `Bee`
- `Bef`
- `Bf0`
- `Bf1`
- `Bf2`
- `Bf3`
- `Bf4`

**Methods:**

- `fn is(byte: u8) -> bool` - Whether `byte` is in range for this type.
- `fn new_unchecked(lead: u8) -> Self` - Unchecked constructor
- `fn try_new(byte: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn to_u8(self: Self) -> u8` - Convert to plain byte
- `fn to_non_ascii(self: Self) -> NonAscii` - Convert to `NonAscii`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(lead: LeadForFourByte) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(non_ascii: NonAscii) -> Result<Self, Utf8ByteError>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(lead: LeadForThreeByte) -> Self`
- **TryFrom**
  - `fn try_from(byte: u8) -> Result<Self, Utf8ByteError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(lead: LeadForTwoByte) -> Self`



## utf_types::utf8::LeadForThreeByte

*Enum*

A lead byte for a three-byte UTF-8 sequence (0xE0 to 0xEF, inclusive)

**Variants:**
- `Be0`
- `Be1`
- `Be2`
- `Be3`
- `Be4`
- `Be5`
- `Be6`
- `Be7`
- `Be8`
- `Be9`
- `Bea`
- `Beb`
- `Bec`
- `Bed`
- `Bee`
- `Bef`

**Methods:**

- `fn is(byte: u8) -> bool` - Whether `byte` is in range for this type.
- `fn new_unchecked(lead: u8) -> Self` - Unchecked constructor
- `fn try_new(byte: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn to_u8(self: Self) -> u8` - Convert to plain byte
- `fn to_non_ascii(self: Self) -> NonAscii` - Convert to `NonAscii`
- `fn to_lead_for_multi_byte(self: Self) -> LeadForMultiByte` - Convert to `LeadForMultiByte`
- `fn low_four(self: Self) -> u8` - Obtain the least-significant four bits (i.e. the non-tag bits).
- `fn low_four_u32(self: Self) -> u32` - Obtain the least-significant four bits (i.e. the non-tag bits) as `u32`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryFrom**
  - `fn try_from(lead: LeadForMultiByte) -> Result<Self, Utf8ByteError>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **TryFrom**
  - `fn try_from(non_ascii: NonAscii) -> Result<Self, Utf8ByteError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(byte: u8) -> Result<Self, Utf8ByteError>`



## utf_types::utf8::LeadForTwoByte

*Enum*

A lead byte for a two-byte UTF-8 sequence (0xC2 to 0xDF, inclusive)

**Variants:**
- `Bc2`
- `Bc3`
- `Bc4`
- `Bc5`
- `Bc6`
- `Bc7`
- `Bc8`
- `Bc9`
- `Bca`
- `Bcb`
- `Bcc`
- `Bcd`
- `Bce`
- `Bcf`
- `Bd0`
- `Bd1`
- `Bd2`
- `Bd3`
- `Bd4`
- `Bd5`
- `Bd6`
- `Bd7`
- `Bd8`
- `Bd9`
- `Bda`
- `Bdb`
- `Bdc`
- `Bdd`
- `Bde`
- `Bdf`

**Methods:**

- `fn is(byte: u8) -> bool` - Whether `byte` is in range for this type.
- `fn new_unchecked(lead: u8) -> Self` - Unchecked constructor
- `fn try_new(byte: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn to_u8(self: Self) -> u8` - Convert to plain byte
- `fn to_non_ascii(self: Self) -> NonAscii` - Convert to `NonAscii`
- `fn to_lead_for_multi_byte(self: Self) -> LeadForMultiByte` - Convert to `LeadForMultiByte`
- `fn low_five(self: Self) -> u8` - Obtain the least-significant five bits (i.e. the non-tag bits).
- `fn low_five_u32(self: Self) -> u32` - Obtain the least-significant five bits (i.e. the non-tag bits) as `u32`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(lead: LeadForMultiByte) -> Result<Self, Utf8ByteError>`
- **TryFrom**
  - `fn try_from(byte: u8) -> Result<Self, Utf8ByteError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **TryFrom**
  - `fn try_from(non_ascii: NonAscii) -> Result<Self, Utf8ByteError>`



## utf_types::utf8::NonAscii

*Enum*

A byte in the non-ASCII range.

**Variants:**
- `B80`
- `B81`
- `B82`
- `B83`
- `B84`
- `B85`
- `B86`
- `B87`
- `B88`
- `B89`
- `B8a`
- `B8b`
- `B8c`
- `B8d`
- `B8e`
- `B8f`
- `B90`
- `B91`
- `B92`
- `B93`
- `B94`
- `B95`
- `B96`
- `B97`
- `B98`
- `B99`
- `B9a`
- `B9b`
- `B9c`
- `B9d`
- `B9e`
- `B9f`
- `Ba0`
- `Ba1`
- `Ba2`
- `Ba3`
- `Ba4`
- `Ba5`
- `Ba6`
- `Ba7`
- `Ba8`
- `Ba9`
- `Baa`
- `Bab`
- `Bac`
- `Bad`
- `Bae`
- `Baf`
- `Bb0`
- `Bb1`
- `Bb2`
- `Bb3`
- `Bb4`
- `Bb5`
- `Bb6`
- `Bb7`
- `Bb8`
- `Bb9`
- `Bba`
- `Bbb`
- `Bbc`
- `Bbd`
- `Bbe`
- `Bbf`
- `Bc0`
- `Bc1`
- `Bc2`
- `Bc3`
- `Bc4`
- `Bc5`
- `Bc6`
- `Bc7`
- `Bc8`
- `Bc9`
- `Bca`
- `Bcb`
- `Bcc`
- `Bcd`
- `Bce`
- `Bcf`
- `Bd0`
- `Bd1`
- `Bd2`
- `Bd3`
- `Bd4`
- `Bd5`
- `Bd6`
- `Bd7`
- `Bd8`
- `Bd9`
- `Bda`
- `Bdb`
- `Bdc`
- `Bdd`
- `Bde`
- `Bdf`
- `Be0`
- `Be1`
- `Be2`
- `Be3`
- `Be4`
- `Be5`
- `Be6`
- `Be7`
- `Be8`
- `Be9`
- `Bea`
- `Beb`
- `Bec`
- `Bed`
- `Bee`
- `Bef`
- `Bf0`
- `Bf1`
- `Bf2`
- `Bf3`
- `Bf4`
- `Bf5`
- `Bf6`
- `Bf7`
- `Bf8`
- `Bf9`
- `Bfa`
- `Bfb`
- `Bfc`
- `Bfd`
- `Bfe`
- `Bff`

**Methods:**

- `fn is(byte: u8) -> bool` - Whether `byte` is in range for this type.
- `fn new_unchecked(non_ascii: u8) -> Self` - Unchecked constructor
- `fn try_new(byte: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn to_u8(self: Self) -> u8` - Convert to plain byte

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(lead: LeadForTwoByte) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(continuation: UnconstrainedContinuation) -> Self`
- **TryFrom**
  - `fn try_from(byte: u8) -> Result<Self, Utf8ByteError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(lead: LeadForThreeByte) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(lead: LeadForMultiByte) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(lead: LeadForFourByte) -> Self`



## utf_types::utf8::PreparedThreeBytes

*Struct*

Wrapper for the first three bytes and a precomputed value.

**Methods:**

- `fn new(first: u8, second: u8, third: u8) -> Self` - Constructor
- `fn new_with_prepared(prepared: PreparedTwoBytes, third: u8) -> Self` - Constructor with already-prepared first two bytes
- `fn prefix_of_four_byte(self: Self) -> bool` - Return `true` iff these three bytes represent a three-byte

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf_types::utf8::PreparedTwoBytes

*Struct*

Wrapper for the first two bytes and a precomputed value.

**Methods:**

- `fn new(first: u8, second: u8) -> Self` - Constructor
- `fn sequence_prefix(self: Self) -> bool` - `true` iff the two bytes form a prefix of a

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf_types::utf8::ThreeByteSequence

*Struct*

Three-byte UTF-8 sequence

**Methods:**

- `fn is_with_prepared(prepared: PreparedThreeBytes) -> bool` - Whether `prepared` forms a well-formed three-byte UTF-8 sequence.
- `fn is(first: u8, second: u8, third: u8) -> bool` - Whether the bytes form a well-formed three-byte UTF-8 sequence.
- `fn new_unchecked(first: u8, second: u8, third: u8) -> Self` - Unchecked constructor
- `fn try_new(first: u8, second: u8, third: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn try_new_with_prepared(prepared: PreparedThreeBytes) -> Result<Self, Utf8ByteError>` - Fallible constructor with prepared bytes
- `fn to_typed_bytes(self: Self) -> (LeadForThreeByte, UnconstrainedContinuation, UnconstrainedContinuation)` - Convert to typed byte tuple.
- `fn to_char(self: Self) -> char` - Convert to `char`
- `fn as_bytes(self: &Self) -> &[u8; 3]` - View as `&[u8; 3]`
- `fn as_str(self: &Self) -> &str` - View as `&str`

**Traits:** Utf8ByteSequence, Copy, Eq

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf_types::utf8::TwoByteSequence

*Struct*

Two-byte UTF-8 sequence

**Methods:**

- `fn is_with_prepared(prepared: PreparedTwoBytes) -> bool` - Whether `prepared` forms a well-formed two-byte UTF-8 sequence
- `fn is(first: u8, second: u8) -> bool` - Checks whether the bytes form a well-formed two-byte UTF-8 sequence.
- `fn new(first: LeadForTwoByte, second: UnconstrainedContinuation) -> Self` - Typed constructor
- `fn new_unchecked(first: u8, second: u8) -> Self` - Unchecked constructor
- `fn try_new(first: u8, second: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn try_new_with_prepared(prepared: PreparedTwoBytes) -> Result<Self, Utf8ByteError>` - Fallible constructor with prepared bytes
- `fn to_typed_bytes(self: Self) -> (LeadForTwoByte, UnconstrainedContinuation)` - Convert to typed byte tuple.
- `fn to_char(self: Self) -> char` - Convert to `char`
- `fn as_bytes(self: &Self) -> &[u8; 2]` - View as `&[u8; 2]`
- `fn as_str(self: &Self) -> &str` - View as `&str`

**Traits:** Eq, Utf8ByteSequence, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## utf_types::utf8::UnconstrainedContinuation

*Enum*

An unconstrained UTF-8 continuation byte (0x80 to 0xBF, inclusive)

Any continuation byte is valid as this type, but this type is not
sufficiently constrained to guarantee validity as the second byte
of a three-byte or four-byte sequence whose lead byte is 0xE0, 0xED,
0xF0, or 0xF4.

**Variants:**
- `B80`
- `B81`
- `B82`
- `B83`
- `B84`
- `B85`
- `B86`
- `B87`
- `B88`
- `B89`
- `B8a`
- `B8b`
- `B8c`
- `B8d`
- `B8e`
- `B8f`
- `B90`
- `B91`
- `B92`
- `B93`
- `B94`
- `B95`
- `B96`
- `B97`
- `B98`
- `B99`
- `B9a`
- `B9b`
- `B9c`
- `B9d`
- `B9e`
- `B9f`
- `Ba0`
- `Ba1`
- `Ba2`
- `Ba3`
- `Ba4`
- `Ba5`
- `Ba6`
- `Ba7`
- `Ba8`
- `Ba9`
- `Baa`
- `Bab`
- `Bac`
- `Bad`
- `Bae`
- `Baf`
- `Bb0`
- `Bb1`
- `Bb2`
- `Bb3`
- `Bb4`
- `Bb5`
- `Bb6`
- `Bb7`
- `Bb8`
- `Bb9`
- `Bba`
- `Bbb`
- `Bbc`
- `Bbd`
- `Bbe`
- `Bbf`

**Methods:**

- `fn is(byte: u8) -> bool` - Whether `byte` is in range for this type.
- `fn new_unchecked(continuation: u8) -> Self` - Unchecked constructor
- `fn try_new(byte: u8) -> Result<Self, Utf8ByteError>` - Fallible constructor
- `fn to_u8(self: Self) -> u8` - Convert to plain byte
- `fn to_non_ascii(self: Self) -> NonAscii` - Convert to `NonAscii`
- `fn low_six(self: Self) -> u8` - Obtain the least-significant six bits (i.e. the non-tag bits).
- `fn low_six_u32(self: Self) -> u32` - Obtain the least-significant six bits (i.e. the non-tag bits) as `u32`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(non_ascii: NonAscii) -> Result<Self, Utf8ByteError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **TryFrom**
  - `fn try_from(byte: u8) -> Result<Self, Utf8ByteError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## utf_types::utf8::Utf8ByteError

*Struct*

A type for signaling UTF-8 errors.

**Unit Struct**

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> Result<(), core::fmt::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## utf_types::utf8::Utf8ByteSequence

*Trait*

Marker trait for all four UTF-8 byte sequences



