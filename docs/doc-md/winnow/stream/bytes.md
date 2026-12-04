**winnow > stream > bytes**

# Module: stream::bytes

## Contents

**Structs**

- [`Bytes`](#bytes) - Improved `Debug` experience for `&[u8]` byte streams

---

## winnow::stream::bytes::Bytes

*Struct*

Improved `Debug` experience for `&[u8]` byte streams

**Tuple Struct**: `()`

**Methods:**

- `fn new<B>(bytes: &B) -> &Self` - Make a stream out of a byte slice-like.

**Traits:** Eq

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, idx: usize) -> &u8`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &&'a str) -> Option<Ordering>`
- **Index**
  - `fn index(self: &Self, r: ops::RangeTo<usize>) -> &Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &str) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &&'a [u8]) -> Option<Ordering>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &[u8]) -> Option<Ordering>`
- **Index**
  - `fn index(self: &Self, _: ops::RangeFull) -> &Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &&'a str) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &str) -> bool`
- **Index**
  - `fn index(self: &Self, r: ops::RangeToInclusive<usize>) -> &Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &&'a [u8]) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8]) -> bool`
- **Index**
  - `fn index(self: &Self, r: ops::Range<usize>) -> &Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, r: ops::RangeInclusive<usize>) -> &Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Deref**
  - `fn deref(self: &Self) -> &[u8]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, r: ops::RangeFrom<usize>) -> &Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



