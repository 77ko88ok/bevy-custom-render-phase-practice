**bevy_asset > id**

# Module: id

## Contents

**Enums**

- [`AssetId`](#assetid) - A unique runtime-only identifier for an [`Asset`]. This is cheap to [`Copy`]/[`Clone`] and is not directly tied to the
- [`UntypedAssetId`](#untypedassetid) - An "untyped" / "generic-less" [`Asset`] identifier that behaves much like [`AssetId`], but stores the [`Asset`] type
- [`UntypedAssetIdConversionError`](#untypedassetidconversionerror) - Errors preventing the conversion of to/from an [`UntypedAssetId`] and an [`AssetId`].

---

## bevy_asset::id::AssetId

*Enum*

A unique runtime-only identifier for an [`Asset`]. This is cheap to [`Copy`]/[`Clone`] and is not directly tied to the
lifetime of the Asset. This means it _can_ point to an [`Asset`] that no longer exists.

For an identifier tied to the lifetime of an asset, see [`Handle`](`crate::Handle`).

For an "untyped" / "generic-less" id, see [`UntypedAssetId`].

**Generic Parameters:**
- A

**Variants:**
- `Index{ index: crate::AssetIndex, marker: core::marker::PhantomData<fn(...)> }` - A small / efficient runtime identifier that can be used to efficiently look up an asset stored in [`Assets`]. This is
- `Uuid{ uuid: uuid::Uuid }` - A stable-across-runs / const asset identifier. This will only be used if an asset is explicitly registered in [`Assets`]

**Methods:**

- `fn invalid() -> Self` - Returns an [`AssetId`] with [`Self::INVALID_UUID`], which _should_ never be assigned to.
- `fn untyped(self: Self) -> UntypedAssetId` - Converts this to an "untyped" / "generic-less" [`Asset`] identifier that stores the type information

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(value: (AssetIndex, PhantomData<fn(...)>)) -> Self`
- **From**
  - `fn from(value: & mut Handle<A>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &UntypedAssetId) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Equivalent**
  - `fn equivalent(self: &Self, key: &Handle<T>) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **From**
  - `fn from(value: &Handle<A>) -> Self`
- **TryFrom**
  - `fn try_from(value: UntypedAssetId) -> Result<Self, <Self as >::Error>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **From**
  - `fn from(value: Uuid) -> Self`
- **From**
  - `fn from(value: AssetIndex) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &UntypedAssetId) -> Option<core::cmp::Ordering>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## bevy_asset::id::UntypedAssetId

*Enum*

An "untyped" / "generic-less" [`Asset`] identifier that behaves much like [`AssetId`], but stores the [`Asset`] type
information at runtime instead of compile-time. This increases the size of the type, but it enables storing asset ids
across asset types together and enables comparisons between them.

**Variants:**
- `Index{ type_id: core::any::TypeId, index: crate::AssetIndex }` - A small / efficient runtime identifier that can be used to efficiently look up an asset stored in [`Assets`]. This is
- `Uuid{ type_id: core::any::TypeId, uuid: uuid::Uuid }` - A stable-across-runs / const asset identifier. This will only be used if an asset is explicitly registered in [`Assets`]

**Methods:**

- `fn typed_unchecked<A>(self: Self) -> AssetId<A>` - Converts this to a "typed" [`AssetId`] without checking the stored type to see if it matches the target `A` [`Asset`] type.
- `fn typed_debug_checked<A>(self: Self) -> AssetId<A>` - Converts this to a "typed" [`AssetId`]. When compiled in debug-mode it will check to see if the stored type
- `fn typed<A>(self: Self) -> AssetId<A>` - Converts this to a "typed" [`AssetId`].
- `fn try_typed<A>(self: Self) -> Result<AssetId<A>, UntypedAssetIdConversionError>` - Try to convert this to a "typed" [`AssetId`].
- `fn type_id(self: &Self) -> TypeId` - Returns the stored [`TypeId`] of the referenced [`Asset`].

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &AssetId<A>) -> Option<core::cmp::Ordering>`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl FnMut(UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: & mut Handle<A>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &AssetId<A>) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **From**
  - `fn from(value: AssetId<A>) -> Self`
- **From**
  - `fn from(value: &UntypedHandle) -> Self`
- **From**
  - `fn from(value: &Handle<A>) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



## bevy_asset::id::UntypedAssetIdConversionError

*Enum*

Errors preventing the conversion of to/from an [`UntypedAssetId`] and an [`AssetId`].

**Variants:**
- `TypeIdMismatch{ expected: core::any::TypeId, found: core::any::TypeId }` - Caused when trying to convert an [`UntypedAssetId`] into an [`AssetId`] of the wrong type.

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



