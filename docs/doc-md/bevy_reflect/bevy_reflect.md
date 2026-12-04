**bevy_reflect**

# Module: bevy_reflect

## Contents

**Modules**

- [`array`](#array) - Traits and types used to power [array-like] operations via reflection.
- [`attributes`](#attributes) - Types and functions for creating, manipulating and querying [`CustomAttributes`].
- [`convert`](#convert) - The [`ReflectConvert`] type, which allows types to register conversions to
- [`display`](#display) - Code for displaying reflected values in a consistent, human-readable format.
- [`enums`](#enums) - Traits and types used to power [enum-like] operations via reflection.
- [`list`](#list) - Traits and types used to power [list-like] operations via reflection.
- [`map`](#map) - Traits and types used to power [map-like] operations via reflection.
- [`prelude`](#prelude) - The reflect prelude.
- [`serde`](#serde) - Serde integration for reflected types.
- [`set`](#set) - A trait used to power [set-like] operations via reflection.
- [`std_traits`](#std_traits) - Module containing the [`ReflectDefault`] type.
- [`structs`](#structs) - Traits and types used to power [struct-like] operations via reflection.
- [`tuple`](#tuple) - Traits and types used to power [tuple-like] operations via reflection.
- [`tuple_struct`](#tuple_struct) - Traits and types used to power [tuple-struct-like] operations via reflection.
- [`ty`](#ty) - Provides access to [`Type`]: a [`TypePath`]-powered replacement for [`TypeId`].
- [`utility`](#utility) - Helpers for working with Bevy reflection.

**Macros**

- [`hash_error`](#hash_error) - Used to produce an error message when an attempt is made to hash

---

## Module: array

Traits and types used to power [array-like] operations via reflection.

[array-like]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-array-type



## Module: attributes

Types and functions for creating, manipulating and querying [`CustomAttributes`].



## Module: convert

The [`ReflectConvert`] type, which allows types to register conversions to
and from one another.



## Module: display

Code for displaying reflected values in a consistent, human-readable format.

Primarily useful for interactive workflows,
such as inspecting reflected values in a text-based format,
or logging them to the console.
Because the output is pure text, it is particularly useful for automated inspection,
println!-debugging, and as output for screen readers.

Be mindful: these [`Display`] implementations return the full type path for each contained type.
While useful for detailed inspection, it can be unhelpfully verbose, especially for nested values.
To recursively collapse all contained type paths to their "short names" (i.e. with no crate/module paths),
use [`disqualified::ShortName::from`] on the returned [`String`](alloc::string::String),
then use the [`Display`] implementation on [`ShortName`](disqualified::ShortName) for more concise output.

These implementations are stored in their own module rather than beside the types themselves
to help ensure consistency and reduce clutter.

Note that these implementations are for the trait objects (`dyn Struct`, etc.) rather than for every `T: Struct`.
This is deliberate: it reduces the compile time and binary costs
associated with generating this code for every type that implements `Reflect`.
To use them with a concrete type, cast your value to a trait object before formatting it:
e.g. `format!("{}", &my_value as &dyn Reflect)`.



## Module: enums

Traits and types used to power [enum-like] operations via reflection.

[enum-like]: https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html



## bevy_reflect::hash_error

*Declarative Macro*

Used to produce an error message when an attempt is made to hash
a [`PartialReflect`] value that does not support hashing.

```rust
macro_rules! hash_error {
    ( $key:expr ) => { ... };
}
```



## Module: list

Traits and types used to power [list-like] operations via reflection.

[list-like]: https://doc.rust-lang.org/book/ch08-01-vectors.html



## Module: map

Traits and types used to power [map-like] operations via reflection.

[map-like]: https://doc.rust-lang.org/book/ch08-03-hash-maps.html



## Module: prelude

The reflect prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: serde

Serde integration for reflected types.



## Module: set

A trait used to power [set-like] operations via reflection.

[set-like]: https://doc.rust-lang.org/stable/std/collections/struct.HashSet.html



## Module: std_traits

Module containing the [`ReflectDefault`] type.



## Module: structs

Traits and types used to power [struct-like] operations via reflection.

[struct-like]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html



## Module: tuple

Traits and types used to power [tuple-like] operations via reflection.

[tuple-like]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-tuple-type



## Module: tuple_struct

Traits and types used to power [tuple-struct-like] operations via reflection.

[tuple-struct-like]: https://doc.rust-lang.org/book/ch05-01-defining-structs.html#using-tuple-structs-without-named-fields-to-create-different-types



## Module: ty

Provides access to [`Type`]: a [`TypePath`]-powered replacement for [`TypeId`].



## Module: utility

Helpers for working with Bevy reflection.



