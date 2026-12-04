**bevy_ecs > component > info**

# Module: component::info

## Contents

**Structs**

- [`ComponentDescriptor`](#componentdescriptor) - A value describing a component or resource, which may or may not correspond to a Rust type.
- [`ComponentId`](#componentid) - A value which uniquely identifies the type of a [`Component`] or [`Resource`](crate::resource::Resource) within a
- [`ComponentInfo`](#componentinfo) - Stores metadata for a type of component or resource stored in a specific [`World`](crate::world::World).
- [`Components`](#components) - Stores metadata associated with each kind of [`Component`] in a given [`World`](crate::world::World).

---

## bevy_ecs::component::info::ComponentDescriptor

*Struct*

A value describing a component or resource, which may or may not correspond to a Rust type.

**Methods:**

- `fn new<T>() -> Self` - Create a new `ComponentDescriptor` for the type `T`.
- `fn new_with_layout<impl Into<Cow<'static, str>>>(name: impl Trait, storage_type: StorageType, layout: Layout, drop: Option<fn(...)>, mutable: bool, summary_tick: bool, clone_behavior: ComponentCloneBehavior, relationship_accessor: Option<RelationshipAccessorInitializer>) -> Self` - Create a new `ComponentDescriptor`.
- `fn storage_type(self: &Self) -> StorageType` - Returns a value indicating the storage strategy for the current component.
- `fn type_id(self: &Self) -> Option<TypeId>` - Returns the [`TypeId`] of the underlying component type.
- `fn name(self: &Self) -> DebugName` - Returns the name of the current component.
- `fn mutable(self: &Self) -> bool` - Returns whether this component is mutable.
- `fn summary_tick(self: &Self) -> bool` - Returns whether this component tracks a summary tick.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::component::info::ComponentId

*Struct*

A value which uniquely identifies the type of a [`Component`] or [`Resource`](crate::resource::Resource) within a
[`World`](crate::world::World).

Each time a new `Component` type is registered within a `World` using
e.g. [`World::register_component`](crate::world::World::register_component) or
[`World::register_component_with_descriptor`](crate::world::World::register_component_with_descriptor)
or a Resource with e.g. [`World::init_resource`](crate::world::World::init_resource),
a corresponding `ComponentId` is created to track it.

While the distinction between `ComponentId` and [`TypeId`] may seem superficial, breaking them
into two separate but related concepts allows components to exist outside of Rust's type system.
Each Rust type registered as a `Component` will have a corresponding `ComponentId`, but additional
`ComponentId`s may exist in a `World` to track components which cannot be
represented as Rust types for scripting or other advanced use-cases.

A `ComponentId` is tightly coupled to its parent `World`. Attempting to use a `ComponentId` from
one `World` to access the metadata of a `Component` in a different `World` is undefined behavior
and must not be attempted.

Given a type `T` which implements [`Component`] (including [`Resource`](crate::resource::Resource)), the `ComponentId` for `T` can be retrieved
from a `World` using [`World::component_id()`](crate::world::World::component_id) or via [`Components::component_id()`].

**Tuple Struct**: `()`

**Methods:**

- `fn new(index: usize) -> ComponentId` - Creates a new [`ComponentId`].
- `fn index(self: Self) -> usize` - Returns the index of the current component.

**Traits:** Copy, Eq

**Trait Implementations:**

- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **DynamicComponentFetch**
  - `fn fetch_ref(self: Self, cell: UnsafeEntityCell) -> Result<<Self as >::Ref, EntityComponentError>`
  - `fn fetch_mut(self: Self, cell: UnsafeEntityCell) -> Result<<Self as >::Mut, EntityComponentError>`
  - `fn fetch_mut_assume_mutable(self: Self, cell: UnsafeEntityCell) -> Result<<Self as >::Mut, EntityComponentError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **SparseSetIndex**
  - `fn sparse_set_index(self: &Self) -> usize`
  - `fn get_sparse_set_index(value: usize) -> Self`
- **From**
  - `fn from(to_component_id: ComponentIdFor<T>) -> ComponentId`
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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_ecs::component::info::ComponentInfo

*Struct*

Stores metadata for a type of component or resource stored in a specific [`World`](crate::world::World).

**Methods:**

- `fn name(self: &Self) -> DebugName` - Returns the name of the current component.
- `fn mutable(self: &Self) -> bool` - Returns `true` if the current component is mutable.
- `fn summary_tick(self: &Self) -> bool` - Returns `true` if this component tracks a summary tick.
- `fn clone_behavior(self: &Self) -> &ComponentCloneBehavior` - Returns [`ComponentCloneBehavior`] of the current component.
- `fn type_id(self: &Self) -> Option<TypeId>` - Returns the [`TypeId`] of the underlying component type.
- `fn layout(self: &Self) -> Layout` - Returns the layout used to store values of this component in memory.
- `fn drop(self: &Self) -> Option<fn(...)>` - Get the function which should be called to clean up values of
- `fn storage_type(self: &Self) -> StorageType` - Returns a value indicating the storage strategy for the current component.
- `fn is_send_and_sync(self: &Self) -> bool` - Returns `true` if the underlying component type can be freely shared between threads.
- `fn hooks(self: &Self) -> &ComponentHooks` - Provides a reference to the collection of hooks associated with this [`Component`]
- `fn required_components(self: &Self) -> &RequiredComponents` - Retrieves the [`RequiredComponents`] collection, which contains all required components (and their constructors)
- `fn relationship_accessor(self: &Self) -> Option<&RelationshipAccessor>` - Returns [`RelationshipAccessor`] for this component if it is a [`Relationship`](crate::relationship::Relationship) or [`RelationshipTarget`](crate::relationship::RelationshipTarget).

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::component::info::Components

*Struct*

Stores metadata associated with each kind of [`Component`] in a given [`World`](crate::world::World).

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of components registered or queued with this instance.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no components registered or queued with this instance. Otherwise, this returns `false`.
- `fn num_queued(self: &Self) -> usize` - Returns the number of components registered with this instance.
- `fn any_queued(self: &Self) -> bool` - Returns `true` if there are any components registered with this instance. Otherwise, this returns `false`.
- `fn num_queued_mut(self: & mut Self) -> usize` - A faster version of [`Self::num_queued`].
- `fn any_queued_mut(self: & mut Self) -> bool` - A faster version of [`Self::any_queued`].
- `fn num_registered(self: &Self) -> usize` - Returns the number of components registered with this instance.
- `fn any_registered(self: &Self) -> bool` - Returns `true` if there are any components registered with this instance. Otherwise, this returns `false`.
- `fn get_info(self: &Self, id: ComponentId) -> Option<&ComponentInfo>` - Gets the metadata associated with the given component, if it is registered.
- `fn get_descriptor<'a>(self: &'a Self, id: ComponentId) -> Option<Cow<'a, ComponentDescriptor>>` - Gets the [`ComponentDescriptor`] of the component with this [`ComponentId`] if it is present.
- `fn get_name<'a>(self: &'a Self, id: ComponentId) -> Option<DebugName>` - Gets the name of the component with this [`ComponentId`] if it is present.
- `fn get_info_unchecked(self: &Self, id: ComponentId) -> &ComponentInfo` - Gets the metadata associated with the given component.
- `fn is_id_valid(self: &Self, id: ComponentId) -> bool` - Returns true if the [`ComponentId`] is fully registered and valid.
- `fn get_valid_id(self: &Self, type_id: TypeId) -> Option<ComponentId>` - Type-erased equivalent of [`Components::valid_component_id()`].
- `fn valid_component_id<T>(self: &Self) -> Option<ComponentId>` - Returns the [`ComponentId`] of the given [`Component`] type `T` if it is fully registered.
- `fn get_id(self: &Self, type_id: TypeId) -> Option<ComponentId>` - Type-erased equivalent of [`Components::component_id()`].
- `fn component_id<T>(self: &Self) -> Option<ComponentId>` - Returns the [`ComponentId`] of the given [`Component`] type `T`.
- `fn iter_registered(self: &Self) -> impl Trait` - Gets an iterator over all components fully registered with this instance.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



