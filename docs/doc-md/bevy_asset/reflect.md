**bevy_asset > reflect**

# Module: reflect

## Contents

**Structs**

- [`HandleDeserializeProcessor`](#handledeserializeprocessor) - A [`ReflectDeserializerProcessor`] that manually deserializes [`Handle`] and [`UntypedHandle`],
- [`HandleSerializeProcessor`](#handleserializeprocessor) - A [`ReflectSerializerProcessor`] that manually serializes [`Handle`] and [`UntypedHandle`], and
- [`ReflectAsset`](#reflectasset) - Type data for the [`TypeRegistry`] used to operate on reflected [`Asset`]s.
- [`ReflectHandle`](#reflecthandle) - Reflect type data struct relating a [`Handle<T>`] back to the `T` asset type.
- [`TypedHandleReference`](#typedhandlereference) - The "stable" data of a handle whose asset type information is stored internally.

**Enums**

- [`EphemeralHandleBehavior`](#ephemeralhandlebehavior) - Specifies the action that will be taken when attempting to serialize an ephemeral handle.
- [`HandleReference`](#handlereference) - The "stable" data of a handle that can be serialized and deserialized.

**Traits**

- [`LoadFromPath`](#loadfrompath) - A trait for loading an asset.

---

## bevy_asset::reflect::EphemeralHandleBehavior

*Enum*

Specifies the action that will be taken when attempting to serialize an ephemeral handle.

Ephemeral handles are handles to assets that were not loaded. Specifically, these are handles to
assets that were manually added.

**Variants:**
- `Silent` - Ephemeral handles are entirely ignored and are serialized as the default [`Handle`].
- `Warn` - A warning is logged, and the handle is serialized as the default [`Handle`].
- `Error` - Serializing an ephemeral handle will cause serialization to return an error.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::reflect::HandleDeserializeProcessor

*Struct*

A [`ReflectDeserializerProcessor`] that manually deserializes [`Handle`] and [`UntypedHandle`],
and passes through for all other types.

[`Handle`]s cannot be deserialized normally since it contains lots of ephemeral information
(e.g., the [`AssetId`] of the asset being referenced). This processor deserializes the
identifying and stable parts of the handle (usually serialized by [`HandleSerializeProcessor`]),
and triggers the load of that handle.

Use [`HandleSerializeProcessor`] to serialize data for this processor.

**Generic Parameters:**
- 'a

**Fields:**
- `load_from_path: &'a  mut dyn LoadFromPath` - The loader to load asset paths and retrieve their handles.

**Trait Implementations:**

- **ReflectDeserializerProcessor**
  - `fn try_deserialize<'de, D>(self: & mut Self, registration: &bevy_reflect::TypeRegistration, registry: &TypeRegistry, deserializer: D) -> Result<Result<Box<dyn PartialReflect>, D>, <D as >::Error>`



## bevy_asset::reflect::HandleReference

*Enum*

The "stable" data of a handle that can be serialized and deserialized.

**Variants:**
- `Path(crate::AssetPath<'static>)` - The handle references an asset path that needs to be loaded.
- `Uuid(uuid::Uuid)` - The handle references a constant [`Uuid`].

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## bevy_asset::reflect::HandleSerializeProcessor

*Struct*

A [`ReflectSerializerProcessor`] that manually serializes [`Handle`] and [`UntypedHandle`], and
passes through for all other types.

[`Handle`]s cannot be serialized normally since it contains lots of ephemeral information (e.g.,
the [`AssetId`] of the asset being referenced). This processor serializes just the identifying
and stable parts of the handle. This can later be used to deserialize the handle.

Use [`HandleDeserializeProcessor`] to deserialize this data.

**Fields:**
- `ephemeral_handle_behavior: EphemeralHandleBehavior` - How ephemeral handles are dealt with.

**Trait Implementations:**

- **ReflectSerializerProcessor**
  - `fn try_serialize<S>(self: &Self, value: &dyn PartialReflect, registry: &TypeRegistry, serializer: S) -> Result<Result<<S as >::Ok, S>, <S as >::Error>`



## bevy_asset::reflect::LoadFromPath

*Trait*

A trait for loading an asset.

There are several ways to load an asset. This trait allows deserializing in many contexts
depending on how assets can be loaded. Note all these loads are deferred, and must have a
concrete type.

**Methods:**

- `load_from_path_erased`: Initiates the load for the given expected type ID, and the path.



## bevy_asset::reflect::ReflectAsset

*Struct*

Type data for the [`TypeRegistry`] used to operate on reflected [`Asset`]s.

This type provides similar methods to [`Assets<T>`] like [`get`](ReflectAsset::get),
[`add`](ReflectAsset::add) and [`remove`](ReflectAsset::remove), but can be used in situations where you don't know which asset type `T` you want
until runtime.

[`ReflectAsset`] can be obtained via [`TypeRegistration::data`](bevy_reflect::TypeRegistration::data) if the asset was registered using [`register_asset_reflect`](crate::AssetApp::register_asset_reflect).

**Methods:**

- `fn handle_type_id(self: &Self) -> TypeId` - The [`TypeId`] of the [`Handle<T>`] for this asset
- `fn assets_resource_type_id(self: &Self) -> TypeId` - The [`TypeId`] of the [`Assets<T>`] resource
- `fn get<'w, impl Into<UntypedAssetId>>(self: &Self, world: &'w World, asset_id: impl Trait) -> Option<&'w dyn Reflect>` - Equivalent of [`Assets::get`]
- `fn get_mut<'w, impl Into<UntypedAssetId>>(self: &Self, world: &'w  mut World, asset_id: impl Trait) -> Option<&'w  mut dyn Reflect>` - Equivalent of [`Assets::get_mut`]
- `fn get_unchecked_mut<'w, impl Into<UntypedAssetId>>(self: &Self, world: UnsafeWorldCell<'w>, asset_id: impl Trait) -> Option<&'w  mut dyn Reflect>` - Equivalent of [`Assets::get_mut`], but works with an [`UnsafeWorldCell`].
- `fn add(self: &Self, world: & mut World, value: &dyn PartialReflect) -> UntypedHandle` - Equivalent of [`Assets::add`]
- `fn insert<impl Into<UntypedAssetId>>(self: &Self, world: & mut World, asset_id: impl Trait, value: &dyn PartialReflect) -> Result<(), InvalidGenerationError>` - Equivalent of [`Assets::insert`]
- `fn remove<impl Into<UntypedAssetId>>(self: &Self, world: & mut World, asset_id: impl Trait) -> Option<Box<dyn Reflect>>` - Equivalent of [`Assets::remove`]
- `fn len(self: &Self, world: &World) -> usize` - Equivalent of [`Assets::len`]
- `fn is_empty(self: &Self, world: &World) -> bool` - Equivalent of [`Assets::is_empty`]
- `fn ids<'w>(self: &Self, world: &'w World) -> impl Trait` - Equivalent of [`Assets::ids`]

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_asset::reflect::ReflectHandle

*Struct*

Reflect type data struct relating a [`Handle<T>`] back to the `T` asset type.

Say you want to look up the asset values of a list of handles when you have access to their `&dyn Reflect` form.
Assets can be looked up in the world using [`ReflectAsset`], but how do you determine which [`ReflectAsset`] to use when
only looking at the handle? [`ReflectHandle`] is stored in the type registry on each `Handle<T>` type, so you can use [`ReflectHandle::asset_type_id`] to look up
the [`ReflectAsset`] type data on the corresponding `T` asset type:


```no_run
# use bevy_reflect::{TypeRegistry, prelude::*};
# use bevy_ecs::prelude::*;
use bevy_asset::{ReflectHandle, ReflectAsset};

# let world: &World = unimplemented!();
# let type_registry: TypeRegistry = unimplemented!();
let handles: Vec<&dyn Reflect> = unimplemented!();
for handle in handles {
    let reflect_handle = type_registry.get_type_data::<ReflectHandle>(handle.type_id()).unwrap();
    let reflect_asset = type_registry.get_type_data::<ReflectAsset>(reflect_handle.asset_type_id()).unwrap();

    let handle = reflect_handle.downcast_handle_untyped(handle.as_any()).unwrap();
    let value = reflect_asset.get(world, &handle).unwrap();
    println!("{value:?}");
}
```

**Methods:**

- `fn asset_type_id(self: &Self) -> TypeId` - The [`TypeId`] of the asset
- `fn downcast_handle_untyped(self: &Self, handle: &dyn Any) -> Option<UntypedHandle>` - A way to go from a [`Handle<T>`] in a `dyn Any` to a [`UntypedHandle`]
- `fn typed(self: &Self, handle: UntypedHandle) -> Box<dyn Reflect>` - A way to go from a [`UntypedHandle`] to a [`Handle<T>`] in a `Box<dyn Reflect>`.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`



## bevy_asset::reflect::TypedHandleReference

*Struct*

The "stable" data of a handle whose asset type information is stored internally.

**Fields:**
- `asset_type: alloc::borrow::Cow<'static, str>` - The type path of the asset type this handle references.
- `reference: HandleReference` - The reference for this handle.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



