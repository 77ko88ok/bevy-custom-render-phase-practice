**bevy_utils > map**

# Module: map

## Contents

**Traits**

- [`PreHashMapExt`](#prehashmapext) - Extension methods intended to add functionality to [`PreHashMap`].
- [`TypeIdHashMapExt`](#typeidhashmapext) - Extension trait to make use of [`TypeIdHashMap`] more ergonomic.
- [`TypeIdMapExt`](#typeidmapext) - Extension trait to make use of [`TypeIdIndexMap`] more ergonomic.

**Type Aliases**

- [`PreHashMap`](#prehashmap) - A [`HashMap`] pre-configured to use [`Hashed`] keys and [`PassHash`] passthrough hashing.
- [`TypeIdHashMap`](#typeidhashmap) - A specialized hash map type with a key of [`TypeId`].
- [`TypeIdIndexMap`](#typeidindexmap) - A specialized index map type with a key of [`TypeId`].
- [`TypeIdMap`](#typeidmap) - Deprecated compatibility alias for [`TypeIdIndexMap`].

---

## bevy_utils::map::PreHashMap

*Type Alias*: `bevy_platform::collections::HashMap<bevy_platform::Hashed<K>, V, bevy_platform::PassHash>`

A [`HashMap`] pre-configured to use [`Hashed`] keys and [`PassHash`] passthrough hashing.
Iteration order only depends on the order of insertions and deletions.



## bevy_utils::map::PreHashMapExt

*Trait*

Extension methods intended to add functionality to [`PreHashMap`].

**Methods:**

- `get_or_insert_with`: Tries to get or insert the value for the given `key` using the pre-computed hash first.



## bevy_utils::map::TypeIdHashMap

*Type Alias*: `bevy_platform::collections::HashMap<core::any::TypeId, V, bevy_platform::NoOpHash>`

A specialized hash map type with a key of [`TypeId`].



## bevy_utils::map::TypeIdHashMapExt

*Trait*

Extension trait to make use of [`TypeIdHashMap`] more ergonomic.

**Methods:**

- `insert_type`: Inserts a value for the type `T`.
- `get_type`: Returns a reference to the value for type `T`, if one exists.
- `get_type_mut`: Returns a mutable reference to the value for type `T`, if one exists.
- `remove_type`: Removes type `T` from the map, returning the value for this
- `entry_type`: Gets the type `T`'s entry in the map for in-place manipulation.



## bevy_utils::map::TypeIdIndexMap

*Type Alias*: `indexmap::map::IndexMap<core::any::TypeId, V, bevy_platform::NoOpHash>`

A specialized index map type with a key of [`TypeId`].
Iteration order only depends on the order of insertions and deletions.



## bevy_utils::map::TypeIdMap

*Type Alias*: `TypeIdIndexMap<V>`

Deprecated compatibility alias for [`TypeIdIndexMap`].



## bevy_utils::map::TypeIdMapExt

*Trait*

Extension trait to make use of [`TypeIdIndexMap`] more ergonomic.

Each function on this trait is a trivial wrapper for a map function,
replacing a `TypeId` key with a generic parameter `T`.

# Examples

```rust
# use std::any::TypeId;
# use bevy_utils::TypeIdIndexMap;
use bevy_utils::TypeIdMapExt;

struct MyType;

// Using the built-in map functions requires manually looking up `TypeId`s.
let mut map = TypeIdIndexMap::default();
map.insert(TypeId::of::<MyType>(), 7);
assert_eq!(map.get(&TypeId::of::<MyType>()), Some(&7));

// Using `TypeIdMapExt` functions does the lookup for you.
map.insert_type::<MyType>(7);
assert_eq!(map.get_type::<MyType>(), Some(&7));
```

**Methods:**

- `insert_type`: Inserts a value for the type `T`.
- `get_type`: Returns a reference to the value for type `T`, if one exists.
- `get_type_mut`: Returns a mutable reference to the value for type `T`, if one exists.
- `remove_type`: Removes type `T` from the map, returning the value for this
- `entry_type`: Gets the type `T`'s entry in the map for in-place manipulation.



