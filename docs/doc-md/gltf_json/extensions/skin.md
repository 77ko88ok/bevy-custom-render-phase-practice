**gltf_json > extensions > skin**

# Module: extensions::skin

## Contents

**Structs**

- [`Skin`](#skin) - Joints and matrices defining a skin.

---

## gltf_json::extensions::skin::Skin

*Struct*

Joints and matrices defining a skin.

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



