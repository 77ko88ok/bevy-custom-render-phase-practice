**read_fonts > ps > cff > index**

# Module: ps::cff::index

## Contents

**Enums**

- [`Index`](#index) - Common type for uniform access to CFF and CFF2 index formats.

---

## read_fonts::ps::cff::index::Index

*Enum*

Common type for uniform access to CFF and CFF2 index formats.

**Generic Parameters:**
- 'a

**Variants:**
- `Empty`
- `Format1(Index1<'a>)`
- `Format2(Index2<'a>)`

**Methods:**

- `fn new(data: &'a [u8], is_cff2: bool) -> Result<Self, Error>` - Creates a new index from the given data.
- `fn count(self: &Self) -> u32` - Returns the number of objects in the index.
- `fn subr_bias(self: &Self) -> i32` - Computes a bias that is added to a subroutine operator in a
- `fn size_in_bytes(self: &Self) -> Result<usize, ReadError>` - Returns the total size in bytes of the index table.
- `fn get_offset(self: &Self, index: usize) -> Result<usize, Error>` - Returns the offset at the given index.
- `fn get(self: &Self, index: usize) -> Result<&'a [u8], Error>` - Returns the data for the object at the given index.
- `fn off_size(self: &Self) -> u8`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: Index1<'a>) -> Self`
- **From**
  - `fn from(value: Index2<'a>) -> Self`



