**icu_provider**

# Module: icu_provider

## Contents

**Modules**

- [`baked`](#baked) - This module contains scaffolding for baked providers, typically generated using
- [`buf`](#buf) - Traits for data providers that produce opaque buffers.
- [`constructors`](#constructors) - 📚 *This module documents ICU4X constructor signatures.*
- [`dynutil`](#dynutil) - Utilities for using trait objects with `DataPayload`.
- [`hello_world`](#hello_world) - Data provider returning multilingual "Hello World" strings for testing.
- [`marker`](#marker) - Additional [`DataMarker`](super::DataMarker) helpers.
- [`prelude`](#prelude) - Core selection of APIs and structures for the ICU4X data provider.
- [`ule`](#ule) - Traits that data provider implementations can use to optimize storage

**Macros**

- [`data_marker`](#data_marker) - Creates a data marker.
- [`data_struct`](#data_struct) - Implements required traits on data structs, such as [`MaybeEncodeAsVarULE`].

---

## Module: baked

This module contains scaffolding for baked providers, typically generated using
databake.

It can be glob-imported, and includes the [`icu_provider`](crate) prelude.

This needs the `"baked"` feature to be enabled.



## Module: buf

Traits for data providers that produce opaque buffers.



## Module: constructors

📚 *This module documents ICU4X constructor signatures.*

One of the key differences between ICU4X and its parent projects, ICU4C and ICU4J, is in how
it deals with locale data.

In ICU4X, data can always be explicitly passed to any function that requires data.
This enables ICU4X to achieve the following value propositions:

1. Configurable data sources (machine-readable data file, baked into code, JSON, etc).
2. Dynamic data loading at runtime (load data on demand).
3. Reduced overhead and code size (data is resolved locally at each call site).
4. Explicit support for multiple ICU4X instances sharing data.

However, as manual data management can be tedious, ICU4X also has a `compiled_data`
default Cargo feature that includes data and makes ICU4X work out-of-the box.

Subsequently, there are 3 versions of all Rust ICU4X functions that use data:

1. `*`
2. `*_unstable`
3. `*_with_buffer_provider`

# Which constructor should I use?

## When to use `*`

If you don't want to customize data at runtime (i.e. if you don't care about code size,
updating your data, etc.) you can use the `compiled_data` Cargo feature and don't have to think
about where your data comes from.

These constructors are sometimes `const` functions, this way Rust can most effectively optimize
your usage of ICU4X.

## When to use `*_unstable`

Use this constructor if your data provider implements the [`DataProvider`] trait for all
data structs in *current and future* ICU4X versions. Examples:

1. `BakedDataProvider` generated for the specific ICU4X minor version
2. Anything with a _blanket_ [`DataProvider`] impl

Since the exact set of bounds may change at any time, including in minor SemVer releases,
it is the client's responsibility to guarantee that the requirement is upheld.

## When to use `*_with_buffer_provider`

Use this constructor if your data originates as byte buffers that need to be deserialized.
All such providers should implement [`BufferProvider`]. Examples:

1. [`BlobDataProvider`]
2. [`FsDataProvider`]
3. [`ForkByMarkerProvider`] between two providers implementing [`BufferProvider`]

Please note that you must enable the `serde` Cargo feature on each crate in which you use the
`*_with_buffer_provider` constructor.

# Data Versioning Policy

The `*_with_buffer_provider` functions will succeed to compile and
run if given a data provider supporting all of the markers required for the object being
constructed, either the current or any previous version within the same SemVer major release.
For example, if a data file is built to support `FooFormatter` version 1.1, then `FooFormatter`
version 1.2 will be able to read the same data file. Likewise, backwards-compatible markers can
always be included by `icu_provider_export` to support older library versions.

The `*_unstable` functions are only guaranteed to work on data built for the exact same minor version
of ICU4X. The advantage of the `*_unstable` functions is that they result in the smallest code
size and allow for automatic data slicing when `BakedDataProvider` is used. However, the type
bounds of this function may change over time, breaking SemVer guarantees. These functions
should therefore only be used when you have full control over your data lifecycle at compile
time.

# Data Providers Over FFI

Over FFI, there is only one data provider type: [`ICU4XDataProvider`]. Internally, it is an
`enum` between`dyn `[`BufferProvider`] and a unit compiled data variant.

To control for code size, there are two Cargo features, `compiled_data` and `buffer_provider`,
that enable the corresponding items in the enum.

In Rust ICU4X, a similar enum approach was not taken because:

1. Feature-gating the enum branches gets complex across crates.
2. Without feature gating, users need to carry Serde code even if they're not using it,
   violating one of the core value propositions of ICU4X.
3. We could reduce the number of constructors from 4 to 2 but not to 1, so the educational
   benefit is limited.

[`DataProvider`]: crate::DataProvider
[`BufferProvider`]: crate::buf::BufferProvider
[`FixedProvider`]: ../../icu_provider_adapters/fixed/struct.FixedProvider.html
[`ForkByMarkerProvider`]: ../../icu_provider_adapters/fork/struct.ForkByMarkerProvider.html
[`BlobDataProvider`]: ../../icu_provider_blob/struct.BlobDataProvider.html
[`StaticDataProvider`]: ../../icu_provider_blob/struct.StaticDataProvider.html
[`FsDataProvider`]: ../../icu_provider_blob/struct.FsDataProvider.html
[`ICU4XDataProvider`]: ../../icu_capi/provider/ffi/struct.ICU4XDataProvider.html



## icu_provider::data_marker

*Declarative Macro*

Creates a data marker.

# Examples

```
icu_provider::data_marker!(DummyV1, &'static str);
```

The identifier needs to end with a `V` followed by one or more digits (the version number).

Invalid identifiers are compile-time errors (as [`data_marker!`](crate::data_marker) uses `const`).

```compile_fail,E0080
icu_provider::data_marker!(Dummy, &'static str);
```

```rust
macro_rules! data_marker {
    ($(#[$doc:meta])* $name:ident, $($debug:literal,)? $struct:ty $(, $(#[$meta:meta])* $info_field:ident = $info_val:expr)* $(,)?) => { ... };
}
```



## icu_provider::data_struct

*Declarative Macro*

Implements required traits on data structs, such as [`MaybeEncodeAsVarULE`].

```rust
macro_rules! data_struct {
    (<$generic:ident: $bound:tt> $ty:path $(, $(#[$attr:meta])*)?) => { ... };
    ($ty:path $(, $(#[$attr:meta])*)?) => { ... };
    (
        $ty:ty,
        varule: $varule:ty,
        $(#[$attr:meta])*
        encode_as_varule: $encode_as_varule:expr
    ) => { ... };
}
```



## Module: dynutil

Utilities for using trait objects with `DataPayload`.



## Module: hello_world

Data provider returning multilingual "Hello World" strings for testing.



## Module: marker

Additional [`DataMarker`](super::DataMarker) helpers.



## Module: prelude

Core selection of APIs and structures for the ICU4X data provider.



## Module: ule

Traits that data provider implementations can use to optimize storage
by using [`VarULE`](zerovec::ule::VarULE).

See [`MaybeAsVarULE`] for details.



