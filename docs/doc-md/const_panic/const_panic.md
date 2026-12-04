**const_panic**

# Module: const_panic

## Contents

**Modules**

- [`fmt`](#fmt) - Formatting-related items
- [`utils`](#utils) - Utility functions

**Macros**

- [`coerce_fmt`](#coerce_fmt) - Coerces `$reff` to a type that has a `to_panicvals` method,
- [`concat_`](#concat_) - Concatenates [`PanicFmt`] constants into a `&'static str`
- [`concat_assert`](#concat_assert) - Asserts that `$condition` is true.
- [`concat_panic`](#concat_panic) - Panics with the concanenation of the arguments.
- [`flatten_panicvals`](#flatten_panicvals) - Formats multiple values into an array of `PanicVal`s.
- [`impl_panicfmt`](#impl_panicfmt) - Implements the [`PanicFmt`](crate::fmt::PanicFmt)
- [`inline_macro`](#inline_macro) - Helper macro for defining and using a `macro_rules!` macro inline.
- [`unwrap_err`](#unwrap_err) - Gets the value in the `Err` variant.
- [`unwrap_ok`](#unwrap_ok) - Gets the value in the `Ok` variant.
- [`unwrap_some`](#unwrap_some) - Gets the value in the `Some` variant.

---

## const_panic::coerce_fmt

*Declarative Macro*

Coerces `$reff` to a type that has a `to_panicvals` method,
which is expected to return a `[PanicVal<'_>; LEN]`.

# Limitations

Arguments to the formatting/panicking macros must have a fully inferred concrete type, 
because `const_panic` macros use duck typing to call methods on those arguments.

One effect of that limitation is that you will have to pass suffixed 
integer literals (eg: `100u8`) when those integers aren't inferred to be a concrete type.

# Example

This example uses [`const_panic::ArrayString`](crate::ArrayString)
to show what the values format into,
which requires the `"non_basic"` crate feature (enabled by default).

```rust
use const_panic::{ArrayString, FmtArg, IsCustomType, PanicFmt, PanicVal, coerce_fmt};

type AS = ArrayString<100>;

assert_eq!(
    AS::from_panicvals(&coerce_fmt!(100u8).to_panicvals(FmtArg::DEBUG)).unwrap(),
    "100",
);

assert_eq!(
    AS::from_panicvals(&coerce_fmt!("hello\n").to_panicvals(FmtArg::DEBUG)).unwrap(),
    r#""hello\n""#,
);

assert_eq!(
    AS::from_panicvals(&coerce_fmt!(IsReal::No).to_panicvals(FmtArg::DEBUG)).unwrap(),
    "No",
);

assert_eq!(
    AS::from_panicvals(&coerce_fmt!(IsReal::Yes).to_panicvals(FmtArg::DEBUG)).unwrap(),
    "Yes",
);



enum IsReal{Yes, No}

// All the code below manually implements panic formatting for a field-less enum.
// This can be written concisely with the `PanicFmt` derive or `impl_panicfmt` macro.
impl PanicFmt for IsReal {
    type This = Self;
    type Kind = IsCustomType;
    const PV_COUNT: usize = 1;
}

impl IsReal {
    pub const fn to_panicvals(&self, _f: FmtArg) -> [PanicVal<'_>; IsReal::PV_COUNT] {
        let x = match self {
            Self::Yes => "Yes",
            Self::No => "No",
        };
        [PanicVal::write_str(x)]
    }
}

```

```rust
macro_rules! coerce_fmt {
    ($reff:expr) => { ... };
}
```



## const_panic::concat_

*Declarative Macro*

Concatenates [`PanicFmt`] constants into a `&'static str`

This formats arguments the same as the [`concat_panic`] macro,
also requiring the arguments to be constant expressions.

# Example

### Basic

```rust
use const_panic::concat_;

assert_eq!(concat_!("array: ", &[3u8, 5, 8, 13]), "array: [3, 5, 8, 13]");

```

### Formatted

```rust
use const_panic::concat_;

assert_eq!(concat_!({?}: get_message(), {}: get_message()), r#""hello"hello"#);

const fn get_message() -> &'static str {
    "hello"
}

```

[`PanicFmt`]: crate::fmt::PanicFmt
[`concat_panic`]: macro@crate::concat_panic


```rust
macro_rules! concat_ {
    () => { ... };
    ($($args:tt)*) => { ... };
}
```



## const_panic::concat_assert

*Declarative Macro*

Asserts that `$condition` is true.

When only the `$condition` argument is passed,
this delegates to the [`core::assert`] macro.

When two or more arguments are passed,
this panics with formatting by delegating the second and remaining arguments
to the [`concat_panic`](macro@crate::concat_panic) macro.

### Examples

### Formatted assertion

```compile_fail
use const_panic::concat_assert;

const ONE: Even = Even::new(1);

struct Even(u32);

impl Even {
    #[track_caller]
    const fn new(n: u32) -> Self {
        concat_assert!(n % 2 == 0, "\nexpected the argument to be even, found: ", n);
         
        Even(n)
    }
}
```
the above code errors with this message:
```text
error[E0080]: evaluation of constant value failed
 --> src/macros/concat_assert.rs:16:19
  |
4 | const ONE: Even = Even::new(1);
  |                   ^^^^^^^^^^^^ the evaluated program panicked at '
expected the argument to be even, found: 1', src/macros/concat_assert.rs:4:19

```

### More formatting

This example demonstrates what error non-`#[track_caller]` functions produce,
and uses the `"non_basic"` feature(enabled by default).

```compile_fail
use const_panic::concat_assert;

const SUM: u64 = sum(&[3, 5, 8], 1..40);

const fn sum(mut slice: &[u32], range: std::ops::Range<usize>) -> u64 {
    concat_assert!(
        range.start <= range.end && range.end <= slice.len(),
        "\ncannot index slice of length `", slice.len(),
        "` with `", range, "` range"
    );
     
    let mut sum = 0u64;
     
    while let [curr, ref rem @ ..] = *slice {
        sum += curr as u64;
         
        slice = rem;
    }
     
    sum
}
```
the above code errors with this message:
```text
error[E0080]: evaluation of constant value failed
  --> src/macros/concat_assert.rs:52:5
   |
6  |   const SUM: u64 = sum(&[3, 5, 8], 1..40);
   |                    ---------------------- inside `SUM` at src/macros/concat_assert.rs:6:18
...
9  | /     concat_assert!(
10 | |         range.start <= range.end && range.end <= slice.len(),
11 | |         "\ncannot index slice of length `", slice.len(),
12 | |         "` with `", range, "` range"
13 | |     );
   | |     ^
   | |     |
   | |_____the evaluated program panicked at '
cannot index slice of length `3` with `1..40` range', src/macros/concat_assert.rs:9:5
   |       inside `_doctest_main_src_macros_concat_assert_rs_46_0::sum` at /home/matias/Documents/proyectos programacion/const_panic/src/macros.rs:240:21
   |
   = note: this error originates in the macro `$crate::concat_panic` (in Nightly builds, run with -Z macro-backtrace for more info)
```

### Unformatted assertion

When only the `$condition` argument is passed,
this delegates to the [`core::assert`] macro.

```compile_fail
use const_panic::concat_assert;

const _: () = concat_assert!(cfg!(any(feature = "foo", feature = "bar")) );
```
the above code errors with this message:
```text
error[E0080]: evaluation of constant value failed
 --> src/macros/concat_assert.rs:48:15
  |
6 | const _: () = concat_assert!(cfg!(any(feature = "foo", feature = "bar")) );
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the evaluated program panicked at 'assertion failed: cfg!(any(feature = \"foo\", feature = \"bar\"))', src/macros/concat_assert.rs:6:15
  |
  = note: this error originates in the macro `assert` (in Nightly builds, run with -Z macro-backtrace for more info)
```



```rust
macro_rules! concat_assert {
    ($condition:expr $(,)?) => { ... };
    ($condition:expr, $($fmt:tt)*) => { ... };
}
```



## const_panic::concat_panic

*Declarative Macro*

Panics with the concanenation of the arguments.

[**Examples below**](#examples)

# Syntax

This macro uses this syntax:
```text
concat_panic!(
    $($fmtarg:expr;)?
    $(
        $( $format_override:tt: )? $arg_to_fmt:expr
    ),*
    $(,)?
)
```

`$fmtarg` is an optional [`FmtArg`](crate::FmtArg) argument
which defaults to `FmtArg::DEBUG`,
determining how non-literal `$arg_to_fmt` arguments are formatted.

[`$format_override`](#formatting-overrides) overrides the `$fmtarg` argument,
changing how that `$arg_to_fmt` argument is formatted.

# Formatting

Literals are Display formatted by default, so that you can pass string literals 
without worrying about what the current formatting settings are.

Expressions are formatted as determined by the `$fmtarg` argument.

Note that literals inside parentheses (eg: `(100)`) are considered expressions
by this macro.

### Formatting overrides

You can override how an argument is formatted by prefixing the argument expression with 
any of the options below:
- `debug:` or `{?}:`: `Debug` formats the argument.
- `alt_debug:` or `{#?}:`: alternate-`Debug` formats the argument.
- `display:` or `{}:`: `Display` formats the argument.
- `alt_display:` or `{#}:`: alternate-`Display` formats the argument.
- `bin:` or `{b}:`: `Debug` formats the argument, with binary-formatted numbers.
- `alt_bin:` or `{#b}:`:
alternate-`Debug` formats the argument, with binary-formatted numbers.
- `hex:` or `{X}:`:
`Debug` formats the argument, with hexadecimal-formatted numbers.
- `alt_hex:` or `{#X}:`:
alternate-`Debug` formats the argument, with hexadecimal-formatted numbers.

### String formatting

String expressions are debug-formatted like this:
- Prepending and appending the double quote character (`"`).
- Escaping the `'\t'`,`'\n'`,`'\r'`,`'\\'`, `'\''`, and`'\"'` characters.
- Escaping control characters with `\xYY`, 
where `YY` is the hexadecimal value of the control character.

# Limitations

Arguments to the formatting/panicking macros must have a fully inferred concrete type, 
because `const_panic` macros use duck typing to call methods on those arguments.

One effect of that limitation is that you will have to pass suffixed 
integer literals (eg: `100u8`) when those integers aren't inferred to be a concrete type.

# Examples

### `Odd`-type

```rust, compile_fail
use const_panic::concat_panic;

use odd::Odd;

# fn main(){
const _: Odd = match Odd::new(3 * 4) {
    Ok(x) => x,
    Err(x) => concat_panic!("\nexpected odd number, got `", x, "`"),
};
# }

mod odd {
    pub struct Odd(u32);

    impl Odd {
        pub const fn new(n: u32) -> Result<Odd, Even> {
            if n % 2 == 1 {
                Ok(Odd(n))
            } else {
                Err(Even(n))
            }
        }
    }

#   /*
    #[derive(const_panic::PanicFmt))]
#   */
    pub struct Even(u32);
#
#   impl const_panic::PanicFmt for Even {
#       type This = Self;
#       type Kind = const_panic::IsCustomType;
#       const PV_COUNT: usize = 1;
#   }
#   impl Even {
#       pub const fn to_panicvals(
#           &self,
#           f: const_panic::FmtArg,
#       ) -> [const_panic::PanicVal<'static>; 1] {
#           const_panic::StdWrapper(&self.0).to_panicvals(f)
#       }
#   }
}

```
produces this compile-time error:
```text
error[E0080]: evaluation of constant value failed
  --> src/macros.rs:188:15
   |
10 |     Err(x) => concat_panic!("\nexpected odd number, got `", x, "`"),
   |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the evaluated program panicked at '
expected odd number, got `12`', src/macros.rs:10:15
   |
   = note: this error originates in the macro `concat_panic` (in Nightly builds, run with -Z macro-backtrace for more info)

```


### All the syntax

This example demonstrates using all of the syntax of this macro.

```compile_fail
use const_panic::{FmtArg, concat_panic, fmt};

const _: () = concat_panic!{
    // the optional `$fmtarg` parameter.
    // If this argument isn't passed, it defaults to `FmtArg::DEBUG`
    FmtArg::ALT_DEBUG;

    "\n\nshowing off literals:\n",
    100u8,
    "hello",

    "\n\nnon-literals with formatting determined by the $fmtarg parameter:\n",
    // this is considered a non-literal, because it's inside other tokens.
    ("a non-literal"),
    [100u8, 200],

    "\n\nexplicitly debug formatted:\n",
    debug: "foo",
    // `{?}:` is The same as `debug:`
    {?}: "bar",

    "\n\nalternate debug formatted:\n",
    alt_debug: ["foo"],
    // `{#?}:` is The same as `alt_debug:`
    {#?}: "bar",

    "\n\ndisplay formatted:\n",
    display: "baz",
    // `{}:` is The same as `display:`
    {}: ["qux", "aaa"],

    "\n\nalternate display formatted:",
    alt_display: ["bbb", "ccc"],
    // `{#}:` is The same as `alt_display:`
    {#}: ["bbb", "ccc"],

    "\n\nbinary formatted:\n",
    bin: [3u8, 5, 8, 13],
    // `{b}:` is The same as `bin:`
    {b}: [3u8, 5, 8, 13],

    "\n\nalternate-binary formatted:\n",
    alt_bin: [21u8, 34, 55, 89],
    // `{#b}:` is The same as `alt_bin:`
    {#b}: [21u8, 34, 55, 89],

    "\n\nhexadecimal formatted:\n",
    hex: [3u8, 5, 8, 13],
    // `{X}:` is The same as `hex:`
    {X}: [3u8, 5, 8, 13],

    "\n\nalternate-hexadecimal formatted:\n",
    alt_hex: [21u8, 34, 55, 89],
    // `{#X}:` is The same as `alt_hex:`
    {#X}: [21u8, 34, 55, 89],

    "\n\n",
};

```
The above code produces this compile-time error:
```text
error[E0080]: evaluation of constant value failed
  --> src/macros.rs:186:15
   |
6  |   const _: () = concat_panic!{
   |  _______________^
7  | |     // the optional `$fmtarg` parameter.
8  | |     // If this argument isn't passed, it defaults to `FmtArg::DEBUG`
9  | |     FmtArg::ALT_DEBUG;
...  |
60 | |     "\n\n",
61 | | };
   | |_^ the evaluated program panicked at '

showing off literals:
100hello

non-literals with formatting determined by the $fmtarg parameter:
"a non-literal"[
    100,
    200,
]

explicitly debug formatted:
"foo""bar"

alternate debug formatted:
[
    "foo",
]"bar"

display formatted:
baz[qux, aaa]

alternate display formatted:[
    bbb,
    ccc,
][
    bbb,
    ccc,
]

binary formatted:
[11, 101, 1000, 1101][11, 101, 1000, 1101]

alternate-binary formatted:
[
    0b10101,
    0b100010,
    0b110111,
    0b1011001,
][
    0b10101,
    0b100010,
    0b110111,
    0b1011001,
]

hexadecimal formatted:
[3, 5, 8, D][3, 5, 8, D]

alternate-hexadecimal formatted:
[
    0x15,
    0x22,
    0x37,
    0x59,
][
    0x15,
    0x22,
    0x37,
    0x59,
]

', src/macros.rs:6:15
   |
   = note: this error originates in the macro `concat_panic` (in Nightly builds, run with -Z macro-backtrace for more info)

error: aborting due to previous error

```


```rust
macro_rules! concat_panic {
    ($($args:tt)*) => { ... };
}
```



## const_panic::flatten_panicvals

*Declarative Macro*

Formats multiple values into an array of `PanicVal`s.

The `flatten`ing part comes from the fact that each argument
is converted to an array of `PanicVal`,
which are then concatenated into a single array.

# Arguments

The syntax for this macro is
```text
flatten_panicvals!(
    $fmtarg:expr $(, $pv_count:expr)?;
    $(
        $($Type:ty => )? $($format_override:tt :)? $arg_to_fmt:expr
    ),*
    $()?
)
```

`$fmtarg` is a [`FmtArg`](crate::FmtArg) argument
which determines how non-literal `$arg_to_fmt` arguments are formatted.

`$pv_count` is an optional argument which overrides the length of the array
that this returns.
<br>If this argument is smaller than the flattened arrays would create,
it produces a compile-time error.
If this is larger, this fills the trailing elements with `PanicVal::EMPTY`.

[`$format_override`](#formatting-overrides) overrides the `$fmtarg` argument,
changing how that `$arg_to_fmt` argument is formatted.

`$arg_to_fmt` are the formatted arguments,
which must implement the [`PanicFmt`](crate::fmt::PanicFmt) trait.


If the `$Type =>` syntax is used, this calls the `to_panicvals`
method on `$arg_to_fmt`.<br>
If the `$Type =>` syntax is *not* used, this calls the `to_panicval`
method on `$arg_to_fmt`.

These are the signatures of those methods:
```rust
# use const_panic::{FmtArg, PanicFmt, PanicVal};
# struct Foo;
#
# impl PanicFmt for Foo {
#    type This = Self;
#    type Kind = const_panic::IsCustomType;
#    const PV_COUNT: usize = 1;
# }
# impl Foo {
const fn to_panicvals(&self, f: FmtArg) -> [PanicVal<'_>; <Foo as PanicFmt>::PV_COUNT]
#   { loop{} }
# }
```
```rust
# use const_panic::{FmtArg, PanicVal};
# struct Bar;
#
# impl Bar {
const fn to_panicval(&self, f: FmtArg) -> PanicVal<'_>
#   { loop{} }
# }
```

### Parsing limitation

Because of limitations of `macro_rules!` macros,
you'll sometimes need to wrap `$arg_to_fmt` arguments in parentheses to fix
this error:
```text
error: expected type, found `foo`
```


# Formatting

Literals are Display formatted by default, so that you can pass string literals 
without worrying about what the current formatting settings are.

Expressions are formatted as determined by the `$fmtarg` argument.

Note that literals inside parentheses (eg: `(100)`) are considered expressions
by this macro.

### Formatting overrides

You can override how an argument is formatted by prefixing the argument expression with 
any of the options below:
- `debug:` or `{?}:`: `Debug` formats the argument.
- `alt_debug:` or `{#?}:`: alternate-`Debug` formats the argument.
- `display:` or `{}:`: `Display` formats the argument.
- `alt_display:` or `{#}:`: alternate-`Display` formats the argument.
- `bin:` or `{b}:`: `Debug` formats the argument, with binary-formatted numbers.
- `alt_bin:` or `{#b}:`:
alternate-`Debug` formats the argument, with binary-formatted numbers.
- `hex:` or `{X}:`:
`Debug` formats the argument, with hexadecimal-formatted numbers.
- `alt_hex:` or `{#X}:`:
alternate-`Debug` formats the argument, with hexadecimal-formatted numbers.

- `open`: increments `$fmtarg`'s indentation by [`fmt::INDENTATION_STEP`]
before formatting the argument, and uses Display formatting for that argument.

- `close`: decrements `$fmtarg`'s indentation by [`fmt::INDENTATION_STEP`]
before formatting the argument, and uses Display formatting for that argument.

[`fmt::INDENTATION_STEP`]: crate::fmt::INDENTATION_STEP

### String formatting

String expressions are debug-formatted like this:
- Prepending and appending the double quote character (`"`).
- Escaping the `'\t'`,`'\n'`,`'\r'`,`'\\'`, `'\''`, and`'\"'` characters.
- Escaping control characters with `\xYY`, 
where `YY` is the hexadecimal value of the control character.


# Examples

[Struct](#struct-formatting) and [Enum](#enum-formatting) Formatting examples below.

### Basic

```rust
use const_panic::{ArrayString, FmtArg, flatten_panicvals};


assert_eq!(
    ArrayString::<999>::from_panicvals(
        // Formatting literals
        &flatten_panicvals!(FmtArg::DEBUG; 100u8, "hello")
    ).unwrap(),
    "100hello"
);

assert_eq!(
    ArrayString::<999>::from_panicvals(
        // Formatting non-literals.
        // `"foo"` is considered a non-literal, because it's inside other tokens.
        &flatten_panicvals!(FmtArg::ALT_DEBUG; ("foo"), [100u8, 200])
    ).unwrap(),
    concat!(
        "\"foo\"[\n",
        "    100,\n",
        "    200,\n",
        "]",
    )
);

assert_eq!(
    ArrayString::<999>::from_panicvals(&
        // Alternate-Debug Formatting composite types.
        flatten_panicvals!(
            FmtArg::ALT_DEBUG;
            Foo => Foo(3, "5"),
            ", ",
            Bar => Bar{x: "hello"}
        )
    ).unwrap(),
    concat!(
        "Foo(\n",
        "    3,\n",
        "    \"5\",\n",
        "), Bar {\n",
        "    x: \"hello\",\n",
        "}",
    )
);

assert_eq!(
    ArrayString::<999>::from_panicvals(&
        // Overriding the formatting of arguments.
        //
        // The `open` and `close` overrides are demonstrated in the
        // struct and enum examples.
        flatten_panicvals!(
            FmtArg::DEBUG;
            Foo => display: Foo(3, "5"),
            debug: ", ",
            Bar => Bar{x: "hello"}
        )
    ).unwrap(),
    r#"Foo(3, 5)", "Bar { x: "hello" }"#
);



struct Foo(u32, &'static str);

const_panic::impl_panicfmt!{
    struct Foo(u32, &'static str);
}

struct Bar {
    x: &'static str,
}

const_panic::impl_panicfmt!{
    struct Bar {
        x: &'static str,
    }
}

```

### Struct formatting

Implementing panic formatting for braced and tuple structs.

```rust
use const_panic::{
    fmt::{self, FmtArg, PanicFmt, ComputePvCount},
    ArrayString, PanicVal,
    flatten_panicvals,
};

fn main(){
    let foo = Foo {
        x: &[3, 5, 8, 13],
        y: 21,
        z: Bar(false, true),
    };
     
    assert_eq!(
        ArrayString::<100>::from_panicvals(&foo.to_panicvals(FmtArg::DEBUG)).unwrap(),
        "Foo { x: [3, 5, 8, 13], y: 21, z: Bar(false, true) }",
    );
    assert_eq!(
        ArrayString::<200>::from_panicvals(&foo.to_panicvals(FmtArg::ALT_DEBUG)).unwrap(),
        concat!(
            "Foo {\n",
            "    x: [\n",
            "        3,\n",
            "        5,\n",
            "        8,\n",
            "        13,\n",
            "    ],\n",
            "    y: 21,\n",
            "    z: Bar(\n",
            "        false,\n",
            "        true,\n",
            "    ),\n",
            "}",
        ),
    );
}



struct Foo<'a> {
    x: &'a [u8],
    y: u8,
    z: Bar,
}

struct Bar(bool, bool);


impl PanicFmt for Foo<'_> {
    type This = Self;
    type Kind = const_panic::IsCustomType;

    // `ComputePvCount` allows computing the length of the array of `PanicVal`s
    // returned by `Foo::to_panicvals` below.
    //
    // Note that ComputePvCount only calculates the correct number if you
    // follow the pattern in this example.
    const PV_COUNT: usize = ComputePvCount{
        field_amount: 3,
        summed_pv_count: <&[u8]>::PV_COUNT
            + <u8>::PV_COUNT
            + <Bar>::PV_COUNT,
        delimiter: fmt::TypeDelim::Braced,
    }.call();
}

impl<'a> Foo<'a> {
    const fn to_panicvals(&self, fmtarg: FmtArg) -> [PanicVal<'a>; Foo::PV_COUNT] {
        // These constants from `fmt` add newlines and padding
        // when the `fmtarg.is_alternate` flag is enabled,
        // to match the standard behavior for `Debug` formatting.
        flatten_panicvals! {fmtarg;
            "Foo",
            // the `open:` format override increments `fmtarg.indentation`
            // by `const_panic::fmt::INDENTATION_STEP` spaces.
            // The indentation field is used by these constants when the
            // `fmtarg.is_alternate` flag is enabled.
            open: fmt::OpenBrace,
                // fmt::COMMA_SEP must only be used between fields
                "x: ", &[u8] => self.x, fmt::COMMA_SEP,
                "y: ", u8 => self.y, fmt::COMMA_SEP,
                // fmt::COMMA_TERM must only be used after the last field
                "z: ", Bar => self.z, fmt::COMMA_TERM,
            // the `close:` format override decrements the indentation.
            close: fmt::CloseBrace,
        }
    }
}

impl PanicFmt for Bar {
    type This = Self;
    type Kind = const_panic::IsCustomType;

    const PV_COUNT: usize = ComputePvCount{
        field_amount: 2,
        summed_pv_count: <bool>::PV_COUNT * 2,
        delimiter: fmt::TypeDelim::Tupled,
    }.call();
}

impl Bar {
    const fn to_panicvals(&self, f: FmtArg) -> [PanicVal<'static>; Bar::PV_COUNT] {
        flatten_panicvals! {f;
            "Bar",
            open: fmt::OpenParen,
                // fmt::COMMA_SEP must only be used between fields
                self.0, fmt::COMMA_SEP,
                // fmt::COMMA_TERM must only be used after the last field
                self.1, fmt::COMMA_TERM,
            close: fmt::CloseParen,
        }
    }
}
```

### Enum Formatting

This example demonstrates formatting of generic enum types.

```rust
use const_panic::{
    fmt::{self, FmtArg, PanicFmt, ComputePvCount},
    ArrayString, PanicVal,
    flatten_panicvals,
};

fn main() {
    let up: Qux<u8> = Qux::Up;
    // Debug formatting the Up variant
    assert_eq!(
        ArrayString::<100>::from_panicvals(&up.to_panicvals(FmtArg::DEBUG)).unwrap(),
        "Up",
    );


    let down: Qux<u16> = Qux::Down { x: 21, y: 34, z: 55 };
    // Debug formatting the Down variant
    assert_eq!(
        ArrayString::<100>::from_panicvals(&down.to_panicvals(FmtArg::DEBUG)).unwrap(),
        "Down { x: 21, y: 34, z: 55 }",
    );
    // Alternate-Debug formatting the Down variant
    assert_eq!(
        ArrayString::<100>::from_panicvals(&down.to_panicvals(FmtArg::ALT_DEBUG)).unwrap(),
        concat!(
            "Down {\n",
            "    x: 21,\n",
            "    y: 34,\n",
            "    z: 55,\n",
            "}",
        )
    );


    let left: Qux<u32> = Qux::Left(89);
    // Debug formatting the Left variant
    assert_eq!(
        ArrayString::<100>::from_panicvals(&left.to_panicvals(FmtArg::DEBUG)).unwrap(),
        "Left(89)",
    );
    // Alternate-Debug formatting the Left variant
    assert_eq!(
        ArrayString::<100>::from_panicvals(&left.to_panicvals(FmtArg::ALT_DEBUG)).unwrap(),
        concat!(
            "Left(\n",
            "    89,\n",
            ")",
        )
    );
}

enum Qux<T> {
    Up,
    Down { x: T, y: T, z: T },
    Left(u64),
}


impl<T: PanicFmt> PanicFmt for Qux<T> {
    type This = Self;
    type Kind = const_panic::IsCustomType;

    const PV_COUNT: usize = {
        // `ComputePvCount` computes the length of the array of `PanicVal`s
        // produced by each variant.
        //
        // `slice_max_usize` returns the maximum usize in a slice.
        // In this case, to return the longest array produced by the variants.
        const_panic::utils::slice_max_usize(&[
            ComputePvCount{
                field_amount: 0,
                summed_pv_count: 0,
                delimiter: fmt::TypeDelim::Braced,
            }.call(),
            ComputePvCount{
                field_amount: 3,
                summed_pv_count: <T>::PV_COUNT * 3,
                delimiter: fmt::TypeDelim::Braced,
            }.call(),
            ComputePvCount{
                field_amount: 1,
                summed_pv_count: <u64>::PV_COUNT,
                delimiter: fmt::TypeDelim::Tupled,
            }.call(),
        ])
    };
}

// Because of limitations of stable const evaluation,
// you have to use macros to implement the `to_panicvals` method
// for more than one concrete type (ignoring lifetimes).
//
// This macro implements panic formatting for
// - `Qux<u8>`
// - `Qux<u16>`
// - `Qux<u32>`
const_panic::inline_macro! {
    (u8),
    (u16),
    (u32);

    ($T:ty) =>

    impl Qux<$T> {
        pub const fn to_panicvals(
            &self,
            fmtarg: FmtArg,
        ) -> [PanicVal<'static>; <Qux<$T>>::PV_COUNT] {
            match self {
                Self::Up =>
                    // The `<Qux<$T>>::PV_COUNT` argument tells `flatten_panicvals` to
                    // create an array of that length.
                    // Variants that would otherwise produce shorter arrays
                    // pad that array with trailing `PanicVal::EMPTY`.
                    flatten_panicvals! {fmtarg, <Qux<$T>>::PV_COUNT;
                        "Up"
                    },
                Self::Down{x, y, z} =>
                    // These constants from `fmt` add newlines and padding
                    // when the `fmtarg.is_alternate` flag is enabled,
                    // to match the standard behavior for `Debug` formatting.
                    flatten_panicvals! {fmtarg, <Qux<$T>>::PV_COUNT;
                        "Down",
                        // the `open:` format override increments `fmtarg.indentation`
                        // by `const_panic::fmt::INDENTATION_STEP` spaces.
                        // The indentation field is used by these constants when the
                        // `fmtarg.is_alternate` flag is enabled.
                        open: fmt::OpenBrace,
                            // fmt::COMMA_SEP must only be used between fields
                            "x: ", x, fmt::COMMA_SEP,
                            "y: ", y, fmt::COMMA_SEP,
                            // fmt::COMMA_TERM must only be used after the last field
                            "z: ", z, fmt::COMMA_TERM,
                        close: fmt::CloseBrace,
                    },
                Self::Left(x) => flatten_panicvals! {fmtarg, <Qux<$T>>::PV_COUNT;
                    "Left",
                    open: fmt::OpenParen,
                        x, fmt::COMMA_TERM,
                    close: fmt::CloseParen,
                },
            }
        }
    }
}
```


[`PanicVal`]: crate::PanicVal


```rust
macro_rules! flatten_panicvals {
    ($fmtargs:expr $(, $length:expr)?; $($args:tt)* ) => { ... };
}
```



## Module: fmt

Formatting-related items

Panic formatting for custom types can be done in these ways
(in increasing order of verbosity):
- Using the [`PanicFmt` derive] macro
  (requires the opt-in `"derive"` feature)
- Using the [`impl_panicfmt`] macro
  (requires the default-enabled `"non_basic"` feature)
- Using the [`flatten_panicvals`] macro
  (requires the default-enabled `"non_basic"` feature)
- Manually implementing the [`PanicFmt`] trait as described in its docs.

[`PanicFmt` derive]: derive@crate::PanicFmt
[`PanicFmt`]: trait@crate::fmt::PanicFmt
[`impl_panicfmt`]: crate::impl_panicfmt
[`flatten_panicvals`]: crate::flatten_panicvals



## const_panic::impl_panicfmt

*Declarative Macro*

Implements the [`PanicFmt`](crate::fmt::PanicFmt)
trait and the `to_panicvals` method it requires.

For a derive macro alternative, there's the [`PanicFmt`](derive@crate::PanicFmt) derive,
which requires the `"derive"` feature(disabled by default).

# Syntax

This macro roughly takes a type definition and a (conditionally required) list of impls,
[for an example demonstrating all the parts of the syntax look here](#all-the-syntax).

This macro has these optional attributes that go above the item definition
(and must go in this order):

- `#[pfmt(display_fmt = $display_fmt:expr)]`[**(example below)**](#display-example):
  Tells the macro to use the `$display_fmt` function to Display-format the type.


- `#[pfmt(panicvals_lower_bound = $panicvals_lower_bound:expr)]`:
  Tells the macro to use at least `$panicvals_lower_bound` [`PanicVal`]s for
  formatting the type, useful for Display formatting with the
  `#[pfmt(display_fmt = ...)]` attribute.


# Limitations

### Type parameters

Types with type parameters can't be generically formatted, which has two workarounds.

The first workaround is marking a type parameter as ignored with an `ignore` prefix,
if the type parameter(s) are only used in marker types (eg: `PhantomData`).
[example of this workaround](#phantom-type-parameter-example)

The second workaround is to implement panic formatting with concrete type arguments,
using trailing `(impl Foo<Bar>)`s.
[example of this workaround](#type-parameter-example)

This limitation is caused by:
- the lack of trait bound support in stable const fns.
- the need to [have a concrete type argument](#concrete-pv-count)

[example below](#type-parameter-example)

### Const parameters

Const parameters must not affect the value of the `PanicFmt::PV_COUNT`  of this type,
since the const parameter [must be replaceable with a concrete value](#concrete-pv-count).
<br>Note that arrays have a `PV_COUNT` of `1` for all lengths.

<a id = "concrete-pv-count"></a>
### Concrete `Self` type for `PanicFmt::PV_COUNT`

The `to_panicvals` method that this macro generates roughly returns a
```text
[PanicVal<'_>; <Self as PanicFmt>::PV_COUNT]
```

Because of limitations in stable const generics,
the generic arguments of `Self` in the above code must be replaced with concrete arguments,
requiring:
- Lifetime arguments to be replaced with `'_`
- Type arguments to be replaced with concrete types (usually `()`)
- Const arguments to be replaced with concrete values (usually the default value for the type)

# Examples

### Struct formatting

```rust
use const_panic::{ArrayString, FmtArg, impl_panicfmt};

fn main(){
    const FOO: Foo = Foo {
        x: &[3, 5, 8, 13],
        y: 21,
        z: Bar(false, true),
    };
     
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; FOO),
        "Foo { x: [3, 5, 8, 13], y: 21, z: Bar(false, true) }",
    );
    assert_eq!(
        const_panic::concat_!(FmtArg::ALT_DEBUG; FOO),
        concat!(
            "Foo {\n",
            "    x: [\n",
            "        3,\n",
            "        5,\n",
            "        8,\n",
            "        13,\n",
            "    ],\n",
            "    y: 21,\n",
            "    z: Bar(\n",
            "        false,\n",
            "        true,\n",
            "    ),\n",
            "}",
        ),
    );
}


struct Foo<'a> {
    x: &'a [u8],
    y: u8,
    z: Bar,
}

// Implementing `PanicFmt` and the `to_panicvals` method for `Foo<'a>`
impl_panicfmt!{
    struct Foo<'a> {
        x: &'a [u8],
        y: u8,
        z: Bar,
    }
}


struct Bar(bool, bool);

impl_panicfmt!{
    struct Bar(bool, bool);
}

```

### Enum Formatting

```rust
use const_panic::{ArrayString, FmtArg, impl_panicfmt};

fn main() {
    const UP: Qux<u8> = Qux::Up;
    // Debug formatting the Up variant
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; UP),
        "Up",
    );


    const DOWN: Qux<u16> = Qux::Down { x: 21, y: 34, z: 55 };
    // Debug formatting the Down variant
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; DOWN),
        "Down { x: 21, y: 34, z: 55 }",
    );
    // Alternate-Debug formatting the Down variant
    assert_eq!(
        const_panic::concat_!(FmtArg::ALT_DEBUG; DOWN),
        concat!(
            "Down {\n",
            "    x: 21,\n",
            "    y: 34,\n",
            "    z: 55,\n",
            "}",
        )
    );


    const LEFT: Qux<u32> = Qux::Left(89);
    // Debug formatting the Left variant
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; LEFT),
        "Left(89)",
    );
    // Alternate-Debug formatting the Left variant
    assert_eq!(
        const_panic::concat_!(FmtArg::ALT_DEBUG; LEFT),
        concat!(
            "Left(\n",
            "    89,\n",
            ")",
        )
    );
}

enum Qux<T> {
    Up,
    Down { x: T, y: T, z: T },
    Left(u64),
}


// Because of limitations of stable const evaluation,
// `Qux` can't generically implement panic formatting,
// so this macro invocation implements panic formatting for these specifically:
// - `Qux<u8>`
// - `Qux<u16>`
// - `Qux<u32>`
impl_panicfmt!{
    enum Qux<T> {
        Up,
        Down { x: T, y: T, z: T },
        Left(u64),
    }

    (impl Qux<u8>)
    (impl Qux<u16>)
    (impl Qux<u32>)
}
```

<a id = "type-parameter-example"></a>
### Type parameters

This example demonstrates support for types with type parameters.

```rust
use const_panic::{ArrayString, FmtArg, impl_panicfmt};

use std::marker::PhantomData;

{
    const WITH_INT: Foo<&str, u8> = Foo {
        value: 100u8,
        _marker: PhantomData,
    };
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; WITH_INT),
        "Foo { value: 100, _marker: PhantomData }",
    );
}
{
    const WITH_STR: Foo<bool, &str> = Foo {
        value: "hello",
        _marker: PhantomData,
    };
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; WITH_STR),
        r#"Foo { value: "hello", _marker: PhantomData }"#,
    );
}

#[derive(Debug)]
pub struct Foo<A, B> {
    value: B,
    _marker: PhantomData<A>,
}

impl_panicfmt!{
    // `ignore` here tells the macro that this type parameter is not formatted.
    struct Foo<ignore A, B> {
        value: B,
        _marker: PhantomData<A>,
    }
     
    // Because type parameters can't be generically formatted,
    // you need to list impls with concrete `B` type arguments.
    //
    // the generic parameters to the impl block go inside `[]`
    (impl[A] Foo<A, u8>)
    // the bounds in where clauses also go inside `[]`
    (impl[A] Foo<A, &str> where[A: 'static])
}



```


<a id = "phantom-type-parameter-example"></a>
### Phantom Type parameters

This example demonstrates how type parameters can be ignored.

```rust
use const_panic::{ArrayString, FmtArg, impl_panicfmt};

use std::marker::PhantomData;

{
    const WITH_INT: Foo<u8, bool, 100> = Foo{
        value: 5,
        _marker: PhantomData,
    };
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; WITH_INT),
        "Foo { value: 5, _marker: PhantomData }",
    );
}
{
    const WITH_STR: Foo<str, char, 200> = Foo {
        value: 8,
        _marker: PhantomData,
    };
    assert_eq!(
        const_panic::concat_!(FmtArg::DEBUG; WITH_STR),
        r#"Foo { value: 8, _marker: PhantomData }"#,
    );
}

#[derive(Debug)]
pub struct Foo<A: ?Sized, B, const X: u32> {
    value: u32,
    _marker: PhantomData<(PhantomData<A>, B)>,
}

impl_panicfmt!{
    // `ignore` here tells the macro that this type parameter is not formatted.
    //
    // `ignore(u8)` tells the macro to use `u8` as the `B` type parameter for
    // `<Foo<....> as PanicFmt>::PV_COUNT` in the generated `to_panicvals` method.
    struct Foo<ignore A, ignore(u8) B, const X: u32>
    // bounds must be written in the where clause, like this:
    where[ A: ?Sized ]
    {
        value: u32,
        _marker: PhantomData<(PhantomData<A>, B)>,
    }
}
```

<a id = "display-example"></a>
### Display formatting

```rust
use const_panic::{impl_panicfmt, FmtArg, PanicFmt, PanicVal};

assert_eq!(const_panic::concat_!(debug: Foo([3, 5, 8])), "Foo([3, 5, 8])");
assert_eq!(const_panic::concat_!(display: Foo([3, 5, 8])), "3 5 8");

struct Foo([u8; 3]);

impl_panicfmt! {
    // these (optional) attributes are the only supported struct-level attributes and
    // can only go in this order
    #[pfmt(display_fmt = Self::display_fmt)]
    // need this attribute to output more PanicVals in Display formatting than
    // in Debug formatting.
    #[pfmt(panicvals_lower_bound = 10)]
    struct Foo([u8; 3]);
}

impl Foo {
    const fn display_fmt(&self, fmtarg: FmtArg) -> [PanicVal<'_>; Foo::PV_COUNT] {
        let [a, b, c] = self.0;

        const_panic::flatten_panicvals!{fmtarg, Foo::PV_COUNT;
            a, " ", b, " ", c
        }
    }
}

```

<a id = "all-the-syntax"></a>
### All the syntax

```rust
# use const_panic::{impl_panicfmt, PanicFmt, PanicVal};
# use const_panic::fmt::FmtArg;
#
# use std::marker::PhantomData;
#
# #[derive(Debug)]
# pub struct Foo<'a, 'b, C, D, E, const X: u32>
# where
#    C: ?Sized,
#    D: ?Sized,
#    E: ?Sized,
# {
#     _lifetimes: PhantomData<(&'a (), &'b ())>,
#     _marker: PhantomData<(PhantomData<C>, PhantomData<D>, PhantomData<E>)>,
# }
impl_panicfmt!{
    // these are the only supported struct-level attributes and can only go in this order
    #[pfmt(display_fmt = Self::display_fmt)]
    #[pfmt(panicvals_lower_bound = 100)]
    struct Foo<
        'a,
        'b,
        // For type parameters that aren't formatted.
        // Removes the `PanicFmt` bound on this type parameter
        // and uses `()` as the type argument for this to get
        // `<Foo<....> as PanicFmt>::PV_COUNT` in the generated `to_panicvals` methods.
        ignore C,
        // same as `C`, using `u8` instead of `()`
        ignore(u8) D,
        // un-`ignore`d type parameters must be replaced with concrete types in the impls below
        E,
        const X: u32,
    >
    // bounds must be written in the where clause, like this:
    where[ C: ?Sized, D: ?Sized, E: ?Sized ]
    {
        _lifetimes: PhantomData<(&'a (), &'b ())>,
        _marker: PhantomData<(PhantomData<C>, PhantomData<D>, PhantomData<E>)>,
    }

    // The impls for this type, this is required for types with un-`ignore`d type parameters.
    // Otherwise, a generic impl is automatically generated.
    (
        impl['a, 'b, D, E: ?Sized, const X: u32] Foo<'a, 'b, D, E, u32, X>
        where[D: ?Sized]
    )
    (
        impl['a, 'b, D, E: ?Sized, const X: u32] Foo<'a, 'b, D, E, &str, X>
        where[D: ?Sized]
    )
}

impl<'a, 'b, C, D, E, const X: u32> Foo<'a, 'b, C, D, E, X>
where
    C: ?Sized,
    D: ?Sized,
    E: ?Sized,
{
    const fn display_fmt(
        &self,
        fmt: FmtArg,
    ) -> [PanicVal<'_>; <Foo<'_, '_, (), u8, u32, 0>>::PV_COUNT] {
        const_panic::flatten_panicvals!{fmt, <Foo<'_, '_, (), u8, u32, 0>>::PV_COUNT;
            "Foo: ", X
        }
    }
}

```

[`PanicVal`]: crate::PanicVal

```rust
macro_rules! impl_panicfmt {
    (
        $(# $attrs:tt)*
        $kind:ident $typename:ident < $($rem:tt)*
    ) => { ... };
    (
        $(# $attrs:tt)*
        $kind:ident $typename:ident $($rem:tt)*
    ) => { ... };
}
```



## const_panic::inline_macro

*Declarative Macro*

Helper macro for defining and using a `macro_rules!` macro inline.

The reason this was defined is to work around a limitation in stable const-eval,
where you can't call methods on generic types.

# Example

Implementing panic formatting for a generic struct with [`flatten_panicvals`].

```rust
use const_panic::{
    fmt::{self, ComputePvCount, FmtArg},
    ArrayString, PanicFmt, PanicVal, flatten_panicvals, inline_macro,
};

// Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::DEBUG; Foo(10, 20)),
    "Foo(10, 20)"
);

// Alternate-Debug formatting
assert_eq!(
    const_panic::concat_!(FmtArg::ALT_DEBUG; Foo(false, true)),
    concat!(
        "Foo(\n",
        "    false,\n",
        "    true,\n",
        ")",
    ),
);

// Display formatting
assert_eq!(
    const_panic::concat_!(FmtArg::DISPLAY; Foo("hmm", "what?")),
    "Foo(hmm, what?)"
);




struct Foo<T>(T, T);

impl<T> PanicFmt for Foo<T>
where
    T: PanicFmt,
{
    type This = Self;
    type Kind = const_panic::IsCustomType;

    const PV_COUNT: usize = ComputePvCount{
        field_amount: 2,
        summed_pv_count: T::PV_COUNT * 2,
        delimiter: fmt::TypeDelim::Tupled,
    }.call();
}

// Because of limitations of stable const evaluation,
// this macro only implements panic formatting for
// - `Foo<bool>`
// - `Foo<u8>`
// - `Foo<&str>`
inline_macro!{
    (bool), (u8), (&str);
    ($T:ty)=>
    impl Foo<$T> {
        const fn to_panicvals(&self, fmtarg: FmtArg) -> [PanicVal<'_>; Foo::<$T>::PV_COUNT] {
            flatten_panicvals! {fmtarg;
                "Foo",
                open: fmt::OpenParen,
                    $T => self.0, fmt::COMMA_SEP,
                    $T => self.1, fmt::COMMA_TERM,
                close: fmt::CloseParen,
            }
        }
    }
}

```

```rust
macro_rules! inline_macro {
    (
        $(($($args:tt)*)),* $(,)?;
        ($($params:tt)*)
        =>
        $($code:tt)*
    ) => { ... };
}
```



## const_panic::unwrap_err

*Declarative Macro*

Gets the value in the `Err` variant.

# Panics

This panics if `$res` is an `Ok`, including the debug-formatted value in the panic message.

# Example

```rust
use const_panic::unwrap_err;

type Res = Result<u32, &'static str>;

const ERR: &str = unwrap_err!(Res::Err("this is an error"));

assert_eq!(ERR, "this is an error");

```

### Error

This is what the compile-time error looks like when attempting to unwrap an `Ok`:

```text
error[E0080]: evaluation of constant value failed
 --> src/macros/unwrapping.rs:174:19
  |
8 | const ERR: &str = unwrap_err!(Res::Ok(1234));
  |                   ^^^^^^^^^^^^^^^^^^^^^^^^^^ the evaluated program panicked at '
invoked `unwrap_err` macro with an `Ok` value: 1234', src/macros/unwrapping.rs:8:19
  |
```

```rust
macro_rules! unwrap_err {
    ($res:expr) => { ... };
}
```



## const_panic::unwrap_ok

*Declarative Macro*

Gets the value in the `Ok` variant.

# Panics

This panics if `$res` is an `Err`, including the debug-formatted error in the panic message.

# Example

The struct formatting below requires the `"non_basic"` feature (enabled by default)

```rust
use const_panic::unwrap_ok;

const SUM: u64 = unwrap_ok!(add_up_evens(&[2, 4, 8, 16]));

assert_eq!(SUM, 30);

const fn add_up_evens(slice: &[u8]) -> Result<u64, OddError> {
    let mut sum = 0u64;
    let mut i = 0;

    while i < slice.len() {
        let x = slice[i];

        if x % 2 == 1 {
            return Err(OddError{at: i, number: x});
        }

        sum += x as u64;
        i += 1;
    }
     
    Ok(sum)
}


struct OddError {
    at: usize,
    number: u8,
}

// You can also use `#[derive(PanicFmt))]` with the "derive" feature
const_panic::impl_panicfmt!{
    struct OddError {
        at: usize,
        number: u8,
    }
}

```

### Error

This is what the compile-time error looks like when attempting to unwrap an `Err`:

```text
error[E0080]: evaluation of constant value failed
 --> src/macros/unwrapping.rs:51:18
  |
6 | const SUM: u64 = unwrap_ok!(add_up_evens(&[3, 5, 8, 13]));
  |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the evaluated program panicked at '
invoked `unwrap_ok` macro with an `Err` value: OddError { at: 0, number: 3 }', src/macros/unwrapping.rs:6:18
  |
```

```rust
macro_rules! unwrap_ok {
    ($res:expr) => { ... };
}
```



## const_panic::unwrap_some

*Declarative Macro*

Gets the value in the `Some` variant.

# Panics

Panics if `$opt` is a None.

# Example

```rust
use const_panic::unwrap_some;

const SUM: u8 = unwrap_some!(add_up(&[3, 5, 8, 13]));

assert_eq!(SUM, 29);


const fn add_up(mut slice: &[u8]) -> Option<u8> {
    let mut sum = 0u8;
     
    while let [x, ref rem @ ..] = *slice {
        match sum.checked_add(x) {
            Some(x) => sum = x,
            None => return None,
        }
        slice = rem;
    }
     
    Some(sum)
}

```


### Error

This is what the compile-time error looks like when attempting to unwrap a `None`:

```text
error[E0080]: evaluation of constant value failed
 --> src/macros/unwrapping.rs:10:17
  |
6 | const SUM: u8 = unwrap_some!(add_up(&[3, 5, 8, 13, 250]));
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the evaluated program panicked at '
invoked `unwrap_some` macro with a `None` value', src/macros/unwrapping.rs:6:17
  |
  = note: this error originates in the macro `unwrap_some` (in Nightly builds, run with -Z macro-backtrace for more info)

```


```rust
macro_rules! unwrap_some {
    ($opt:expr) => { ... };
}
```



## Module: utils

Utility functions



