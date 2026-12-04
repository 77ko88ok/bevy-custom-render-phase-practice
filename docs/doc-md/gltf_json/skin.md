**gltf_json > skin**

# Module: skin

## Contents

**Structs**

- [`Skin`](#skin) - Joints and matrices defining a skin.

---

## gltf_json::skin::Skin

*Struct*

Joints and matrices defining a skin.

**Fields:**
- `extensions: Option<extensions::skin::Skin>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `inverse_bind_matrices: Option<crate::Index<accessor::Accessor>>` - The index of the accessor containing the 4x4 inverse-bind matrices.
- `joints: Vec<crate::Index<scene::Node>>` - Indices of skeleton nodes used as joints in this skin.
- `name: Option<String>` - Optional user-defined name for this object.
- `skeleton: Option<crate::Index<scene::Node>>` - The index of the node used as a skeleton root.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



