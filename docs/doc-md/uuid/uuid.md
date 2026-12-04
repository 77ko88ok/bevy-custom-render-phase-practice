**uuid > Uuid**

# Module: Uuid

## Contents

**Functions**

- [`from_fields`](#from_fields) - Creates a UUID from four field values.
- [`get_version`](#get_version) - Returns the version of the UUID.
- [`get_version_num`](#get_version_num) - Returns the version number of the UUID.
- [`new_v4`](#new_v4) - Creates a random UUID.
- [`nil`](#nil) - The 'nil UUID' (all zeros).
- [`to_fields_le`](#to_fields_le) - Returns the four field values of the UUID in little-endian order.

---

## uuid::Uuid::from_fields

*Function*

Creates a UUID from four field values.

# Examples

Basic usage:

```
# use uuid::Uuid;
let d1 = 0xa1a2a3a4;
let d2 = 0xb1b2;
let d3 = 0xc1c2;
let d4 = [0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8];

let uuid = Uuid::from_fields(d1, d2, d3, &d4);

assert_eq!(
    "a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8",
    uuid.hyphenated().to_string(),
);
```

```rust
fn from_fields(d1: u32, d2: u16, d3: u16, d4: &[u8; 8]) -> Uuid
```



## uuid::Uuid::get_version

*Function*

Returns the version of the UUID.

This represents the algorithm used to generate the value.
If the version field doesn't contain a recognized version then `None`
is returned. If you're trying to read the version for a future extension
you can also use [`Uuid::get_version_num`] to unconditionally return a
number. Future extensions may start to return `Some` once they're
standardized and supported.

# Examples

Basic usage:

```
# use uuid::{Uuid, Version};
# fn main() -> Result<(), uuid::Error> {
let my_uuid = Uuid::parse_str("02f09a3f-1624-3b1d-8409-44eff7708208")?;

assert_eq!(Some(Version::Md5), my_uuid.get_version());
# Ok(())
# }
```

# References

* [Version Field in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-4.2)

```rust
fn get_version(self: &Self) -> Option<Version>
```



## uuid::Uuid::get_version_num

*Function*

Returns the version number of the UUID.

This represents the algorithm used to generate the value.
This method is the future-proof alternative to [`Uuid::get_version`].

# Examples

Basic usage:

```
# use uuid::Uuid;
# fn main() -> Result<(), uuid::Error> {
let my_uuid = Uuid::parse_str("02f09a3f-1624-3b1d-8409-44eff7708208")?;

assert_eq!(3, my_uuid.get_version_num());
# Ok(())
# }
```

# References

* [Version Field in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-4.2)

```rust
fn get_version_num(self: &Self) -> usize
```



## uuid::Uuid::new_v4

*Function*

Creates a random UUID.

This uses the [`getrandom`] crate to utilise the operating system's RNG
as the source of random numbers. If you'd like to use a custom
generator, don't use this method: generate random bytes using your
custom generator and pass them to the
[`uuid::Builder::from_random_bytes`][from_random_bytes] function
instead.

Note that usage of this method requires the `v4` feature of this crate
to be enabled.

# Examples

Basic usage:

```
# use uuid::{Uuid, Version};
let uuid = Uuid::new_v4();

assert_eq!(Some(Version::Random), uuid.get_version());
```

# References

* [UUID Version 4 in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-5.4)

[`getrandom`]: https://crates.io/crates/getrandom
[from_random_bytes]: struct.Builder.html#method.from_random_bytes

```rust
fn new_v4() -> Uuid
```



## uuid::Uuid::nil

*Function*

The 'nil UUID' (all zeros).

The nil UUID is a special form of UUID that is specified to have all
128 bits set to zero.

# References

* [Nil UUID in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-5.9)

# Examples

Basic usage:

```
# use uuid::Uuid;
let uuid = Uuid::nil();

assert_eq!(
    "00000000-0000-0000-0000-000000000000",
    uuid.hyphenated().to_string(),
);
```

```rust
fn nil() -> Self
```



## uuid::Uuid::to_fields_le

*Function*

Returns the four field values of the UUID in little-endian order.

The bytes in the returned integer fields will be converted from
big-endian order. This is based on the endianness of the UUID,
rather than the target environment so bytes will be flipped on both
big and little endian machines.

# Examples

```
use uuid::Uuid;

# fn main() -> Result<(), uuid::Error> {
let uuid = Uuid::parse_str("a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8")?;

assert_eq!(
    uuid.to_fields_le(),
    (
        0xa4a3a2a1,
        0xb2b1,
        0xc2c1,
        &[0xd1, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8],
    )
);
# Ok(())
# }
```

```rust
fn to_fields_le(self: &Self) -> (u32, u16, u16, &[u8; 8])
```



