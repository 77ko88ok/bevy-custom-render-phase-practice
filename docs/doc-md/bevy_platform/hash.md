**bevy_platform > hash**

# Module: hash

## Contents

**Structs**

- [`FixedHasher`](#fixedhasher) - Deterministic hasher based upon a random but fixed state.
- [`Hashed`](#hashed) - A pre-hashed value of a specific type. Pre-hashing enables memoization of hashes that are expensive to compute.
- [`NoOpHash`](#noophash) - [`BuildHasher`] for types that already contain a high-quality hash.
- [`PassHash`](#passhash) - A [`BuildHasher`] that results in a [`PassHasher`].
- [`PassHasher`](#passhasher) - A no-op hash that only works on `u64`s. Will panic if attempting to

**Functions**

- [`fixed_hash_one`](#fixed_hash_one) - Hashes one value with the deterministic [`FixedHasher`].

---

## bevy_platform::hash::FixedHasher

*Struct*

Deterministic hasher based upon a random but fixed state.

**Unit Struct**

**Traits:** Copy

**Trait Implementations:**

- **BuildHasher**
  - `fn build_hasher(self: &Self) -> <Self as >::Hasher`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_platform::hash::Hashed

*Struct*

A pre-hashed value of a specific type. Pre-hashing enables memoization of hashes that are expensive to compute.

It also enables faster [`PartialEq`] comparisons by short circuiting on hash equality.
See [`PassHash`] and [`PassHasher`] for a "pass through" [`BuildHasher`] and [`Hasher`] implementation
designed to work with [`Hashed`]
See `PreHashMap` for a hashmap pre-configured to use [`Hashed`] keys.

**Generic Parameters:**
- V
- S

**Methods:**

- `fn new(value: V) -> Self` - Pre-hashes the given value using the [`BuildHasher`] configured in the [`Hashed`] type.
- `fn mutate<impl FnOnce(&mut V)>(self: & mut Self, func: impl Trait)` - Mutates the current value and re-computes the hash.
- `fn hash(self: &Self) -> u64` - The pre-computed hash.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool` - A fast impl of [`PartialEq`] that first checks that `other`'s pre-computed hash
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(value: V) -> Self`
- **Hash**
  - `fn hash<R>(self: &Self, state: & mut R)`



## bevy_platform::hash::NoOpHash

*Struct*

[`BuildHasher`] for types that already contain a high-quality hash.

**Unit Struct**

**Trait Implementations:**

- **BuildHasher**
  - `fn build_hasher(self: &Self) -> <Self as >::Hasher`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_platform::hash::PassHash

*Struct*

A [`BuildHasher`] that results in a [`PassHasher`].

**Unit Struct**

**Trait Implementations:**

- **BuildHasher**
  - `fn build_hasher(self: &Self) -> <Self as >::Hasher`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_platform::hash::PassHasher

*Struct*

A no-op hash that only works on `u64`s. Will panic if attempting to
hash a type containing non-u64 fields.

**Trait Implementations:**

- **Hasher**
  - `fn finish(self: &Self) -> u64`
  - `fn write(self: & mut Self, _bytes: &[u8])`
  - `fn write_u64(self: & mut Self, i: u64)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_platform::hash::fixed_hash_one

*Function*

Hashes one value with the deterministic [`FixedHasher`].

```rust
fn fixed_hash_one<impl Hash>(x: impl Trait) -> u64
```



