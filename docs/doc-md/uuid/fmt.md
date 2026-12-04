**uuid > fmt**

# Module: fmt

## Contents

**Structs**

- [`Braced`](#braced) - Format a [`Uuid`] as a braced hyphenated string, like
- [`Hyphenated`](#hyphenated) - Format a [`Uuid`] as a hyphenated string, like
- [`Simple`](#simple) - Format a [`Uuid`] as a simple string, like
- [`Urn`](#urn) - Format a [`Uuid`] as a URN string, like

---

## uuid::fmt::Braced

*Struct*

Format a [`Uuid`] as a braced hyphenated string, like
`{67e55044-10b1-426f-9247-bb680e5fe0c8}`.

**Tuple Struct**: `()`

**Methods:**

- `fn from_uuid(uuid: Uuid) -> Self` - Creates a [`Braced`] from a [`Uuid`].
- `fn encode_lower<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case hyphenated string surrounded by
- `fn encode_lower_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case hyphenated string surrounded by
- `fn encode_upper<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case hyphenated string surrounded by
- `fn encode_upper_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case hyphenated string surrounded by
- `fn as_uuid(self: &Self) -> &Uuid` - Get a reference to the underlying [`Uuid`].
- `fn into_uuid(self: Self) -> Uuid` - Consumes the [`Braced`], returning the underlying [`Uuid`].

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Borrow**
  - `fn borrow(self: &Self) -> &Uuid`
- **Default**
  - `fn default() -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Uuid`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(f: Uuid) -> Self`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## uuid::fmt::Hyphenated

*Struct*

Format a [`Uuid`] as a hyphenated string, like
`67e55044-10b1-426f-9247-bb680e5fe0c8`.

**Tuple Struct**: `()`

**Methods:**

- `fn from_uuid(uuid: Uuid) -> Self` - Creates a [`Hyphenated`] from a [`Uuid`].
- `fn encode_lower<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case hyphenated string to
- `fn encode_lower_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case hyphenated string to a
- `fn encode_upper<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case hyphenated string to
- `fn encode_upper_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case hyphenated string to a
- `fn as_uuid(self: &Self) -> &Uuid` - Get a reference to the underlying [`Uuid`].
- `fn into_uuid(self: Self) -> Uuid` - Consumes the [`Hyphenated`], returning the underlying [`Uuid`].

**Traits:** Eq, Copy

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Uuid`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(f: Uuid) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Borrow**
  - `fn borrow(self: &Self) -> &Uuid`



## uuid::fmt::Simple

*Struct*

Format a [`Uuid`] as a simple string, like
`67e5504410b1426f9247bb680e5fe0c8`.

**Tuple Struct**: `()`

**Methods:**

- `fn from_uuid(uuid: Uuid) -> Self` - Creates a [`Simple`] from a [`Uuid`].
- `fn encode_lower<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case simple string to `buffer`,
- `fn encode_lower_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case simple string to a
- `fn encode_upper<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case simple string to `buffer`,
- `fn encode_upper_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case simple string to a
- `fn as_uuid(self: &Self) -> &Uuid` - Get a reference to the underlying [`Uuid`].
- `fn into_uuid(self: Self) -> Uuid` - Consumes the [`Simple`], returning the underlying [`Uuid`].

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Borrow**
  - `fn borrow(self: &Self) -> &Uuid`
- **Default**
  - `fn default() -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Uuid`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(f: Uuid) -> Self`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## uuid::fmt::Urn

*Struct*

Format a [`Uuid`] as a URN string, like
`urn:uuid:67e55044-10b1-426f-9247-bb680e5fe0c8`.

**Tuple Struct**: `()`

**Methods:**

- `fn from_uuid(uuid: Uuid) -> Self` - Creates a [`Urn`] from a [`Uuid`].
- `fn encode_lower<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case URN string to
- `fn encode_lower_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as a lower-case URN string to a
- `fn encode_upper<'buf>(self: &Self, buffer: &'buf  mut [u8]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case URN string to
- `fn encode_upper_uninit<'buf>(self: &Self, buffer: &'buf  mut [MaybeUninit<u8>]) -> &'buf  mut str` - Writes the [`Uuid`] as an upper-case URN string to a
- `fn as_uuid(self: &Self) -> &Uuid` - Get a reference to the underlying [`Uuid`].
- `fn into_uuid(self: Self) -> Uuid` - Consumes the [`Urn`], returning the underlying [`Uuid`].

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Borrow**
  - `fn borrow(self: &Self) -> &Uuid`
- **Default**
  - `fn default() -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Uuid`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(f: Uuid) -> Self`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



