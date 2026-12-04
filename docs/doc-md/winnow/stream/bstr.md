**winnow > stream > bstr**

# Module: stream::bstr

## Contents

**Structs**

- [`BStr`](#bstr) - Improved `Debug` experience for `&[u8]` UTF-8-ish streams

---

## winnow::stream::bstr::BStr

*Struct*

Improved `Debug` experience for `&[u8]` UTF-8-ish streams

**Tuple Struct**: `()`

**Methods:**

- `fn new<B>(bytes: &B) -> &Self` - Make a stream out of a byte slice-like.

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &&'a str) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &&'a str) -> Option<Ordering>`
- **Index**
  - `fn index(self: &Self, _: ops::RangeFull) -> &Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &str) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &str) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &&'a [u8]) -> bool`
- **Index**
  - `fn index(self: &Self, r: ops::RangeToInclusive<usize>) -> &Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &&'a [u8]) -> Option<Ordering>`
- **Deref**
  - `fn deref(self: &Self) -> &[u8]`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8]) -> bool`
- **Index**
  - `fn index(self: &Self, r: ops::RangeTo<usize>) -> &Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &[u8]) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Index**
  - `fn index(self: &Self, r: ops::RangeFrom<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, r: ops::RangeInclusive<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, r: ops::Range<usize>) -> &Self`
- **Index**
  - `fn index(self: &Self, idx: usize) -> &u8`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`



