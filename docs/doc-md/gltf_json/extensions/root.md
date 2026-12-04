**gltf_json > extensions > root**

# Module: extensions::root

## Contents

**Structs**

- [`KhrLightsPunctual`](#khrlightspunctual)
- [`Root`](#root) - The root object of a glTF 2.0 asset.

---

## gltf_json::extensions::root::KhrLightsPunctual

*Struct*

**Fields:**
- `lights: Vec<crate::extensions::scene::khr_lights_punctual::Light>` - Lights at this node.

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



## gltf_json::extensions::root::Root

*Struct*

The root object of a glTF 2.0 asset.

**Fields:**
- `khr_lights_punctual: Option<KhrLightsPunctual>`
- `others: serde_json::Map<String, serde_json::Value>`

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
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



