**bevy_ecs > resource**

# Module: resource

## Contents

**Structs**

- [`IsResource`](#isresource) - A marker component for entities that have a Resource component.
- [`ResourceEntities`](#resourceentities) - A cache that links each `ComponentId` from a resource to the corresponding entity.

**Traits**

- [`Resource`](#resource) - A type that can be inserted into a [`World`] as a singleton.

---

## bevy_ecs::resource::IsResource

*Struct*

A marker component for entities that have a Resource component.

**Tuple Struct**: `()`

**Methods:**

- `fn new(component_id: ComponentId) -> Self` - Creates a new instance with the given `component_id`
- `fn resource_component_id(self: &Self) -> ComponentId` - The [`ComponentId`] of the resource component (the _actual_ resource value component, not the [`IsResource`] component).

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn on_insert() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn on_discard() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn on_despawn() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`



## bevy_ecs::resource::Resource

*Trait*

A type that can be inserted into a [`World`] as a singleton.

You can access resource data in systems using the [`Res`] and [`ResMut`] system parameters

Only one resource of each type can be stored in a [`World`] at any given time.

# Examples

```
# let mut world = World::default();
# let mut schedule = Schedule::default();
# use bevy_ecs::prelude::*;
#[derive(Resource)]
struct MyResource { value: u32 }

world.insert_resource(MyResource { value: 42 });

fn read_resource_system(resource: Res<MyResource>) {
    assert_eq!(resource.value, 42);
}

fn write_resource_system(mut resource: ResMut<MyResource>) {
    assert_eq!(resource.value, 42);
    resource.value = 0;
    assert_eq!(resource.value, 0);
}
# schedule.add_systems((read_resource_system, write_resource_system).chain());
# schedule.run(&mut world);
```

# `!Sync` Resources
A `!Sync` type cannot implement `Resource`. However, it is possible to wrap a `Send` but not `Sync`
type in [`SyncCell`] or the currently unstable [`Exclusive`] to make it `Sync`. This forces only
having mutable access (`&mut T` only, never `&T`), but makes it safe to reference across multiple
threads.

This will fail to compile since `RefCell` is `!Sync`.
```compile_fail
# use std::cell::RefCell;
# use bevy_ecs::resource::Resource;

#[derive(Resource)]
struct NotSync {
   counter: RefCell<usize>,
}
```

This will compile since the `RefCell` is wrapped with `SyncCell`.
```
# use std::cell::RefCell;
# use bevy_ecs::resource::Resource;
use bevy_platform::cell::SyncCell;

#[derive(Resource)]
struct ActuallySync {
   counter: SyncCell<RefCell<usize>>,
}
```

[`Exclusive`]: https://doc.rust-lang.org/nightly/std/sync/struct.Exclusive.html
[`World`]: crate::world::World
[`Res`]: crate::system::Res
[`ResMut`]: crate::system::ResMut
[`SyncCell`]: bevy_platform::cell::SyncCell



## bevy_ecs::resource::ResourceEntities

*Struct*

A cache that links each `ComponentId` from a resource to the corresponding entity.

**Tuple Struct**: `()`

**Methods:**

- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all registered resource components and their corresponding entity.
- `fn get(self: &Self, id: ComponentId) -> Option<Entity>` - Returns the entity for the given resource component, or `None` if there is no entity.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



