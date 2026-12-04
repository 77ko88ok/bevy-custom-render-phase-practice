**const_panic > fmt**

# Module: fmt

## Contents

**Modules**

- [`char_formatting`](#char_formatting) - `char`-formatted related items

**Structs**

- [`FmtArg`](#fmtarg) - Carries all of the configuration for formatting functions.
- [`IsCustomType`](#iscustomtype) - Marker type used as the [`PanicFmt::Kind`] for user-defined types.
- [`IsPanicFmt`](#ispanicfmt) - A marker type that proves that `S` implements
- [`IsStdType`](#isstdtype) - Marker type used as the [`PanicFmt::Kind`] associated type for std types.

**Enums**

- [`FmtKind`](#fmtkind) - What kind of formatting to do, either `Display` or `Debug`.
- [`NumberFmt`](#numberfmt) - What integers are formatted as.

**Traits**

- [`CoerceReturn`](#coercereturn) - Computes the type that the `T` argument is converted into by [`IsPanicFmt::coerce`].
- [`PanicFmt`](#panicfmt) - Trait for types that can be formatted by const panics.

**Type Aliases**

- [`CoerceReturnOutput`](#coercereturnoutput) - Computes the type that the `T` argument is converted into by [`IsPanicFmt::coerce`].

---

## const_panic::fmt::CoerceReturn

*Trait*

Computes the type that the `T` argument is converted into by [`IsPanicFmt::coerce`].

This trait is sealed, it's implemented by [`IsStdType`] and [`IsCustomType`],
and cannot be implemented by any other type.

**Methods:**

- `CoerceTo`: The type that the `T` argument is converted into.



## const_panic::fmt::CoerceReturnOutput

*Type Alias*: `<K as CoerceReturn>::CoerceTo`

Computes the type that the `T` argument is converted into by [`IsPanicFmt::coerce`].



## const_panic::fmt::FmtArg

*Struct*

Carries all of the configuration for formatting functions.

# Example

```rust
use const_panic::{ArrayString, FmtArg, StdWrapper};

// `StdWrapper` wraps references to std types to provide their `to_panicvals` methods
const ARRAY: &[&str] = &["3", "foo\nbar", "\0qux"];

// Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::DEBUG; ARRAY),
    r#"["3", "foo\nbar", "\x00qux"]"#
);

// Alternate-Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::ALT_DEBUG; ARRAY),
    concat!(
        "[\n",
        "    \"3\",\n",
        "    \"foo\\nbar\",\n",
        "    \"\\x00qux\",\n",
        "]",
    )
);

// Display formatting
assert_eq!(
    const_panic::concat_!(FmtArg::DISPLAY; ARRAY),
    "[3, foo\nbar, \x00qux]"
);

// Alternate-Display formatting
assert_eq!(
    const_panic::concat_!(FmtArg::ALT_DISPLAY; ARRAY),
    concat!(
        "[\n",
        "    3,\n",
        "    foo\n",
        "bar,\n",
        "    \x00qux,\n",
        "]",
    )
);

```

**Fields:**
- `indentation: u8` - How much indentation is needed for a field/array element.
- `is_alternate: bool` - Whether alternate formatting is being used.
- `fmt_kind: FmtKind` - Whether this is intended to be `Display` or `Debug` formatted.
- `number_fmt: NumberFmt` - What integers are formatted as: decimal, hexadecimal, or binary.

**Methods:**

- `fn pack(self: Self) -> PackedFmtArg` - Converts this `FmtArg` into a `PackedFmtArg`,
- `fn indent(self: Self) -> Self` - Increments the indentation by [`INDENTATION_STEP`] spaces.
- `fn unindent(self: Self) -> Self` - Decrement the indentation by [`INDENTATION_STEP`] spaces.
- `fn set_alternate(self: Self, is_alternate: bool) -> Self` - Sets whether alternate formatting is enabled
- `fn set_display(self: Self) -> Self` - Changes the formatting to `Display`.
- `fn set_debug(self: Self) -> Self` - Changes the formatting to `Debug`.
- `fn set_hex(self: Self) -> Self` - Changes the formatting to `Debug`, and number formatting to `Hexadecimal`.
- `fn set_bin(self: Self) -> Self` - Changes the formatting to `Debug`, and number formatting to `Binary`.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## const_panic::fmt::FmtKind

*Enum*

What kind of formatting to do, either `Display` or `Debug`.

**Variants:**
- `Debug` - `Debug` formatting
- `Display` - `Display` formatting

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## const_panic::fmt::IsCustomType

*Struct*

Marker type used as the [`PanicFmt::Kind`] for user-defined types.

**Unit Struct**

**Traits:** CoerceReturn



## const_panic::fmt::IsPanicFmt

*Struct*

A marker type that proves that `S` implements
[`PanicFmt<This = T, Kind = K>`](PanicFmt).

Used by const_panic macros to coerce both standard library and
user-defined types into some type that has a `to_panicvals` method.


**Generic Parameters:**
- S
- T
- K

**Methods:**

- `fn infer(self: Self, _: &S) -> Self` - Infers the `S` type parameter with the argument.
- `fn coerce<'a>(self: Self, x: &'a T) -> CoerceReturnOutput<&'a T, K>` - For coercing `&T` to `StdWrapper<&T>`.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## const_panic::fmt::IsStdType

*Struct*

Marker type used as the [`PanicFmt::Kind`] associated type for std types.

**Unit Struct**

**Traits:** CoerceReturn



## const_panic::fmt::NumberFmt

*Enum*

What integers are formatted as.

**Variants:**
- `Decimal` - Formatted as decimal.
- `Binary` - Formatted as binary, eg: `101`, `0b110`.
- `Hexadecimal` - Formatted as hexadecimal, eg: `FAD`, `0xDE`.

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## const_panic::fmt::PanicFmt

*Trait*

Trait for types that can be formatted by const panics.

# Implementor

Implementors are expected to also define this inherent method to format the type:
```rust
# use const_panic::fmt::{FmtArg, IsCustomType, PanicFmt};
# use const_panic::PanicVal;
# struct Foo;
# impl Foo {
const fn to_panicvals<'a>(&'a self, f: FmtArg) -> [PanicVal<'a>; <Self as PanicFmt>::PV_COUNT]
# { loop{} }
# }
# impl PanicFmt for Foo {
#   type This = Self;
#   type Kind = IsCustomType;
#   const PV_COUNT: usize = 1;
# }
```
The returned [`PanicVal`](crate::PanicVal) can also be `PanicVal<'static>`.

# Implementation examples

This trait can be implemented in these ways (in increasing order of verbosity):
- Using the [`PanicFmt` derive] macro
(requires the opt-in `"derive"` feature)
- Using the [`impl_panicfmt`](impl_panicfmt#examples) macro
(requires the default-enabled `"non_basic"` feature)
- Using the [`flatten_panicvals`](flatten_panicvals#examples) macro
(requires the default-enabled `"non_basic"` feature)
- Using no macros at all

### Macro-less impl

Implementing this trait for a simple enum without using macros.

```rust
use const_panic::{ArrayString, FmtArg, PanicFmt, PanicVal};

// `ArrayString` requires the "non_basic" crate feature (enabled by default),
// everything else in this example works with no enabled crate features.
assert_eq!(
    ArrayString::<99>::concat_panicvals(&[
        &Foo::Bar.to_panicvals(FmtArg::DEBUG),
        &[PanicVal::write_str(",")],
        &Foo::Baz.to_panicvals(FmtArg::DEBUG),
        &[PanicVal::write_str(",")],
        &Foo::Qux.to_panicvals(FmtArg::DEBUG),
    ]).unwrap(),
    "Bar,Baz,Qux",
);


enum Foo {
    Bar,
    Baz,
    Qux,
}

impl PanicFmt for Foo {
    type This = Self;
    type Kind = const_panic::IsCustomType;
    const PV_COUNT: usize = 1;
}

impl Foo {
    pub const fn to_panicvals(self, _: FmtArg) -> [PanicVal<'static>; Foo::PV_COUNT] {
        match self {
            Self::Bar => [PanicVal::write_str("Bar")],
            Self::Baz => [PanicVal::write_str("Baz")],
            Self::Qux => [PanicVal::write_str("Qux")],
        }
    }
}

```
[`PanicFmt` derive]: derive@crate::PanicFmt
[`PanicFmt`]: trait@crate::fmt::PanicFmt
[`impl_panicfmt`]: crate::impl_panicfmt
[`flatten_panicvals`]: crate::flatten_panicvals

**Methods:**

- `This`: The type after dereferencing all references.
- `Kind`: Whether this is a user-defined type or standard library type.
- `PV_COUNT`: The length of the array returned in `Self::to_panicvals`
- `PROOF`: A marker type that proves that `Self` implements `PanicFmt`.



## Module: char_formatting

`char`-formatted related items



