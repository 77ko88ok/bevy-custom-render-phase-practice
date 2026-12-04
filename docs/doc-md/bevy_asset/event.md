**bevy_asset > event**

# Module: event

## Contents

**Structs**

- [`AssetLoadFailedEvent`](#assetloadfailedevent) - A [`Message`] emitted when a specific [`Asset`] fails to load.
- [`UntypedAssetLoadFailedEvent`](#untypedassetloadfailedevent) - An untyped version of [`AssetLoadFailedEvent`].

**Enums**

- [`AssetEvent`](#assetevent) - [`Message`]s that occur for a specific loaded [`Asset`], such as "value changed" events and "dependency" events.

---

## bevy_asset::event::AssetEvent

*Enum*

[`Message`]s that occur for a specific loaded [`Asset`], such as "value changed" events and "dependency" events.

**Generic Parameters:**
- A

**Variants:**
- `Added{ id: crate::AssetId<A> }` - Emitted whenever an [`Asset`] is added.
- `Modified{ id: crate::AssetId<A> }` - Emitted whenever an [`Asset`] value is modified.
- `Removed{ id: crate::AssetId<A> }` - Emitted whenever an [`Asset`] is removed.
- `Unused{ id: crate::AssetId<A> }` - Emitted when the last [`Handle::Strong`](`super::Handle::Strong`) of an [`Asset`] is dropped.
- `LoadedWithDependencies{ id: crate::AssetId<A> }` - Emitted whenever an [`Asset`] has been fully loaded (including its dependencies and all "recursive dependencies").

**Methods:**

- `fn is_loaded_with_dependencies<impl Into<AssetId<A>>>(self: &Self, asset_id: impl Trait) -> bool` - Returns `true` if this event is [`AssetEvent::LoadedWithDependencies`] and matches the given `id`.
- `fn is_added<impl Into<AssetId<A>>>(self: &Self, asset_id: impl Trait) -> bool` - Returns `true` if this event is [`AssetEvent::Added`] and matches the given `id`.
- `fn is_modified<impl Into<AssetId<A>>>(self: &Self, asset_id: impl Trait) -> bool` - Returns `true` if this event is [`AssetEvent::Modified`] and matches the given `id`.
- `fn is_removed<impl Into<AssetId<A>>>(self: &Self, asset_id: impl Trait) -> bool` - Returns `true` if this event is [`AssetEvent::Removed`] and matches the given `id`.
- `fn is_unused<impl Into<AssetId<A>>>(self: &Self, asset_id: impl Trait) -> bool` - Returns `true` if this event is [`AssetEvent::Unused`] and matches the given `id`.

**Traits:** Message, Copy, Eq

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_asset::event::AssetLoadFailedEvent

*Struct*

A [`Message`] emitted when a specific [`Asset`] fails to load.

For an untyped equivalent, see [`UntypedAssetLoadFailedEvent`].

**Generic Parameters:**
- A

**Fields:**
- `id: crate::AssetId<A>` - The stable identifier of the asset that failed to load.
- `path: crate::AssetPath<'static>` - The asset path that was attempted.
- `error: crate::AssetLoadError` - Why the asset failed to load.

**Methods:**

- `fn untyped(self: &Self) -> UntypedAssetLoadFailedEvent` - Converts this to an "untyped" / "generic-less" asset error event that stores the type information.

**Traits:** Message

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::event::UntypedAssetLoadFailedEvent

*Struct*

An untyped version of [`AssetLoadFailedEvent`].

**Fields:**
- `id: crate::UntypedAssetId` - The stable identifier of the asset that failed to load.
- `path: crate::AssetPath<'static>` - The asset path that was attempted.
- `error: crate::AssetLoadError` - Why the asset failed to load.

**Traits:** Message

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &AssetLoadFailedEvent<A>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



