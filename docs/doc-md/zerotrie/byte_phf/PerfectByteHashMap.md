**zerotrie > byte_phf > PerfectByteHashMap**

# Module: byte_phf::PerfectByteHashMap

## Contents

**Functions**

- [`as_bytes`](#as_bytes) - Returns the map as bytes. The map can be recovered with [`Self::from_store`]
- [`from_bytes`](#from_bytes) - Creates an instance from pre-existing bytes. See [`Self::as_bytes`].
- [`from_store`](#from_store) - Creates an instance from a pre-existing store. See [`Self::as_bytes`].

---

## zerotrie::byte_phf::PerfectByteHashMap::as_bytes

*Function*

Returns the map as bytes. The map can be recovered with [`Self::from_store`]
or [`Self::from_bytes`].

```rust
fn as_bytes(self: &Self) -> &[u8]
```



## zerotrie::byte_phf::PerfectByteHashMap::from_bytes

*Function*

Creates an instance from pre-existing bytes. See [`Self::as_bytes`].

```rust
fn from_bytes(bytes: &[u8]) -> &Self
```



## zerotrie::byte_phf::PerfectByteHashMap::from_store

*Function*

Creates an instance from a pre-existing store. See [`Self::as_bytes`].

```rust
fn from_store(store: Store) -> Self
```



