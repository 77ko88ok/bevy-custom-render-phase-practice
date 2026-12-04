**indexmap**

# Module: indexmap

## Contents

**Modules**

- [`map`](#map) - [`IndexMap`] is a hash table where the iteration order of the key-value
- [`set`](#set) - A hash set implemented using [`IndexMap`]

**Macros**

- [`indexmap`](#indexmap) - Create an [`IndexMap`][crate::IndexMap] from a list of key-value pairs
- [`indexmap_with_default`](#indexmap_with_default) - Create an [`IndexMap`][crate::IndexMap] from a list of key-value pairs
- [`indexset`](#indexset) - Create an [`IndexSet`][crate::IndexSet] from a list of values
- [`indexset_with_default`](#indexset_with_default) - Create an [`IndexSet`][crate::IndexSet] from a list of values

**Structs**

- [`TryReserveError`](#tryreserveerror) - The error type for [`try_reserve`][IndexMap::try_reserve] methods.

**Enums**

- [`GetDisjointMutError`](#getdisjointmuterror) - The error type returned by [`get_disjoint_indices_mut`][`IndexMap::get_disjoint_indices_mut`].

---

## indexmap::GetDisjointMutError

*Enum*

The error type returned by [`get_disjoint_indices_mut`][`IndexMap::get_disjoint_indices_mut`].

It indicates one of two possible errors:
- An index is out-of-bounds.
- The same index appeared multiple times in the array.

**Variants:**
- `IndexOutOfBounds` - An index provided was out-of-bounds for the slice.
- `OverlappingIndices` - Two indices provided were overlapping.

**Traits:** Eq, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## indexmap::TryReserveError

*Struct*

The error type for [`try_reserve`][IndexMap::try_reserve] methods.

**Traits:** Error, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## indexmap::indexmap

*Declarative Macro*

Create an [`IndexMap`][crate::IndexMap] from a list of key-value pairs

## Example

```
use indexmap::indexmap;

let map = indexmap!{
    "a" => 1,
    "b" => 2,
};
assert_eq!(map["a"], 1);
assert_eq!(map["b"], 2);
assert_eq!(map.get("c"), None);

// "a" is the first key
assert_eq!(map.keys().next(), Some(&"a"));
```

```rust
macro_rules! indexmap {
    () => { ... };
    ($($key:expr => $value:expr),+ $(,)?) => { ... };
}
```



## indexmap::indexmap_with_default

*Declarative Macro*

Create an [`IndexMap`][crate::IndexMap] from a list of key-value pairs
and a [`BuildHasherDefault`][core::hash::BuildHasherDefault]-wrapped custom hasher.

## Example

```
use indexmap::indexmap_with_default;
use fnv::FnvHasher;

let map = indexmap_with_default!{
    FnvHasher;
    "a" => 1,
    "b" => 2,
};
assert_eq!(map["a"], 1);
assert_eq!(map["b"], 2);
assert_eq!(map.get("c"), None);

// "a" is the first key
assert_eq!(map.keys().next(), Some(&"a"));
```

This can also be initialized in `const` contexts:

```
use indexmap::{IndexMap, indexmap_with_default};
use fnv::FnvBuildHasher; // = BuildHasherDefault<FnvHasher>
use std::sync::Mutex;

static GLOBAL: Mutex<IndexMap<String, i32, FnvBuildHasher>> =
    Mutex::new(indexmap_with_default!());

if let Ok(mut map) = GLOBAL.lock() {
    map.insert("a".into(), 1);
    map.insert("b".into(), 2);
}

assert_eq!(GLOBAL.lock().unwrap()["a"], 1);
assert_eq!(GLOBAL.lock().unwrap()["b"], 2);
```

```rust
macro_rules! indexmap_with_default {
    () => { ... };
    ($H:ty $(;)?) => { ... };
    ($H:ty; $($key:expr => $value:expr),+ $(,)?) => { ... };
}
```



## indexmap::indexset

*Declarative Macro*

Create an [`IndexSet`][crate::IndexSet] from a list of values

## Example

```
use indexmap::indexset;

let set = indexset!{
    "a",
    "b",
};
assert!(set.contains("a"));
assert!(set.contains("b"));
assert!(!set.contains("c"));

// "a" is the first value
assert_eq!(set.iter().next(), Some(&"a"));
```

```rust
macro_rules! indexset {
    () => { ... };
    ($($value:expr),+ $(,)?) => { ... };
}
```



## indexmap::indexset_with_default

*Declarative Macro*

Create an [`IndexSet`][crate::IndexSet] from a list of values
and a [`BuildHasherDefault`][core::hash::BuildHasherDefault]-wrapped custom hasher.

## Example

```
use indexmap::indexset_with_default;
use fnv::FnvHasher;

let set = indexset_with_default!{
    FnvHasher;
    "a",
    "b",
};
assert!(set.contains("a"));
assert!(set.contains("b"));
assert!(!set.contains("c"));

// "a" is the first value
assert_eq!(set.iter().next(), Some(&"a"));
```

This can also be initialized in `const` contexts:

```
use indexmap::{IndexSet, indexset_with_default};
use fnv::FnvBuildHasher; // = BuildHasherDefault<FnvHasher>
use std::sync::Mutex;

static INTERN: Mutex<IndexSet<String, FnvBuildHasher>> =
    Mutex::new(indexset_with_default!());

if let Ok(mut set) = INTERN.lock() {
    set.insert("a".into());
    set.insert("b".into());
    set.insert("c".into());
}

assert!(INTERN.lock().unwrap().contains("a"));
assert!(INTERN.lock().unwrap().contains("b"));
assert!(INTERN.lock().unwrap().contains("c"));
```

```rust
macro_rules! indexset_with_default {
    () => { ... };
    ($H:ty $(;)?) => { ... };
    ($H:ty; $($value:expr),+ $(,)?) => { ... };
}
```



## Module: map

[`IndexMap`] is a hash table where the iteration order of the key-value
pairs is independent of the hash values of the keys.



## Module: set

A hash set implemented using [`IndexMap`]



