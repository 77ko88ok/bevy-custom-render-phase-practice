**getrandom > error**

# Module: error

## Contents

**Structs**

- [`Error`](#error) - A small and `no_std` compatible error type

**Type Aliases**

- [`RawOsError`](#rawoserror) - Raw error code.

---

## getrandom::error::Error

*Struct*

A small and `no_std` compatible error type

The [`Error::raw_os_error()`] will indicate if the error is from the OS, and
if so, which error code the OS gave the application. If such an error is
encountered, please consult with your system documentation.

*If this crate's `"std"` Cargo feature is enabled*, then:
- [`getrandom::Error`][Error] implements
  [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)
- [`std::io::Error`](https://doc.rust-lang.org/std/io/struct.Error.html) implements
  [`From<getrandom::Error>`](https://doc.rust-lang.org/std/convert/trait.From.html).

**Tuple Struct**: `()`

**Methods:**

- `fn raw_os_error(self: Self) -> Option<RawOsError>` - Extract the raw OS error code (if this error came from the OS)
- `fn new_custom(n: u16) -> Error` - Creates a new instance of an `Error` from a particular custom error code.

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## getrandom::error::RawOsError

*Type Alias*: `i32`

Raw error code.

This alias mirrors unstable [`std::io::RawOsError`].

[`std::io::RawOsError`]: https://doc.rust-lang.org/std/io/type.RawOsError.html



