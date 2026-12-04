**gltf_json > extensions > buffer**

# Module: extensions::buffer

## Contents

**Structs**

- [`Buffer`](#buffer) - A buffer points to binary data representing geometry, animations, or skins.
- [`View`](#view) - A view into a buffer generally representing a subset of the buffer.

---

## gltf_json::extensions::buffer::Buffer

*Struct*

A buffer points to binary data representing geometry, animations, or skins.

**Fields:**
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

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
- **Default**
  - `fn default() -> Self`



## gltf_json::extensions::buffer::View

*Struct*

A view into a buffer generally representing a subset of the buffer.

**Fields:**
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



