**const_panic > array_string**

# Module: array_string

## Contents

**Structs**

- [`ArrayString`](#arraystring) - For precomputing a panic message.

---

## const_panic::array_string::ArrayString

*Struct*

For precomputing a panic message.


**Generic Parameters:**
- const CAP

**Methods:**

- `fn new(string: &str) -> Self` - Constructs an `ArrayString` from a `&str`
- `fn concat(strings: &[&str]) -> Self` - Constructs an `ArrayString` by concatenating zero or more `&str`s
- `fn concat_panicvals(args: &[&[PanicVal]]) -> Option<Self>` - Constructs this string from a `&[&[PanicVal<'_>]]`.
- `fn from_panicvals(args: &[PanicVal]) -> Option<Self>` - Constructs this string from a `&[PanicVal<'_>]`.
- `fn len(self: &Self) -> usize` - How long the string is in bytes.
- `fn is_empty(self: &Self) -> bool` - Queries whether the string is empty.
- `fn as_bytes(self: &Self) -> &[u8]` - Accesses the string as a byte slice.
- `fn to_str(self: &Self) -> &str` - Gets the string.
- `fn to_panicvals(self: &Self, f: FmtArg) -> [PanicVal; 1]` - Creates a single element `PanicVal` borrowing from this string.
- `fn to_panicval(self: &Self, f: FmtArg) -> PanicVal` - Creates a `PanicVal` borrowing from this string.

**Traits:** PanicFmt, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, str: &str) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, str: &&str) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



