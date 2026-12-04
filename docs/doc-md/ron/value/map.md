**ron > value > map**

# Module: value::map

## Contents

**Structs**

- [`Map`](#map) - A [`Value`] to [`Value`] map.

---

## ron::value::map::Map

*Struct*

A [`Value`] to [`Value`] map.

This structure either uses a [`BTreeMap`](alloc::collections::BTreeMap) or the
[`IndexMap`](indexmap::IndexMap) internally.
The latter can be used by enabling the `indexmap` feature. This can be used
to preserve the order of the parsed map.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new, empty [`Map`].
- `fn len(self: &Self) -> usize` - Returns the number of elements in the map.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if `self.len() == 0`, `false` otherwise.
- `fn get(self: &Self, key: &Value) -> Option<&Value>` - Immutably looks up an element by its `key`.
- `fn get_mut(self: & mut Self, key: &Value) -> Option<& mut Value>` - Mutably looks up an element by its `key`.
- `fn insert<impl Into<Value>, impl Into<Value>>(self: & mut Self, key: impl Trait, value: impl Trait) -> Option<Value>` - Inserts a new element, returning the previous element with this `key` if
- `fn remove(self: & mut Self, key: &Value) -> Option<Value>` - Removes an element by its `key`.
- `fn iter(self: &Self) -> impl Trait` - Iterate all key-value pairs.
- `fn iter_mut(self: & mut Self) -> impl Trait` - Iterate all key-value pairs mutably.
- `fn keys(self: &Self) -> impl Trait` - Iterate all keys.
- `fn values(self: &Self) -> impl Trait` - Iterate all values.
- `fn values_mut(self: & mut Self) -> impl Trait` - Iterate all values mutably.
- `fn retain<F>(self: & mut Self, keep: F)` - Retains only the elements specified by the `keep` predicate.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Map) -> Ordering`
- **Index**
  - `fn index(self: &Self, index: &Value) -> &<Self as >::Output`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Map) -> bool`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Map) -> Option<Ordering>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: &Value) -> & mut <Self as >::Output`



