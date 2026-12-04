**gltf_json > asset**

# Module: asset

## Contents

**Structs**

- [`Asset`](#asset) - Metadata about the glTF asset.

---

## gltf_json::asset::Asset

*Struct*

Metadata about the glTF asset.

**Fields:**
- `copyright: Option<String>` - A copyright message suitable for display to credit the content creator.
- `extensions: Option<extensions::asset::Asset>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `generator: Option<String>` - Tool that generated this glTF model.
- `min_version: Option<String>` - The minimum glTF version that this asset targets.
- `version: String` - The glTF version of this asset.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



