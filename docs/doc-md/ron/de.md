**ron > de**

# Module: de

## Contents

**Structs**

- [`Deserializer`](#deserializer) - The RON deserializer.

**Functions**

- [`from_bytes`](#from_bytes) - A convenience function for building a deserializer
- [`from_reader`](#from_reader) - A convenience function for building a deserializer
- [`from_str`](#from_str) - A convenience function for building a deserializer
- [`from_value`](#from_value) - A convenience function for deserializing a value of type `T`

---

## ron::de::Deserializer

*Struct*

The RON deserializer.

If you just want to simply deserialize a value,
you can use the [`from_str`] convenience function.

**Generic Parameters:**
- 'de

**Methods:**

- `fn from_str(input: &'de str) -> SpannedResult<Self>`
- `fn from_bytes(input: &'de [u8]) -> SpannedResult<Self>`
- `fn from_str_with_options(input: &'de str, options: &Options) -> SpannedResult<Self>`
- `fn from_bytes_with_options(input: &'de [u8], options: &Options) -> SpannedResult<Self>`
- `fn remainder(self: &Self) -> &'de str`
- `fn span_error(self: &Self, code: Error) -> SpannedError`
- `fn extensions(self: &Self) -> Extensions`
- `fn end(self: & mut Self) -> Result<()>` - Check if the remaining bytes are whitespace only,



## ron::de::from_bytes

*Function*

A convenience function for building a deserializer
and deserializing a value of type `T` from bytes.

```rust
fn from_bytes<'a, T>(s: &'a [u8]) -> crate::SpannedResult<T>
```



## ron::de::from_reader

*Function*

A convenience function for building a deserializer
and deserializing a value of type `T` from a reader.

```rust
fn from_reader<R, T>(rdr: R) -> crate::SpannedResult<T>
```



## ron::de::from_str

*Function*

A convenience function for building a deserializer
and deserializing a value of type `T` from a string.

```rust
fn from_str<'a, T>(s: &'a str) -> crate::SpannedResult<T>
```



## ron::de::from_value

*Function*

A convenience function for deserializing a value of type `T`
from a [`Value`](crate::Value).

Unlike the other convenience functions this returns a plain [`Error`]
rather than a [`SpannedError`], since an in-memory [`Value`](crate::Value)
has no source text to point a span into.

```rust
fn from_value<T>(value: crate::Value) -> crate::Result<T>
```



