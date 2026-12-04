**read_fonts > tables > dsig**

# Module: tables::dsig

## Contents

**Structs**

- [`Dsig`](#dsig) - [DSIG (Digital Signature Table)](https://docs.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure) table
- [`PermissionFlags`](#permissionflags) - [Permission flags](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure)
- [`SignatureBlockFormat1`](#signatureblockformat1) - [Signature Block Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure)
- [`SignatureRecord`](#signaturerecord) - [Signature Record](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure)

---

## read_fonts::tables::dsig::Dsig

*Struct*

[DSIG (Digital Signature Table)](https://docs.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure) table

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn version(self: &Self) -> u32` - Version number of the DSIG table (0x00000001)
- `fn num_signatures(self: &Self) -> u16` - Number of signatures in the table
- `fn flags(self: &Self) -> PermissionFlags` - Permission flags
- `fn signature_records(self: &Self) -> &'a [SignatureRecord]` - Array of signature records
- `fn version_byte_range(self: &Self) -> Range<usize>`
- `fn num_signatures_byte_range(self: &Self) -> Range<usize>`
- `fn flags_byte_range(self: &Self) -> Range<usize>`
- `fn signature_records_byte_range(self: &Self) -> Range<usize>`

**Traits:** TopLevelTable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Default**
  - `fn default() -> Self`



## read_fonts::tables::dsig::PermissionFlags

*Struct*

[Permission flags](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure)

**Methods:**

- `fn empty() -> Self` - Returns an empty set of flags.
- `fn all() -> Self` - Returns the set containing all flags.
- `fn bits(self: &Self) -> u16` - Returns the raw value of the flags currently stored.
- `fn from_bits(bits: u16) -> Option<Self>` - Convert from underlying bit representation, unless that
- `fn from_bits_truncate(bits: u16) -> Self` - Convert from underlying bit representation, dropping any bits
- `fn is_empty(self: &Self) -> bool` - Returns `true` if no flags are currently stored.
- `fn intersects(self: &Self, other: Self) -> bool` - Returns `true` if there are flags common to both `self` and `other`.
- `fn contains(self: &Self, other: Self) -> bool` - Returns `true` if all of the flags in `other` are contained within `self`.
- `fn insert(self: & mut Self, other: Self)` - Inserts the specified flags in-place.
- `fn remove(self: & mut Self, other: Self)` - Removes the specified flags in-place.
- `fn toggle(self: & mut Self, other: Self)` - Toggles the specified flags in-place.
- `fn intersection(self: Self, other: Self) -> Self` - Returns the intersection between the flags in `self` and
- `fn union(self: Self, other: Self) -> Self` - Returns the union of between the flags in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - Returns the difference between the flags in `self` and `other`.

**Traits:** Zeroable, AnyBitPattern, Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - Toggles the set of flags.
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - Returns the intersection between the two sets of flags.
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Scalar**
  - `fn to_raw(self: Self) -> <Self as >::Raw`
  - `fn from_raw(raw: <Self as >::Raw) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitOr**
  - `fn bitor(self: Self, other: PermissionFlags) -> Self` - Returns the union of the two sets of flags.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - Disables all flags disabled in the set.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - Returns the set difference of the two sets of flags.
- **Binary**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - Adds the set of flags.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - Returns the left flags, but with all the right flags toggled.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - Disables all flags enabled in the set.
- **Not**
  - `fn not(self: Self) -> Self` - Returns the complement of this set of flags.
- **Octal**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## read_fonts::tables::dsig::SignatureBlockFormat1

*Struct*

[Signature Block Format 1](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure)

**Generic Parameters:**
- 'a

**Methods:**

- `fn resolve_offset<O, R>(self: &Self, offset: O) -> Result<R, ReadError>` - Resolve the provided offset from the start of this table.
- `fn offset_data(self: &Self) -> FontData<'a>` - Return a reference to this table's raw data.
- `fn shape(self: &Self) -> &Self` - Return a reference to the table's 'Shape' struct.
- `fn signature_length(self: &Self) -> u32` - Length (in bytes) of the PKCS#7 packet in the signature field.
- `fn signature(self: &Self) -> &'a [u8]` - PKCS#7 packet
- `fn _reserved1_byte_range(self: &Self) -> Range<usize>`
- `fn _reserved2_byte_range(self: &Self) -> Range<usize>`
- `fn signature_length_byte_range(self: &Self) -> Range<usize>`
- `fn signature_byte_range(self: &Self) -> Range<usize>`

**Trait Implementations:**

- **MinByteRange**
  - `fn min_byte_range(self: &Self) -> Range<usize>`
  - `fn min_table_bytes(self: &Self) -> &'a [u8]`
- **Default**
  - `fn default() -> Self`
- **FontRead**
  - `fn read(data: FontData<'a>) -> Result<Self, ReadError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## read_fonts::tables::dsig::SignatureRecord

*Struct*

[Signature Record](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig#table-structure)

**Fields:**
- `format: BigEndian<u32>` - Format of the signature
- `length: BigEndian<u32>` - Length of signature in bytes
- `signature_block_offset: BigEndian<Offset32>` - Offset to the signature block from the beginning of the table

**Methods:**

- `fn signature_block<'a>(self: &Self, data: FontData<'a>) -> Result<SignatureBlockFormat1<'a>, ReadError>` - The signature block enclosed within this record.
- `fn format(self: &Self) -> u32` - Format of the signature
- `fn length(self: &Self) -> u32` - Length of signature in bytes
- `fn signature_block_offset(self: &Self) -> Offset32` - Offset to the signature block from the beginning of the table

**Traits:** AnyBitPattern, FixedSize, Copy, Zeroable

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



