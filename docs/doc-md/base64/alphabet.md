**base64 > alphabet**

# Module: alphabet

## Contents

**Structs**

- [`Alphabet`](#alphabet) - An alphabet defines the 64 ASCII characters (symbols) used for base64.
- [`Symbol`](#symbol) - An ASCII printable byte suitable for use as a base64 symbol in an alphabet or as custom padding.

**Enums**

- [`ParseAlphabetError`](#parsealphabeterror) - Possible errors when constructing an [Alphabet] from a `str`.

**Constants**

- [`BCRYPT`](#bcrypt) - The bcrypt alphabet.
- [`BIN_HEX`](#bin_hex) - The alphabet used in `BinHex` 4.0 files.
- [`CRYPT`](#crypt) - The `crypt(3)` alphabet (with `.` and `/` as the _first_ two characters).
- [`IMAP_MUTF7`](#imap_mutf7) - The alphabet used in IMAP-modified UTF-7 (with `+` and `,`).
- [`STANDARD`](#standard) - The standard alphabet (with `+` and `/`) specified in [RFC 4648][].
- [`URL_SAFE`](#url_safe) - The URL-safe alphabet (with `-` and `_`) specified in [RFC 4648][].

---

## base64::alphabet::Alphabet

*Struct*

An alphabet defines the 64 ASCII characters (symbols) used for base64.

Common alphabets are provided as constants, and custom alphabets
can be made via `from_str` or the `TryFrom<str>` implementation.

# Examples

Building and using a custom Alphabet:

```
let custom = base64::alphabet::Alphabet::new("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/").unwrap();

let engine = base64::engine::GeneralPurpose::new(
    &custom,
    base64::engine::general_purpose::PAD);
```

Building a const:

```
use base64::alphabet::Alphabet;

static CUSTOM: Alphabet = {
    // Result::unwrap() isn't const yet, but panic!() is OK
    match Alphabet::new("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/") {
        Ok(x) => x,
        Err(_) => panic!("creation of alphabet failed"),
    }
};
```

Building lazily:

```
use base64::alphabet::Alphabet;
use std::sync::LazyLock;

static CUSTOM: LazyLock<Alphabet> = LazyLock::new(||
    Alphabet::new("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/").unwrap()
);
```

**Methods:**

- `fn new(alphabet: &str) -> Result<Self, ParseAlphabetError>` - Create an `Alphabet` from a string of 64 unique printable ASCII bytes with `=` as the
- `fn new_with_padding(alphabet: &str, padding: Symbol) -> Result<Self, ParseAlphabetError>` - Create an `Alphabet` from a string of 64 unique printable ASCII bytes, with a custom
- `fn as_str(self: &Self) -> &str` - A `&str` containing the symbols in the `Alphabet` (excluding padding)
- `fn symbols(self: &Self) -> [Symbol; 64]` - The 64 symbols of the alphabet (excluding padding).
- `fn padding(self: &Self) -> Symbol` - The symbol used for padding.

**Traits:** Eq

**Trait Implementations:**

- **TryFrom**
  - `fn try_from(value: &str) -> Result<Self, <Self as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## base64::alphabet::BCRYPT

*Constant*: `Alphabet`

The bcrypt alphabet.



## base64::alphabet::BIN_HEX

*Constant*: `Alphabet`

The alphabet used in `BinHex` 4.0 files.

See [BinHex 4.0 Definition](http://files.stairways.com/other/binhex-40-specs-info.txt)



## base64::alphabet::CRYPT

*Constant*: `Alphabet`

The `crypt(3)` alphabet (with `.` and `/` as the _first_ two characters).

Not standardized, but folk wisdom on the net asserts that this alphabet is what crypt uses.



## base64::alphabet::IMAP_MUTF7

*Constant*: `Alphabet`

The alphabet used in IMAP-modified UTF-7 (with `+` and `,`).

See [RFC 3501](https://tools.ietf.org/html/rfc3501#section-5.1.3)



## base64::alphabet::ParseAlphabetError

*Enum*

Possible errors when constructing an [Alphabet] from a `str`.

**Variants:**
- `InvalidLength` - Alphabets must be 64 ASCII bytes
- `DuplicatedByte(u8)` - All bytes must be unique
- `UnprintableByte(u8)` - All bytes must be printable (in the range `[32, 126]`).
- `ReservedByte(u8)` - Alphabet cannot contain the pad symbol (`=` by default)

**Traits:** Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## base64::alphabet::STANDARD

*Constant*: `Alphabet`

The standard alphabet (with `+` and `/`) specified in [RFC 4648][].

[RFC 4648]: https://datatracker.ietf.org/doc/html/rfc4648#section-4



## base64::alphabet::Symbol

*Struct*

An ASCII printable byte suitable for use as a base64 symbol in an alphabet or as custom padding.

This doesn't mean that a particular symbol is used in any particular alphabet, just that it
could be used in one.

**Tuple Struct**: `()`

**Methods:**

- `fn new(symbol: u8) -> Option<Self>` - Returns `Some` if `symbol` is a valid printable ASCII symbol, otherwise `None`.
- `fn as_u8(self: &Self) -> u8` - Returns the symbol as an ASCII byte.
- `fn as_char(self: &Self) -> char` - Returns the symbol as a char.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## base64::alphabet::URL_SAFE

*Constant*: `Alphabet`

The URL-safe alphabet (with `-` and `_`) specified in [RFC 4648][].

[RFC 4648]: https://datatracker.ietf.org/doc/html/rfc4648#section-5



