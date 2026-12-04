**bevy_asset > assets**

# Module: assets

## Contents

**Structs**

- [`AssetIndex`](#assetindex) - A generational runtime-only identifier for a specific [`Asset`] stored in [`Assets`]. This is optimized for efficient runtime
- [`AssetMut`](#assetmut) - Unique mutable borrow of an asset.
- [`Assets`](#assets) - Stores [`Asset`] values identified by their [`AssetId`].
- [`AssetsMutIterator`](#assetsmutiterator) - A mutable iterator over [`Assets`].
- [`LoadedUntypedAsset`](#loadeduntypedasset) - A "loaded asset" containing the untyped handle for an asset stored in a given [`AssetPath`].

**Enums**

- [`InvalidGenerationError`](#invalidgenerationerror) - An error returned when an [`AssetIndex`] has an invalid generation.

---

## bevy_asset::assets::AssetIndex

*Struct*

A generational runtime-only identifier for a specific [`Asset`] stored in [`Assets`]. This is optimized for efficient runtime
usage and is not suitable for identifying assets across app runs.

**Methods:**

- `fn to_bits(self: Self) -> u64` - Convert the [`AssetIndex`] into an opaque blob of bits to transport it in circumstances where carrying a strongly typed index isn't possible.
- `fn from_bits(bits: u64) -> Self` - Convert an opaque `u64` acquired from [`AssetIndex::to_bits`] back into an [`AssetIndex`]. This should not be used with any inputs other than those

**Traits:** Copy, Eq

**Trait Implementations:**

- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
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
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## bevy_asset::assets::AssetMut

*Struct*

Unique mutable borrow of an asset.

[`AssetEvent::Modified`] events will be only triggered if an asset itself is mutably borrowed.

Just as an example, this allows checking if a material property has changed
before modifying it to avoid unnecessary material extraction down the pipeline.

**Generic Parameters:**
- 'a
- A

**Methods:**

- `fn into_inner(self: Self) -> &'a  mut A` - Marks with inner asset as modified and returns reference to it.
- `fn into_inner_untracked(self: Self) -> &'a  mut A` - Returns reference to the inner asset but doesn't mark it as modified.
- `fn bypass_change_detection(self: & mut Self) -> & mut A` - Manually bypasses change detection, allowing you to mutate the underlying value

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_asset::assets::Assets

*Struct*

Stores [`Asset`] values identified by their [`AssetId`].

Assets identified by [`AssetId::Index`] will be stored in a "dense" vec-like storage. This is more efficient, but it means that
the assets can only be identified at runtime. This is the default behavior.

Assets identified by [`AssetId::Uuid`] will be stored in a hashmap. This is less efficient, but it means that the assets can be referenced
at compile time.

This tracks (and queues) [`AssetEvent`] events whenever changes to the collection occur.
To check whether the asset used by a given component has changed (due to a change in the handle or the underlying asset)
use the [`AssetChanged`](crate::asset_changed::AssetChanged) query filter.

**Generic Parameters:**
- A

**Methods:**

- `fn get_handle_provider(self: &Self) -> AssetHandleProvider` - Retrieves an [`AssetHandleProvider`] capable of reserving new [`Handle`] values for assets that will be stored in this
- `fn reserve_handle(self: &Self) -> Handle<A>` - Reserves a new [`Handle`] for an asset that will be stored in this collection.
- `fn insert<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait, asset: A) -> Result<(), InvalidGenerationError>` - Inserts the given `asset`, identified by the given `id`. If an asset already exists for
- `fn get_or_insert_with<impl Into<AssetId<A>>, impl FnOnce() -> A>(self: & mut Self, id: impl Trait, insert_fn: impl Trait) -> Result<AssetMut<A>, InvalidGenerationError>` - Retrieves an [`Asset`] stored for the given `id` if it exists. If it does not exist, it will
- `fn contains<impl Into<AssetId<A>>>(self: &Self, id: impl Trait) -> bool` - Returns `true` if the `id` exists in this collection. Otherwise it returns `false`.
- `fn add<impl Into<A>>(self: & mut Self, asset: impl Trait) -> Handle<A>` - Adds the given `asset` and allocates a new strong [`Handle`] for it.
- `fn get_strong_handle(self: & mut Self, id: AssetId<A>) -> Option<Handle<A>>` - Upgrade an `AssetId` into a strong `Handle` that will prevent asset drop.
- `fn get<impl Into<AssetId<A>>>(self: &Self, id: impl Trait) -> Option<&A>` - Retrieves a reference to the [`Asset`] with the given `id`, if it exists.
- `fn get_mut<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait) -> Option<AssetMut<A>>` - Retrieves a mutable reference to the [`Asset`] with the given `id`, if it exists.
- `fn get_mut_untracked<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait) -> Option<& mut A>` - Retrieves a mutable reference to the [`Asset`] with the given `id`, if it exists.
- `fn remove<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait) -> Option<A>` - Removes (and returns) the [`Asset`] with the given `id`, if it exists.
- `fn remove_untracked<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait) -> Option<A>` - Removes (and returns) the [`Asset`] with the given `id`, if it exists. This skips emitting [`AssetEvent::Removed`].
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no assets in this collection.
- `fn len(self: &Self) -> usize` - Returns the number of assets currently stored in the collection.
- `fn ids(self: &Self) -> impl Trait` - Returns an iterator over the [`AssetId`] of every [`Asset`] stored in this collection.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the [`AssetId`] and [`Asset`] ref of every asset in this collection.
- `fn iter_mut(self: & mut Self) -> AssetsMutIterator<A>` - Returns an iterator over the [`AssetId`] and mutable [`Asset`] ref of every asset in this collection.
- `fn track_assets(assets: ResMut<Self>, asset_server: Res<AssetServer>)` - A system that synchronizes the state of assets in this collection with the [`AssetServer`]. This manages

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_asset::assets::AssetsMutIterator

*Struct*

A mutable iterator over [`Assets`].

**Generic Parameters:**
- 'a
- A

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## bevy_asset::assets::InvalidGenerationError

*Enum*

An error returned when an [`AssetIndex`] has an invalid generation.

**Variants:**
- `Occupied{ index: AssetIndex, current_generation: u32 }` - The generation of this [`AssetIndex`] does not match the current generation.
- `Removed{ index: AssetIndex }` - This index entry has been removed.

**Traits:** Eq, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_asset::assets::LoadedUntypedAsset

*Struct*

A "loaded asset" containing the untyped handle for an asset stored in a given [`AssetPath`].

[`AssetPath`]: crate::AssetPath

**Fields:**
- `handle: crate::UntypedHandle` - The handle to the loaded asset.

**Traits:** Asset

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`



