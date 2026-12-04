**const_panic > fmt > non_basic_fmt**

# Module: fmt::non_basic_fmt

## Contents

**Structs**

- [`ComputePvCount`](#computepvcount) - For computing the [`PanicFmt::PV_COUNT`] of a struct or enum variant,
- [`Separator`](#separator) - For [alternate flag]-aware separation of fields, collection elements, etc.

**Enums**

- [`Delimiter`](#delimiter) - For outputting an [alternate flag]-aware delimiter.
- [`IsLast`](#islast) - For telling [`Separator`] whether it comes after the last field or not.
- [`TypeDelim`](#typedelim) - Whether a struct or variant is Tupled or Braced.

**Constants**

- [`COMMA_SEP`](#comma_sep) - An [alternate-flag-aware] comma separator for use between fields or elements.
- [`COMMA_TERM`](#comma_term) - An [alternate-flag-aware] comma for use after the last field or element.
- [`INDENTATION_STEP`](#indentation_step) - How much indentation (in spaces) is added with [`FmtArg::indent`],

**Type Aliases**

- [`ShortString`](#shortstring) - A stack allocated string type that's convertible into

---

## const_panic::fmt::non_basic_fmt::COMMA_SEP

*Constant*: `Separator`

An [alternate-flag-aware] comma separator for use between fields or elements.

When the alternate flag is enabled, this puts each field/element on its own line.

# Example

```rust
use const_panic::{
    fmt::{self, FmtArg},
    ArrayString,
    flatten_panicvals,
};

// Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::DEBUG;
        open: fmt::OpenBracket,
            100u8, fmt::COMMA_SEP,
            false, fmt::COMMA_SEP,
            [0u16; 0], fmt::COMMA_SEP,
            // fmt::COMMA_TERM always goes after the last field
            debug: "really", fmt::COMMA_TERM,
        close: fmt::CloseBracket,
    ),
    "[100, false, [], \"really\"]"
);


// Alternate-Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::ALT_DEBUG;
        open: fmt::OpenBracket,
            100u8, fmt::COMMA_SEP,
            false, fmt::COMMA_SEP,
            [0u16; 0], fmt::COMMA_SEP,
            // fmt::COMMA_TERM always goes after the last field
            debug: "really", fmt::COMMA_TERM,
        close: fmt::CloseBracket,
    ),
    concat!(
        "[\n",
        "    100,\n",
        "    false,\n",
        "    [],\n",
        "    \"really\",\n",
        "]",
    )
);

```

[alternate-flag-aware]: crate::FmtArg#structfield.is_alternate



## const_panic::fmt::non_basic_fmt::COMMA_TERM

*Constant*: `Separator`

An [alternate-flag-aware] comma for use after the last field or element.

For an example, you can look at [the one for `COMMA_SEP`](COMMA_SEP#example)

When the alternate flag is enabled, this puts each field/element on its own line.

[alternate-flag-aware]: crate::FmtArg#structfield.is_alternate



## const_panic::fmt::non_basic_fmt::ComputePvCount

*Struct*

For computing the [`PanicFmt::PV_COUNT`] of a struct or enum variant,
with the [`call`](ComputePvCount::call) method.

This assumes that you write the `to_panicvals` method like in  the
[`flatten_panicvals` examples](crate::flatten_panicvals#examples)

# Examples

These examples demonstrates how to use this type by itself,
for a more complete example you can look at the
[`flatten_panicvals` examples](crate::flatten_panicvals#examples)

### Struct

```rust
use const_panic::{ComputePvCount, PanicFmt};

struct Foo<'a> {
    x: u32,
    y: &'a [&'a str],
    z: Bar,
}
# type Bar = u8;

impl PanicFmt for Foo<'_> {
    type This = Self;
    type Kind = const_panic::IsCustomType;
     
    const PV_COUNT: usize = ComputePvCount{
        field_amount: 3,
        summed_pv_count:
            u32::PV_COUNT +
            <&[&str]>::PV_COUNT +
            <Bar>::PV_COUNT,
        delimiter: const_panic::TypeDelim::Braced,
    }.call();
}

assert_eq!(Foo::PV_COUNT, 12);

```

### Enum

```rust
use const_panic::{ComputePvCount, PanicFmt};

enum Foo {
    Bar,
    Baz(u32, u64),
}
# type Bar = u8;

impl PanicFmt for Foo {
    type This = Self;
    type Kind = const_panic::IsCustomType;
     
    const PV_COUNT: usize = const_panic::utils::slice_max_usize(&[
        ComputePvCount{
            field_amount: 0,
            summed_pv_count: 0,
            delimiter: const_panic::TypeDelim::Braced,
        }.call(),
        ComputePvCount{
            field_amount: 2,
            summed_pv_count: <u32>::PV_COUNT + <u64>::PV_COUNT,
            delimiter: const_panic::TypeDelim::Tupled,
        }.call(),
    ]);
}

assert_eq!(Foo::PV_COUNT, 7);

```






**Fields:**
- `field_amount: usize` - The amount of fields in the struct
- `summed_pv_count: usize` - The summed up amount of `PanicVal`s that all the fields produce.
- `delimiter: TypeDelim` - Whether it's a tupled or braced struct/variant.

**Methods:**

- `fn call(self: &Self) -> usize` - Does the computation.



## const_panic::fmt::non_basic_fmt::Delimiter

*Enum*

For outputting an [alternate flag]-aware delimiter.

This was created for formatting structs and enum variants,
so these delimiters have spaces around them to follow the <br>
`Foo { bar: baz }`, `Foo(bar)`, and `[foo, bar]` style.

# Example

```rust
use const_panic::{
    fmt::{self, FmtArg},
    ArrayString,
    flatten_panicvals,
};

// Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::DEBUG;
        open: fmt::EmptyDelimiter,
            100u8, fmt::COMMA_SEP,
            false, fmt::COMMA_SEP,
            [0u16; 0], fmt::COMMA_SEP,
            // parenthesizing to pass this as a non-literal
            // otherwise the string is Display formatted
            ("really"), fmt::COMMA_TERM,
        close: "",
    ),
    " 100, false, [], \"really\""
);


// Alternate-Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::ALT_DEBUG;
        open: fmt::EmptyDelimiter,
            100u8, fmt::COMMA_SEP,
            false, fmt::COMMA_SEP,
            [0u16; 0], fmt::COMMA_SEP,
            ("really"), fmt::COMMA_TERM,
        close: "",
    ),
    concat!(
        "\n",
        "    100,\n",
        "    false,\n",
        "    [],\n",
        "    \"really\",\n",
    )
);

```

[alternate flag]: crate::FmtArg#structfield.is_alternate

**Variants:**
- `OpenParen` - `(`
- `CloseParen` - `)`
- `OpenBracket` - `[`
- `CloseBracket` - `]`
- `OpenBrace` - ` { `
- `CloseBrace` - ` }`
- `Empty` - An empty delimiter,

**Methods:**

- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 1]` - Converts this `Delimiter` into an array of one `PanicVal`
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'static>` - Converts this `Delimiter` into a `PanicVal`

**Traits:** Copy, PanicFmt, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## const_panic::fmt::non_basic_fmt::INDENTATION_STEP

*Constant*: `u8`

How much indentation (in spaces) is added with [`FmtArg::indent`],
and removed with [`FmtArg::unindent`].

[The FmtArg.indentation field](crate::FmtArg#structfield.indentation)
is used by [`fmt::Delimiter`](crate::fmt::Delimiter)
and by [`fmt::Separator`](crate::fmt::Separator),
when the [`is_alternate`](crate::FmtArg#structfield.is_alternate) flag is enabled.



## const_panic::fmt::non_basic_fmt::IsLast

*Enum*

For telling [`Separator`] whether it comes after the last field or not.

**Variants:**
- `Yes` - after the last field
- `No` - before the last field

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## const_panic::fmt::non_basic_fmt::Separator

*Struct*

For [alternate flag]-aware separation of fields, collection elements, etc.

# Example

```rust
use const_panic::{
    fmt::{self, FmtArg, IsLast, Separator},
    ArrayString,
    flatten_panicvals,
};

const SEMICOLON_SEP: Separator = Separator::new(";", IsLast::No);
const SEMICOLON_TERM: Separator = Separator::new(";", IsLast::Yes);

// Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::DEBUG;
        open: fmt::OpenBrace,
            debug: "foo", SEMICOLON_SEP,
            [3u8, 5, 8], SEMICOLON_SEP,
            false, SEMICOLON_TERM,
        close: fmt::CloseBrace,
    ),
    // the space before the brace is because Delimiter is intended for
    // formatting structs and enum variants.
    " { \"foo\"; [3, 5, 8]; false }"
);


// Alternate-Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::ALT_DEBUG;
        open: fmt::OpenBrace,
            debug: "foo", SEMICOLON_SEP,
            debug: [3u8, 5, 8], SEMICOLON_SEP,
            false, SEMICOLON_TERM,
        close: fmt::CloseBrace,
    ),
    concat!(
        " {\n",
        "    \"foo\";\n",
        "    [3, 5, 8];\n",
        "    false;\n",
        "}",
    )
);
```

[alternate flag]: crate::FmtArg#structfield.is_alternate

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn new(string: &'a str, is_last_field: IsLast) -> Self` - Constructs a `Separator` from a custom separator.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 1]` - Converts this `Separator` into an array of one `PanicVal`.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'static>` - Converts this `Separator` into a `PanicVal`.

**Traits:** PanicFmt, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## const_panic::fmt::non_basic_fmt::ShortString

*Type Alias*: `crate::ArrayString<SHORT_STRING_CAP>`

A stack allocated string type that's convertible into
[`PanicVal<'static>`](PanicVal),
with [`SHORT_STRING_CAP`] capacity.

# Example

```rust
use const_panic::{
    fmt::ShortString,
    ArrayString, FmtArg, PanicVal,
};

let pv: PanicVal<'static> =
    PanicVal::write_short_str(ShortString::new("3,13,21,34,55,89"));

assert_eq!(ArrayString::<20>::from_panicvals(&[pv]).unwrap(), "3,13,21,34,55,89");


let pv_debug: PanicVal<'static> =
    PanicVal::from_short_str(ShortString::new("foo\n\0bar"), FmtArg::DEBUG);

assert_eq!(
    ArrayString::<20>::from_panicvals(&[pv_debug]).unwrap(),
    "\"foo\\n\\x00bar\"",
);

```



## const_panic::fmt::non_basic_fmt::TypeDelim

*Enum*

Whether a struct or variant is Tupled or Braced.

Unit structs/variants are considered braced.

# Example

### Formatting

```rust
use const_panic::{
    fmt::{self, FmtArg, TypeDelim},
    ArrayString,
    flatten_panicvals,
};

{
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG;
            "Foo",
            open: TypeDelim::Tupled.open(),
                10u8, fmt::COMMA_SEP,
                false, fmt::COMMA_TERM,
            close: TypeDelim::Tupled.close(),
        ),
        "Foo(10, false)"
    );
}

{
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG;
            "Bar",
            open: TypeDelim::Braced.open(),
                "x: ", debug: "hello", fmt::COMMA_SEP,
                "y: ", true, fmt::COMMA_TERM,
            close: TypeDelim::Braced.close(),
        ),
        "Bar { x: \"hello\", y: true }"
    );
}

```


**Variants:**
- `Tupled` - A `Foo(Bar)` type or variant
- `Braced` - A `Foo{bar: Baz}` type or variant

**Methods:**

- `fn get_open_and_close(self: Self) -> (Delimiter, Delimiter)` - Gets the delimiters that surround the fields of a struct or variant.
- `fn open(self: Self) -> Delimiter` - Gets the group delimiter that precedes the fields of a struct or variant.
- `fn close(self: Self) -> Delimiter` - Gets the group delimiter that follows the fields of a struct or variant.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



