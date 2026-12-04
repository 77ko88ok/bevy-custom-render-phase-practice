**nu_ansi_term > display**

# Module: display

## Contents

**Structs**

- [`AnsiGenericString`](#ansigenericstring) - An `AnsiGenericString` includes a generic string type and a `Style` to
- [`AnsiGenericStrings`](#ansigenericstrings) - A set of `AnsiGenericStrings`s collected together, in order to be

**Functions**

- [`AnsiByteStrings`](#ansibytestrings) - A function to construct an `AnsiByteStrings` instance.
- [`AnsiStrings`](#ansistrings) - A function to construct an `AnsiStrings` instance.

**Type Aliases**

- [`AnsiByteString`](#ansibytestring) - An `AnsiByteString` represents a formatted series of bytes.  Use
- [`AnsiByteStrings`](#ansibytestrings) - A set of `AnsiByteString`s collected together, in order to be
- [`AnsiString`](#ansistring) - An ANSI String is a string coupled with the `Style` to display it
- [`AnsiStrings`](#ansistrings) - A set of `AnsiString`s collected together, in order to be written with a

---

## nu_ansi_term::display::AnsiByteString

*Type Alias*: `AnsiGenericString<'a, [u8]>`

An `AnsiByteString` represents a formatted series of bytes.  Use
`AnsiByteString` when styling text with an unknown encoding.



## nu_ansi_term::display::AnsiByteStrings

*Type Alias*: `AnsiGenericStrings<'a, [u8]>`

A set of `AnsiByteString`s collected together, in order to be
written with a minimum of control characters.



## nu_ansi_term::display::AnsiByteStrings

*Function*

A function to construct an `AnsiByteStrings` instance.

```rust
fn AnsiByteStrings<'a>(arg: &'a [AnsiByteString<'a>]) -> AnsiByteStrings<'a>
```



## nu_ansi_term::display::AnsiGenericString

*Struct*

An `AnsiGenericString` includes a generic string type and a `Style` to
display that string.  `AnsiString` and `AnsiByteString` are aliases for
this type on `str` and `\[u8]`, respectively.

**Generic Parameters:**
- 'a
- S

**Methods:**

- `fn write_to<W>(self: &Self, w: & mut W) -> std::io::Result<()>` - Write an `AnsiByteString` to an `io::Write`.  This writes the escape
- `fn style_ref(self: &Self) -> &Style` - Directly access the style
- `fn style_ref_mut(self: & mut Self) -> & mut Style` - Directly access the style mutably
- `fn as_str(self: &Self) -> &S` - Directly access the underlying string
- `fn title<I>(s: I) -> Self` - Produce an ANSI string that changes the title shown
- `fn hyperlink<I>(self: Self, url: I) -> Self` - Cause the styled ANSI string to link to the given URL
- `fn url_string(self: &Self) -> Option<&S>` - Get any URL associated with the string

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(input: I) -> AnsiGenericString<'a, S>`
- **Clone**
  - `fn clone(self: &Self) -> AnsiGenericString<'a, S>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## nu_ansi_term::display::AnsiGenericStrings

*Struct*

A set of `AnsiGenericStrings`s collected together, in order to be
written with a minimum of control characters.

**Generic Parameters:**
- 'a
- S

**Tuple Struct**: `(&'a [AnsiGenericString<'a, S>])`

**Methods:**

- `fn write_to<W>(self: &Self, w: & mut W) -> std::io::Result<()>` - Write `AnsiByteStrings` to an `io::Write`.  This writes the minimal

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## nu_ansi_term::display::AnsiString

*Type Alias*: `AnsiGenericString<'a, str>`

An ANSI String is a string coupled with the `Style` to display it
in a terminal.

Although not technically a string itself, it can be turned into
one with the `to_string` method.

# Examples

```
use nu_ansi_term::AnsiString;
use nu_ansi_term::Color::Red;

let red_string = Red.paint("a red string");
println!("{}", red_string);
```

```
use nu_ansi_term::AnsiString;

let plain_string = AnsiString::from("a plain string");
```



## nu_ansi_term::display::AnsiStrings

*Type Alias*: `AnsiGenericStrings<'a, str>`

A set of `AnsiString`s collected together, in order to be written with a
minimum of control characters.



## nu_ansi_term::display::AnsiStrings

*Function*

A function to construct an `AnsiStrings` instance.

```rust
fn AnsiStrings<'a>(arg: &'a [AnsiString<'a>]) -> AnsiStrings<'a>
```



