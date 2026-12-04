**writeable > try_writeable**

# Module: try_writeable

## Contents

**Structs**

- [`TryWriteableInfallibleAsWriteable`](#trywriteableinfallibleaswriteable) - A wrapper around [`TryWriteable`] that implements [`Writeable`]
- [`WriteableAsTryWriteableInfallible`](#writeableastrywriteableinfallible) - A wrapper around [`Writeable`] that implements [`TryWriteable`]

**Traits**

- [`TryWriteable`](#trywriteable) - A writeable object that can fail while writing.

---

## writeable::try_writeable::TryWriteable

*Trait*

A writeable object that can fail while writing.

The default [`Writeable`] trait returns a [`fmt::Error`], which originates from the sink.
In contrast, this trait allows the _writeable itself_ to trigger an error as well.

Implementations are expected to always make a _best attempt_ at writing to the sink
and should write replacement values in the error state. Therefore, the returned `Result`
can be safely ignored to emulate a "lossy" mode.

Any error substrings should be annotated with [`Part::ERROR`].

# Implementer Notes

This trait requires that implementers make a _best attempt_ at writing to the sink,
_even in the error state_, such as with a placeholder or fallback string.

In [`TryWriteable::try_write_to_parts()`], error substrings should be annotated with
[`Part::ERROR`]. Because of this, writing to parts is not default-implemented like
it is on [`Writeable`].

The trait is implemented on [`Result<T, E>`] where `T` and `E` both implement [`Writeable`];
In the `Ok` case, `T` is written, and in the `Err` case, `E` is written as a fallback value.
This impl, which writes [`Part::ERROR`], can be used as a basis for more advanced impls.

# Examples

Implementing on a custom type:

```
use core::fmt;
use writeable::LengthHint;
use writeable::PartsWrite;
use writeable::TryWriteable;

#[derive(Debug, PartialEq, Eq)]
enum HelloWorldWriteableError {
    MissingName,
}

#[derive(Debug, PartialEq, Eq)]
struct HelloWorldWriteable {
    pub name: Option<&'static str>,
}

impl TryWriteable for HelloWorldWriteable {
    type Error = HelloWorldWriteableError;

    fn try_write_to_parts<S: PartsWrite + ?Sized>(
        &self,
        sink: &mut S,
    ) -> Result<Result<(), Self::Error>, fmt::Error> {
        sink.write_str("Hello, ")?;
        // Use `impl TryWriteable for Result` to generate the error part:
        let err = self.name.ok_or("nobody").try_write_to_parts(sink)?.err();
        sink.write_char('!')?;
        // Return a doubly-wrapped Result.
        // The outer Result is for fmt::Error, handled by the `?`s above.
        // The inner Result is for our own Self::Error.
        if err.is_none() {
            Ok(Ok(()))
        } else {
            Ok(Err(HelloWorldWriteableError::MissingName))
        }
    }

    fn writeable_length_hint(&self) -> LengthHint {
        self.name.ok_or("nobody").writeable_length_hint() + 8
    }
}

// Success case:
writeable::assert_try_writeable_eq!(
    HelloWorldWriteable {
        name: Some("Alice")
    },
    "Hello, Alice!"
);

// Failure case, including the ERROR part:
writeable::assert_try_writeable_parts_eq!(
    HelloWorldWriteable { name: None },
    "Hello, nobody!",
    Err(HelloWorldWriteableError::MissingName),
    [(7, 13, writeable::Part::ERROR)]
);
```

**Methods:**

- `Error`: The error type
- `try_write_to`: Writes the content of this writeable to a sink.
- `try_write_to_parts`: Writes the content of this writeable to a sink with parts (annotations).
- `writeable_length_hint`: Returns a hint for the number of UTF-8 bytes that will be written to the sink.
- `try_writeable_borrow`: Returns a `&str` that matches the output of `try_write_to`, if possible.
- `try_write_to_string`: Writes the content of this writeable to a string.



## writeable::try_writeable::TryWriteableInfallibleAsWriteable

*Struct*

A wrapper around [`TryWriteable`] that implements [`Writeable`]
if [`TryWriteable::Error`] is [`Infallible`].

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> LengthHint`
  - `fn writeable_borrow(self: &Self) -> Option<&str>`
  - `fn write_to_string(self: &Self) -> Cow<str>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## writeable::try_writeable::WriteableAsTryWriteableInfallible

*Struct*

A wrapper around [`Writeable`] that implements [`TryWriteable`]
with [`TryWriteable::Error`] set to [`Infallible`].

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TryWriteable**
  - `fn try_write_to<W>(self: &Self, sink: & mut W) -> Result<Result<(), Infallible>, fmt::Error>`
  - `fn try_write_to_parts<S>(self: &Self, sink: & mut S) -> Result<Result<(), Infallible>, fmt::Error>`
  - `fn writeable_length_hint(self: &Self) -> LengthHint`
  - `fn try_writeable_borrow(self: &Self) -> Option<Result<&str, (<Self as >::Error, &str)>>`
  - `fn try_write_to_string(self: &Self) -> Result<Cow<str>, (Infallible, Cow<str>)>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



