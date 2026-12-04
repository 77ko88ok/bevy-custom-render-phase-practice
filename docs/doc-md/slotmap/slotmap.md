**slotmap**

# Module: slotmap

## Contents

**Modules**

- [`basic`](#basic) - Contains the slot map implementation.
- [`dense`](#dense) - Contains the dense slot map implementation.
- [`hop`](#hop) - Contains the faster iteration, slower insertion/removal slot map
- [`secondary`](#secondary) - Contains the secondary map implementation.
- [`sparse_secondary`](#sparse_secondary) - Contains the sparse secondary map implementation.

**Macros**

- [`new_key_type`](#new_key_type) - A helper macro to create new key types. If you use a new key type for each

**Structs**

- [`DefaultKey`](#defaultkey) - The default slot map key type.
- [`KeyData`](#keydata) - The actual data stored in a [`Key`].

**Traits**

- [`Key`](#key) - Key used to access stored values in a slot map.

---

## slotmap::DefaultKey

*Struct*

The default slot map key type.

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(k: $crate::KeyData) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Key**
  - `fn data(self: &Self) -> $crate::KeyData`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## slotmap::Key

*Trait*

Key used to access stored values in a slot map.

Do not use a key from one slot map in another. The behavior is safe but
non-sensical (and might panic in case of out-of-bounds).

To prevent this, it is suggested to have a unique key type for each slot
map. You can create new key types using [`new_key_type!`], which makes a
new type identical to [`DefaultKey`], just with a different name.

This trait is intended to be a thin wrapper around [`KeyData`], and all
methods must behave exactly as if we're operating on a [`KeyData`] directly.
The internal unsafe code relies on this, therefore this trait is `unsafe` to
implement. It is strongly suggested to simply use [`new_key_type!`] instead
of implementing this trait yourself.

# Safety
All methods and trait implementations must behave exactly as if we're
operating on a [`KeyData`] directly.

**Methods:**

- `null`: Creates a new key that is always invalid and distinct from any non-null
- `is_null`: Checks if a key is null. There is only a single null key, that is
- `data`: Gets the [`KeyData`] stored in this key.



## slotmap::KeyData

*Struct*

The actual data stored in a [`Key`].

This implements [`Ord`] so keys can be stored in e.g.
[`BTreeMap`](std::collections::BTreeMap), but the order of keys is
unspecified.

**Methods:**

- `fn as_ffi(self: Self) -> u64` - Returns the key data as a 64-bit integer. No guarantees about its value
- `fn from_ffi(value: u64) -> Self` - Iff `value` is a value received from `k.as_ffi()`, returns a key equal

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## Module: basic

Contains the slot map implementation.



## Module: dense

Contains the dense slot map implementation.



## Module: hop

Contains the faster iteration, slower insertion/removal slot map
implementation.

This data structure is essentially the same as a regular [`SlotMap`], but
maintains extra information when inserting/removing elements that allows it
to 'hop over' vacant slots during iteration, making it potentially much
faster for iteration.

The trade-off is that compared to a regular [`SlotMap`] insertion/removal is
roughly twice as slow. Random indexing has identical performance for both.

[`SlotMap`]: crate::SlotMap



## slotmap::new_key_type

*Declarative Macro*

A helper macro to create new key types. If you use a new key type for each
slot map you create you can entirely prevent using the wrong key on the
wrong slot map.

The type constructed by this macro is defined exactly as [`DefaultKey`],
but is a distinct type for the type checker and does not implicitly convert.

# Examples

```
# use slotmap::*;
new_key_type! {
    // A private key type.
    struct RocketKey;

    // A public key type with a doc comment.
    /// Key for the user slot map.
    pub struct UserKey;
}

fn main() {
    let mut users = SlotMap::with_key();
    let mut rockets = SlotMap::with_key();
    let bob: UserKey = users.insert("bobby");
    let apollo: RocketKey = rockets.insert("apollo");
    // Now this is a type error because rockets.get expects an RocketKey:
    // rockets.get(bob);

    // If for some reason you do end up needing to convert (e.g. storing
    // keys of multiple slot maps in the same data structure without
    // boxing), you can use KeyData as an intermediate representation. This
    // does mean that once again you are responsible for not using the wrong
    // key on the wrong slot map.
    let keys = vec![bob.data(), apollo.data()];
    println!("{} likes rocket {}",
             users[keys[0].into()], rockets[keys[1].into()]);
}
```

```rust
macro_rules! new_key_type {
    ( $(#[$outer:meta])* $vis:vis struct $name:ident; $($rest:tt)* ) => { ... };
    () => { ... };
}
```



## Module: secondary

Contains the secondary map implementation.



## Module: sparse_secondary

Contains the sparse secondary map implementation.



