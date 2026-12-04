**gltf_json > extras**

# Module: extras

## Contents

**Structs**

- [`Void`](#void) - Type representing no user-defined data.

**Type Aliases**

- [`Extras`](#extras) - Data type of the `extras` attribute on all glTF objects.

---

## gltf_json::extras::Extras

*Type Alias*: `Option<::std::boxed::Box<RawValue>>`

Data type of the `extras` attribute on all glTF objects.



## gltf_json::extras::Void

*Struct*

Type representing no user-defined data.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



