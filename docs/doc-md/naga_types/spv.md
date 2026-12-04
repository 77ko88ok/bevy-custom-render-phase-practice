**naga_types > spv**

# Module: spv

## Contents

**Structs**

- [`BindingInfo`](#bindinginfo)

**Type Aliases**

- [`BindingMap`](#bindingmap)

---

## naga_types::spv::BindingInfo

*Struct*

**Fields:**
- `descriptor_set: u32`
- `binding: u32`
- `binding_array_size: Option<u32>` - If the binding is an unsized binding array, this overrides the size.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga_types::spv::BindingMap

*Type Alias*: `alloc::collections::BTreeMap<crate::ResourceBinding, BindingInfo>`



