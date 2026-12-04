**writeable**

# Module: writeable

## Contents

**Modules**

- [`adapters`](#adapters) - Helper types for trait impls.

**Macros**

- [`assert_try_writeable_eq`](#assert_try_writeable_eq) - Testing macros for types implementing [`TryWriteable`].
- [`assert_try_writeable_parts_eq`](#assert_try_writeable_parts_eq) - See [`assert_try_writeable_eq`].
- [`assert_writeable_eq`](#assert_writeable_eq) - Testing macros for types implementing [`Writeable`].
- [`assert_writeable_parts_eq`](#assert_writeable_parts_eq) - See [`assert_writeable_eq`].
- [`impl_display_with_writeable`](#impl_display_with_writeable) - Implements [`Display`](core::fmt::Display) for types that implement [`Writeable`].
- [`impl_try_writeable_delegate`](#impl_try_writeable_delegate) - Macro to implement [`TryWriteable`] by delegating to another `TryWriteable`.
- [`impl_writeable_delegate`](#impl_writeable_delegate) - Macro to implement [`Writeable`] by delegating to another `Writeable`.

**Structs**

- [`LengthHint`](#lengthhint) - A hint to help consumers of `Writeable` pre-allocate bytes before they call
- [`Part`](#part) - [`Part`]s are used as annotations for formatted strings.

**Traits**

- [`PartsWrite`](#partswrite) - A sink that supports annotating parts of the string with [`Part`]s.
- [`Writeable`](#writeable) - `Writeable` is an alternative to `std::fmt::Display` with the addition of a length function.

---

## writeable::LengthHint

*Struct*

A hint to help consumers of `Writeable` pre-allocate bytes before they call
[`write_to`](Writeable::write_to).

This behaves like `Iterator::size_hint`: it is a tuple where the first element is the
lower bound, and the second element is the upper bound. If the upper bound is `None`
either there is no known upper bound, or the upper bound is larger than `usize`.

`LengthHint` implements std`::ops::{Add, Mul}` and similar traits for easy composition.
During computation, the lower bound will saturate at `usize::MAX`, while the upper
bound will become `None` if `usize::MAX` is exceeded.

**Tuple Struct**: `(usize, Option<usize>)`

**Methods:**

- `fn undefined() -> Self` - Unknown
- `fn exact(n: usize) -> Self` - `write_to` will use exactly n bytes.
- `fn at_least(n: usize) -> Self` - `write_to` will use at least n bytes.
- `fn at_most(n: usize) -> Self` - `write_to` will use at most n bytes.
- `fn between(n: usize, m: usize) -> Self` - `write_to` will use between `n` and `m` bytes.
- `fn capacity(self: &Self) -> usize` - Returns a recommendation for the number of bytes to pre-allocate.
- `fn is_zero(self: &Self) -> bool` - Returns whether the `LengthHint` indicates that the string is exactly 0 bytes long.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **Add**
  - `fn add(self: Self, other: LengthHint) -> Self`
- **BitOr**
  - `fn bitor(self: Self, other: LengthHint) -> Self` - Returns a new hint that is correct wherever `self` is correct, and wherever
- **MulAssign**
  - `fn mul_assign(self: & mut Self, other: usize)`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: usize)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Add**
  - `fn add(self: Self, other: usize) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sum**
  - `fn sum<I>(iter: I) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, other: Self)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)`
- **Mul**
  - `fn mul(self: Self, other: usize) -> Self`



## writeable::Part

*Struct*

[`Part`]s are used as annotations for formatted strings.

For example, a string like `Alice, Bob` could assign a `NAME` part to the
substrings `Alice` and `Bob`, and a `PUNCTUATION` part to `, `. This allows
for example to apply styling only to names.

`Part` contains two fields, whose usage is left up to the producer of the [`Writeable`].
Conventionally, the `category` field will identify the formatting logic that produces
the string/parts, whereas the `value` field will have semantic meaning. `NAME` and
`PUNCTUATION` could thus be defined as
```
# use writeable::Part;
const NAME: Part = Part {
    category: "userlist",
    value: "name",
};
const PUNCTUATION: Part = Part {
    category: "userlist",
    value: "punctuation",
};
```

That said, consumers should not usually have to inspect `Part` internals. Instead,
formatters should expose the `Part`s they produces as constants.

**Fields:**
- `category: &'static str`
- `value: &'static str`

**Methods:**


**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## writeable::PartsWrite

*Trait*

A sink that supports annotating parts of the string with [`Part`]s.

**Methods:**

- `SubPartsWrite`: The recursive sink
- `with_part`: Annotates all strings written by the closure with the given [`Part`].



## writeable::Writeable

*Trait*

`Writeable` is an alternative to `std::fmt::Display` with the addition of a length function.

**Methods:**

- `write_to`: Writes a string to the given sink. Errors from the sink are bubbled up.
- `write_to_parts`: Write bytes and `Part` annotations to the given sink. Errors from the
- `writeable_length_hint`: Returns a hint for the number of UTF-8 bytes that will be written to the sink.
- `writeable_borrow`: Returns a `&str` that matches the output of `write_to`, if possible.
- `write_to_string`: Creates a new string with the data from this `Writeable`.



## Module: adapters

Helper types for trait impls.



## writeable::assert_try_writeable_eq

*Declarative Macro*

Testing macros for types implementing [`TryWriteable`].

Arguments, in order:

1. The [`TryWriteable`] under test
2. The expected string value
3. The expected result value, or `Ok(())` if omitted
3. [`*_parts_eq`] only: a list of parts (`[(start, end, Part)]`)

Any remaining arguments get passed to `format!`

The macros tests the following:

- Equality of string content
- Equality of parts ([`*_parts_eq`] only)
- Validity of size hint

For a usage example, see [`TryWriteable`].

[`*_parts_eq`]: assert_try_writeable_parts_eq

```rust
macro_rules! assert_try_writeable_eq {
    ($actual_writeable:expr, $expected_str:expr $(,)?) => { ... };
    ($actual_writeable:expr, $expected_str:expr, $expected_result:expr $(,)?) => { ... };
    ($actual_writeable:expr, $expected_str:expr, $expected_result:expr, $($arg:tt)+) => { ... };
    (@internal, $actual_writeable:expr, $expected_str:expr, $expected_result:expr, $($arg:tt)+) => { ... };
}
```



## writeable::assert_try_writeable_parts_eq

*Declarative Macro*

See [`assert_try_writeable_eq`].

```rust
macro_rules! assert_try_writeable_parts_eq {
    ($actual_writeable:expr, $expected_str:expr, $expected_parts:expr $(,)?) => { ... };
    ($actual_writeable:expr, $expected_str:expr, $expected_result:expr, $expected_parts:expr $(,)?) => { ... };
    ($actual_writeable:expr, $expected_str:expr, $expected_result:expr, $expected_parts:expr, $($arg:tt)+) => { ... };
}
```



## writeable::assert_writeable_eq

*Declarative Macro*

Testing macros for types implementing [`Writeable`].

Arguments, in order:

1. The [`Writeable`] under test
2. The expected string value
3. [`*_parts_eq`] only: a list of parts (`[(start, end, Part)]`)

Any remaining arguments get passed to `format!`

The macros tests the following:

- Equality of string content
- Equality of parts ([`*_parts_eq`] only)
- Validity of size hint

# Examples

```
# use writeable::Writeable;
# use writeable::LengthHint;
# use writeable::Part;
# use writeable::assert_writeable_eq;
# use writeable::assert_writeable_parts_eq;
# use std::fmt::{self, Write};

const WORD: Part = Part {
    category: "foo",
    value: "word",
};

struct Demo;
impl Writeable for Demo {
    fn write_to_parts<S: writeable::PartsWrite + ?Sized>(
        &self,
        sink: &mut S,
    ) -> fmt::Result {
        sink.with_part(WORD, |w| w.write_str("foo"))
    }
    fn writeable_length_hint(&self) -> LengthHint {
        LengthHint::exact(3)
    }
}

writeable::impl_display_with_writeable!(Demo);

assert_writeable_eq!(&Demo, "foo");
assert_writeable_eq!(&Demo, "foo", "Message: {}", "Hello World");

assert_writeable_parts_eq!(&Demo, "foo", [(0, 3, WORD)]);
assert_writeable_parts_eq!(
    &Demo,
    "foo",
    [(0, 3, WORD)],
    "Message: {}",
    "Hello World"
);
```

[`*_parts_eq`]: assert_writeable_parts_eq

```rust
macro_rules! assert_writeable_eq {
    ($actual_writeable:expr, $expected_str:expr $(,)?) => { ... };
    ($actual_writeable:expr, $expected_str:expr, $($arg:tt)+) => { ... };
    (@internal, $actual_writeable:expr, $expected_str:expr, $($arg:tt)+) => { ... };
}
```



## writeable::assert_writeable_parts_eq

*Declarative Macro*

See [`assert_writeable_eq`].

```rust
macro_rules! assert_writeable_parts_eq {
    ($actual_writeable:expr, $expected_str:expr, $expected_parts:expr $(,)?) => { ... };
    ($actual_writeable:expr, $expected_str:expr, $expected_parts:expr, $($arg:tt)+) => { ... };
}
```



## writeable::impl_display_with_writeable

*Declarative Macro*

Implements [`Display`](core::fmt::Display) for types that implement [`Writeable`].

It's recommended to do this for every [`Writeable`] type, as it will add
support for `core::fmt` features like [`fmt!`](std::fmt),
[`print!`](std::print), [`write!`](std::write), etc.

This macro also adds a concrete `to_string` function. This function will shadow the
standard library `ToString`, using the more efficient writeable-based code path.
To add only `Display`, use the `@display` macro variant.

If your type has generics, list them in a `where` clause in the macro invocation.

# Examples

```
use writeable::Writeable;
use std::fmt;

struct Message<T>(T);

impl<T> Writeable for Message<T> where T: Writeable {
    fn write_to<W: fmt::Write + ?Sized>(&self, sink: &mut W) -> fmt::Result {
        sink.write_str("Message: ")?;
        self.0.write_to(sink)
    }
    // ...
}

writeable::impl_display_with_writeable!(Message<T>, where T: Writeable);

writeable::assert_writeable_eq!(Message("hello"), "Message: hello");
```

```rust
macro_rules! impl_display_with_writeable {
    (@display, $type:ty $(, where $($generics:tt)*)?) => { ... };
    ($type:ty $(, #[$alloc_feature:meta])? $(, where $($generics:tt)*)?) => { ... };
}
```



## writeable::impl_try_writeable_delegate

*Declarative Macro*

Macro to implement [`TryWriteable`] by delegating to another `TryWriteable`.

Useful for wrapper types.

# Examples

```
struct MyStruct(Result<String, String>);
writeable::impl_try_writeable_delegate!(
    MyStruct,
    |&self| &self.0,
    Error = String
);

writeable::assert_try_writeable_eq!(
    MyStruct(Ok("hello".to_string())),
    "hello"
);
```

With an error mapping fn:

```
struct MyStruct(Result<String, String>);
#[derive(Debug, PartialEq)]
struct MyError;
writeable::impl_try_writeable_delegate!(
    MyStruct,
    |&self| &self.0,
    Error = MyError,
    |_error| MyError
);

writeable::assert_try_writeable_eq!(
    MyStruct(Ok("hello".to_string())),
    "hello"
);
writeable::assert_try_writeable_eq!(
    MyStruct(Err("hello".to_string())),
    "hello",
    Err(MyError)
);
```

With a cfg on fn `write_to_string`:

```
struct MyStruct(Result<String, String>);
writeable::impl_try_writeable_delegate!(MyStruct, |&self| &self.0, Error = String, #[cfg(feature = "alloc")] fn try_write_to_string);

writeable::assert_try_writeable_eq!(
    MyStruct(Ok("hello".to_string())),
    "hello"
);
```

With generics:

```
use writeable::Writeable;

struct MyStruct<T>(Result<T, T>);
writeable::impl_try_writeable_delegate!(MyStruct<T>, |&self| &self.0, Error = T, where T: Writeable + Clone);

writeable::assert_try_writeable_eq!(
    MyStruct(Ok("hello".to_string())),
    "hello"
);
```

Implement both `Writeable` and `TryWriteable`:

```
use writeable::adapters::LossyWrap;

// The LossyWrap needs to be a field of MyStruct since it can be borrowed from.
struct MyStruct(LossyWrap<Result<String, String>>);
writeable::impl_try_writeable_delegate!(MyStruct, |&self| &self.0.0, Error = String);
writeable::impl_writeable_delegate!(MyStruct, |&self| &self.0);
writeable::impl_display_with_writeable!(MyStruct);

writeable::assert_try_writeable_eq!(
    MyStruct(LossyWrap(Ok("hello".to_string()))),
    "hello"
);

writeable::assert_writeable_eq!(
    MyStruct(LossyWrap(Ok("hello".to_string()))),
    "hello"
);
```

```rust
macro_rules! impl_try_writeable_delegate {
    ($ty:ty, |&$self:ident| $delegate:expr, Error = $error:ty $(, |$error_arg:ident| $error_map:expr)? $(, #[$alloc_feature:meta] fn try_write_to_string)? $(, where $($generics:tt)*)?) => { ... };
}
```



## writeable::impl_writeable_delegate

*Declarative Macro*

Macro to implement [`Writeable`] by delegating to another `Writeable`.

Useful for wrapper types.

# Examples

```
struct MyStruct(String);
writeable::impl_writeable_delegate!(MyStruct, |&self| &self.0);
writeable::impl_display_with_writeable!(MyStruct);

writeable::assert_writeable_eq!(MyStruct("hello".to_string()), "hello");
```

With a cfg on fn `write_to_string`:

```
struct MyStruct(String);
writeable::impl_writeable_delegate!(MyStruct, |&self| &self.0, #[cfg(feature = "alloc")] fn write_to_string);
writeable::impl_display_with_writeable!(MyStruct, #[cfg(feature = "alloc")]);

writeable::assert_writeable_eq!(
    MyStruct("hello".to_string()),
    "hello"
);
```

With generics:

```
use writeable::Writeable;

struct MyStruct<T>(T);
writeable::impl_writeable_delegate!(MyStruct<T>, |&self| &self.0, where T: Writeable);
writeable::impl_display_with_writeable!(MyStruct<T>, where T: Writeable);

writeable::assert_writeable_eq!(
    MyStruct("hello"),
    "hello"
);
```

```rust
macro_rules! impl_writeable_delegate {
    ($ty:ty, |&$self:ident| $delegate:expr $(, #[$alloc_feature:meta] fn write_to_string)? $(, where $($generics:tt)*)?) => { ... };
}
```



