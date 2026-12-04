**arrayvec > array_string**

# Module: array_string

## Contents

**Structs**

- [`ArrayString`](#arraystring) - A string with a fixed capacity.

---

## arrayvec::array_string::ArrayString

*Struct*

A string with a fixed capacity.

The `ArrayString` is a string backed by a fixed size array. It keeps track
of its length, and is parameterized by `CAP` for the maximum capacity.

`CAP` is of type `usize` but is range limited to `u32::MAX` (or `u16` on 16-bit targets);
attempting to create larger arrayvecs with larger capacity will panic.

The string is a contiguous value that you can store directly on the stack
if needed.

**Generic Parameters:**
- const CAP

**Methods:**

- `fn new() -> ArrayString<CAP>` - Create a new empty `ArrayString`.
- `fn new_const() -> ArrayString<CAP>` - Create a new empty `ArrayString` (const fn).
- `fn len(self: &Self) -> usize` - Return the length of the string.
- `fn is_empty(self: &Self) -> bool` - Returns whether the string is empty.
- `fn from(s: &str) -> Result<Self, CapacityError<&str>>` - Create a new `ArrayString` from a `str`.
- `fn from_byte_string(b: &[u8; CAP]) -> Result<Self, Utf8Error>` - Create a new `ArrayString` from a byte string literal.
- `fn zero_filled() -> Self` - Create a new `ArrayString` value fully filled with ASCII NULL characters (`\0`). Useful
- `fn capacity(self: &Self) -> usize` - Return the capacity of the `ArrayString`.
- `fn is_full(self: &Self) -> bool` - Return if the `ArrayString` is completely filled.
- `fn remaining_capacity(self: &Self) -> usize` - Returns the capacity left in the `ArrayString`.
- `fn push(self: & mut Self, c: char)` - Adds the given char to the end of the string.
- `fn try_push(self: & mut Self, c: char) -> Result<(), CapacityError<char>>` - Adds the given char to the end of the string.
- `fn push_str(self: & mut Self, s: &str)` - Adds the given string slice to the end of the string.
- `fn try_push_str<'a>(self: & mut Self, s: &'a str) -> Result<(), CapacityError<&'a str>>` - Adds the given string slice to the end of the string.
- `fn pop(self: & mut Self) -> Option<char>` - Removes the last character from the string and returns it.
- `fn truncate(self: & mut Self, new_len: usize)` - Shortens this `ArrayString` to the specified length.
- `fn remove(self: & mut Self, idx: usize) -> char` - Removes a `char` from this `ArrayString` at a byte position and returns it.
- `fn clear(self: & mut Self)` - Make the string empty.
- `fn set_len(self: & mut Self, length: usize)` - Set the strings’s length.
- `fn as_str(self: &Self) -> &str` - Return a string slice of the whole `ArrayString`.
- `fn as_mut_str(self: & mut Self) -> & mut str` - Return a mutable string slice of the whole `ArrayString`.
- `fn as_ptr(self: &Self) -> *const u8` - Return a raw pointer to the string's buffer.
- `fn as_mut_ptr(self: & mut Self) -> *mut u8` - Return a raw mutable pointer to the string's buffer.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, rhs: &Self) -> Option<cmp::Ordering>`
  - `fn lt(self: &Self, rhs: &Self) -> bool`
  - `fn le(self: &Self, rhs: &Self) -> bool`
  - `fn gt(self: &Self, rhs: &Self) -> bool`
  - `fn ge(self: &Self, rhs: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, h: & mut H)`
- **TryFrom**
  - `fn try_from(f: &'a str) -> Result<Self, <Self as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &str) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> ArrayString<CAP>`
  - `fn clone_from(self: & mut Self, rhs: &Self)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut str`
- **Write**
  - `fn write_char(self: & mut Self, c: char) -> fmt::Result`
  - `fn write_str(self: & mut Self, s: &str) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, rhs: &Self) -> cmp::Ordering`
- **Deref**
  - `fn deref(self: &Self) -> &str`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> ArrayString<CAP>` - Return an empty `ArrayString`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Path`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, rhs: &str) -> Option<cmp::Ordering>`
  - `fn lt(self: &Self, rhs: &str) -> bool`
  - `fn le(self: &Self, rhs: &str) -> bool`
  - `fn gt(self: &Self, rhs: &str) -> bool`
  - `fn ge(self: &Self, rhs: &str) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **BorrowMut**
  - `fn borrow_mut(self: & mut Self) -> & mut str`
- **Borrow**
  - `fn borrow(self: &Self) -> &str`
- **TryFrom**
  - `fn try_from(f: fmt::Arguments<'a>) -> Result<Self, <Self as >::Error>`



