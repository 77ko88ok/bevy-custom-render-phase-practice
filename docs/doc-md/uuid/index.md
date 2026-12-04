# uuid

Generate and parse universally unique identifiers (UUIDs).

Here's an example of a UUID:

```text
67e55044-10b1-426f-9247-bb680e5fe0c8
```

A UUID is a unique 128-bit value, stored as 16 octets, and regularly
formatted as a hex string in five groups. UUIDs are used to assign unique
identifiers to entities without requiring a central allocating authority.

They are particularly useful in distributed systems, though can be used in
disparate areas, such as databases and network protocols.  Typically a UUID
is displayed in a readable string form as a sequence of hexadecimal digits,
separated into groups by hyphens.

The uniqueness property is not strictly guaranteed, however for all
practical purposes, it can be assumed that an unintentional collision would
be extremely unlikely.

UUIDs have a number of standardized encodings that are specified in [RFC 9562](https://www.ietf.org/rfc/rfc9562.html).

# Getting started

Add the following to your `Cargo.toml`:

```toml
[dependencies.uuid]
version = "1.29.3"
# Lets you generate random UUIDs
features = [
    "v4",
]
```

When you want a UUID, you can generate one:

```
# fn main() {
# #[cfg(feature = "v4")]
# {
use uuid::Uuid;

let id = Uuid::new_v4();
# }
# }
```

If you have a UUID value, you can use its string literal form inline:

```
use uuid::{uuid, Uuid};

const ID: Uuid = uuid!("67e55044-10b1-426f-9247-bb680e5fe0c8");
```

# Working with different UUID versions

This library supports all standardized methods for generating UUIDs through individual Cargo features.

By default, this crate depends on nothing but the Rust standard library and can parse and format
UUIDs, but cannot generate them. Depending on the kind of UUID you'd like to work with, there
are Cargo features that enable generating them:

* `v1` - Version 1 UUIDs using a timestamp and monotonic counter.
* `v3` - Version 3 UUIDs based on the MD5 hash of some data.
* `v4` - Version 4 UUIDs with random data.
* `v5` - Version 5 UUIDs based on the SHA1 hash of some data.
* `v6` - Version 6 UUIDs using a timestamp and monotonic counter.
* `v7` - Version 7 UUIDs using a Unix timestamp.
* `v8` - Version 8 UUIDs using user-defined data.

This library also includes a [`Builder`] type that can be used to help construct UUIDs of any
version without any additional dependencies or features. It's a lower-level API than [`Uuid`]
that can be used when you need control over implicit requirements on things like a source
of randomness.

## Which UUID version should I use?

If you just want to generate unique identifiers then consider version 4 (`v4`) UUIDs. If you want
to use UUIDs as database keys or need to sort them then consider version 7 (`v7`) UUIDs.
Other versions should generally be avoided unless there's an existing need for them.

Some UUID versions supersede others. Prefer version 6 over version 1 and version 5 over version 3.

# Other features

Other crate features can also be useful beyond the version support:

* `serde` - adds the ability to serialize and deserialize a UUID using
  `serde`.
* `arbitrary` - adds an `Arbitrary` trait implementation to `Uuid` for
  fuzzing.
* `fast-rng` - uses a faster algorithm for generating random UUIDs when available.
  This feature requires more dependencies to compile, but is just as suitable for
  UUIDs as the default algorithm.
* `rng-rand` - forces `rand` as the backend for randomness.
* `rng-getrandom` - forces `getrandom` as the backend for randomness.
* `bytemuck` - adds a `Pod` trait implementation to `Uuid` for byte manipulation

# Unstable features

Some features are unstable. They may be incomplete or depend on other
unstable libraries. These include:

* `zerocopy` - adds support for zero-copy deserialization using the
  `zerocopy` library.

Unstable features may break between minor releases.

To allow unstable features, you'll need to enable the Cargo feature as
normal, but also pass an additional flag through your environment to opt-in
to unstable `uuid` features:

```text
RUSTFLAGS="--cfg uuid_unstable"
```

# Building for other targets

## WebAssembly

For WebAssembly, enable the `js` feature:

```toml
[dependencies.uuid]
version = "1.29.3"
features = [
    "v4",
    "v7",
    "js",
]
```

## Embedded

For embedded targets without the standard library, you'll need to
disable default features when building `uuid`:

```toml
[dependencies.uuid]
version = "1.29.3"
default-features = false
```

Some additional features are supported in no-std environments:

* `v1`, `v3`, `v5`, `v6`, and `v8`.
* `serde`.

If you need to use `v4` or `v7` in a no-std environment, you'll need to
produce random bytes yourself and then pass them to [`Builder::from_random_bytes`]
without enabling the `v4` or `v7` features.

If you're using `getrandom`, you can specify the `rng-getrandom` or `rng-rand`
features of `uuid` and configure `getrandom`'s provider per its docs. `uuid`
may upgrade its version of `getrandom` in minor releases.

# Examples

Parse a UUID given in the simple format and print it as a URN:

```
# use uuid::Uuid;
# fn main() -> Result<(), uuid::Error> {
let my_uuid = Uuid::parse_str("a1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8")?;

println!("{}", my_uuid.urn());
# Ok(())
# }
```

Generate a random UUID and print it out in hexadecimal form:

```
// Note that this requires the `v4` feature to be enabled.
# use uuid::Uuid;
# fn main() {
# #[cfg(feature = "v4")] {
let my_uuid = Uuid::new_v4();

println!("{}", my_uuid);
# }
# }
```

# References

* [Wikipedia: Universally Unique Identifier](http://en.wikipedia.org/wiki/Universally_unique_identifier)
* [RFC 9562: Universally Unique IDentifiers (UUID)](https://www.ietf.org/rfc/rfc9562.html).

[`wasm-bindgen`]: https://crates.io/crates/wasm-bindgen

## Modules

### [`uuid`](uuid.md)

*1 macro, 1 struct, 1 type alias, 2 enums, 3 modules*

### [`Uuid`](Uuid.md)

*6 functions*

### [`builder`](builder.md)

*1 struct*

### [`builder::Builder`](builder/Builder.md)

*1 function*

### [`error`](error.md)

*1 struct*

### [`external::serde_support`](external/serde_support.md)

*6 modules*

### [`external::serde_support::braced`](external/serde_support/braced.md)

*1 module, 2 functions*

### [`external::serde_support::braced::option`](external/serde_support/braced/option.md)

*2 functions*

### [`external::serde_support::bytes`](external/serde_support/bytes.md)

*1 module, 2 functions*

### [`external::serde_support::bytes::option`](external/serde_support/bytes/option.md)

*2 functions*

### [`external::serde_support::compact`](external/serde_support/compact.md)

*1 module, 2 functions*

### [`external::serde_support::compact::option`](external/serde_support/compact/option.md)

*2 functions*

### [`external::serde_support::hyphenated`](external/serde_support/hyphenated.md)

*1 module, 2 functions*

### [`external::serde_support::hyphenated::option`](external/serde_support/hyphenated/option.md)

*2 functions*

### [`external::serde_support::simple`](external/serde_support/simple.md)

*1 module, 2 functions*

### [`external::serde_support::simple::option`](external/serde_support/simple/option.md)

*2 functions*

### [`external::serde_support::urn`](external/serde_support/urn.md)

*1 module, 2 functions*

### [`external::serde_support::urn::option`](external/serde_support/urn/option.md)

*2 functions*

### [`fmt`](fmt.md)

*4 structs*

### [`non_nil`](non_nil.md)

*1 struct*

### [`timestamp`](timestamp.md)

*1 constant, 1 module, 1 struct, 1 trait*

### [`timestamp::Timestamp`](timestamp/Timestamp.md)

*1 function*

### [`timestamp::context`](timestamp/context.md)

*1 struct*

### [`timestamp::context::std_support`](timestamp/context/std_support.md)

*1 struct*

