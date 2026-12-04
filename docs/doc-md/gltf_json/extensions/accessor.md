**gltf_json > extensions > accessor**

# Module: extensions::accessor

## Contents

**Modules**

- [`sparse`](#sparse) - Contains data structures for sparse storage.

**Structs**

- [`Accessor`](#accessor) - A typed view into a buffer view.

---

## gltf_json::extensions::accessor::Accessor

*Struct*

A typed view into a buffer view.

**Fields:**
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## Module: sparse

Contains data structures for sparse storage.



