**uuid > builder > Builder**

# Module: builder::Builder

## Contents

**Functions**

- [`from_random_bytes`](#from_random_bytes) - Creates a `Builder` for a version 4 UUID using the supplied random bytes.

---

## uuid::builder::Builder::from_random_bytes

*Function*

Creates a `Builder` for a version 4 UUID using the supplied random bytes.

This method assumes the bytes are already sufficiently random, it will only
set the appropriate bits for the UUID version and variant.

# Examples

```
# use uuid::{Builder, Variant, Version};
# let rng = || [
#     70, 235, 208, 238, 14, 109, 67, 201, 185, 13, 204, 195, 90,
# 145, 63, 62,
# ];
let random_bytes = rng();
let uuid = Builder::from_random_bytes(random_bytes).into_uuid();

assert_eq!(Some(Version::Random), uuid.get_version());
assert_eq!(Variant::RFC4122, uuid.get_variant());
```

```rust
fn from_random_bytes(random_bytes: Bytes) -> Self
```



