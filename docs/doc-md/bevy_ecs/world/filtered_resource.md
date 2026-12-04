**bevy_ecs > world > filtered_resource**

# Module: world::filtered_resource

## Contents

**Structs**

- [`FilteredResources`](#filteredresources) - Provides read-only access to a set of [`Resource`]s defined by the contained [`Access`].
- [`FilteredResourcesBuilder`](#filteredresourcesbuilder) - Builder struct to define the access for a [`FilteredResources`].
- [`FilteredResourcesMut`](#filteredresourcesmut) - Provides mutable access to a set of [`Resource`]s defined by the contained [`Access`].
- [`FilteredResourcesMutBuilder`](#filteredresourcesmutbuilder) - Builder struct to define the access for a [`FilteredResourcesMut`].

---

## bevy_ecs::world::filtered_resource::FilteredResources

*Struct*

Provides read-only access to a set of [`Resource`]s defined by the contained [`Access`].

Use [`FilteredResourcesMut`] if you need mutable access to some resources.

To be useful as a [`SystemParam`](crate::system::SystemParam),
this must be configured using a [`FilteredResourcesParamBuilder`](crate::system::FilteredResourcesParamBuilder)
to build the system using a [`SystemParamBuilder`](crate::prelude::SystemParamBuilder).

# Examples

```
# use bevy_ecs::{prelude::*, system::*};
#
# #[derive(Default, Resource)]
# struct A;
#
# #[derive(Default, Resource)]
# struct B;
#
# #[derive(Default, Resource)]
# struct C;
#
# let mut world = World::new();
// Use `FilteredResourcesParamBuilder` to declare access to resources.
let system = (FilteredResourcesParamBuilder::new(|builder| {
    builder.add_read::<B>().add_read::<C>();
}),)
    .build_state(&mut world)
    .build_system(resource_system);

world.init_resource::<A>();
world.init_resource::<C>();

fn resource_system(res: FilteredResources) {
    // The resource exists, but we have no access, so we can't read it.
    assert!(res.get::<A>().is_err());
    // The resource doesn't exist, so we can't read it.
    assert!(res.get::<B>().is_err());
    // The resource exists and we have access, so we can read it.
    let c = res.get::<C>().unwrap();
    // The type parameter can be left out if it can be determined from use.
    let c: Ref<C> = res.get().unwrap();
}
#
# world.run_system_once(system);
```

This can be used alongside ordinary [`Res`](crate::system::Res) and [`ResMut`](crate::system::ResMut) parameters if they do not conflict.

```
# use bevy_ecs::{prelude::*, system::*};
#
# #[derive(Default, Resource)]
# struct A;
#
# #[derive(Default, Resource)]
# struct B;
#
# let mut world = World::new();
# world.init_resource::<A>();
# world.init_resource::<B>();
#
let system = (
    FilteredResourcesParamBuilder::new(|builder| {
        builder.add_read::<A>();
    }),
    ParamBuilder,
    ParamBuilder,
)
    .build_state(&mut world)
    .build_system(resource_system);

// Read access to A does not conflict with read access to A or write access to B.
fn resource_system(filtered: FilteredResources, res_a: Res<A>, res_mut_b: ResMut<B>) {
    let res_a_2: Ref<A> = filtered.get::<A>().unwrap();
}
#
# world.run_system_once(system);
```

But it will conflict if it tries to read the same resource that another parameter writes.

```should_panic
# use bevy_ecs::{prelude::*, system::*};
#
# #[derive(Default, Resource)]
# struct A;
#
# let mut world = World::new();
# world.init_resource::<A>();
#
let system = (
    FilteredResourcesParamBuilder::new(|builder| {
        builder.add_read::<A>();
    }),
    ParamBuilder,
)
    .build_state(&mut world)
    .build_system(invalid_resource_system);

// Read access to A conflicts with write access to A.
fn invalid_resource_system(filtered: FilteredResources, res_mut_a: ResMut<A>) { }
#
# world.run_system_once(system);
```

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn access(self: &Self) -> &Access` - Returns a reference to the underlying [`Access`].
- `fn has_read<R>(self: &Self) -> bool` - Returns `true` if the `FilteredResources` has access to the given resource.
- `fn get<R>(self: &Self) -> Result<Ref<'w, R>, ResourceFetchError>` - Gets a reference to the resource of the given type if it exists and the `FilteredResources` has access to it.
- `fn get_by_id(self: &Self, component_id: ComponentId) -> Result<Ptr<'w>, ResourceFetchError>` - Gets a pointer to the resource with the given [`ComponentId`] if it exists and the `FilteredResources` has access to it.

**Traits:** Copy, ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(access: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'world, 'state>(state: &'state  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'world>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **From**
  - `fn from(value: &'w World) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(resources: FilteredResourcesMut<'w, 's>) -> Self`
- **From**
  - `fn from(value: &'w  mut World) -> Self`
- **From**
  - `fn from(resources: &'w FilteredResourcesMut<'s>) -> Self`



## bevy_ecs::world::filtered_resource::FilteredResourcesBuilder

*Struct*

Builder struct to define the access for a [`FilteredResources`].

This is passed to a callback in [`FilteredResourcesParamBuilder`](crate::system::FilteredResourcesParamBuilder).

**Generic Parameters:**
- 'w

**Methods:**

- `fn new(world: &'w  mut World) -> Self` - Creates a new builder with no access.
- `fn access(self: &Self) -> &Access` - Returns a reference to the underlying [`Access`].
- `fn add_read_all(self: & mut Self) -> & mut Self` - Add accesses required to read all resources.
- `fn add_read<R>(self: & mut Self) -> & mut Self` - Add accesses required to read the resource of the given type.
- `fn add_read_by_id(self: & mut Self, component_id: ComponentId) -> & mut Self` - Add accesses required to read the resource with the given [`ComponentId`].
- `fn build(self: Self) -> Access` - Create an [`Access`] that represents the accesses of the builder.



## bevy_ecs::world::filtered_resource::FilteredResourcesMut

*Struct*

Provides mutable access to a set of [`Resource`]s defined by the contained [`Access`].

Use [`FilteredResources`] if you only need read-only access to resources.

To be useful as a [`SystemParam`](crate::system::SystemParam),
this must be configured using a [`FilteredResourcesMutParamBuilder`](crate::system::FilteredResourcesMutParamBuilder)
to build the system using a [`SystemParamBuilder`](crate::prelude::SystemParamBuilder).

# Examples

```
# use bevy_ecs::{prelude::*, system::*};
#
# #[derive(Default, Resource)]
# struct A;
#
# #[derive(Default, Resource)]
# struct B;
#
# #[derive(Default, Resource)]
# struct C;
#
# #[derive(Default, Resource)]
# struct D;
#
# let mut world = World::new();
// Use `FilteredResourcesMutParamBuilder` to declare access to resources.
let system = (FilteredResourcesMutParamBuilder::new(|builder| {
    builder.add_write::<B>().add_read::<C>().add_write::<D>();
}),)
    .build_state(&mut world)
    .build_system(resource_system);

world.init_resource::<A>();
world.init_resource::<C>();
world.init_resource::<D>();

fn resource_system(mut res: FilteredResourcesMut) {
    // The resource exists, but we have no access, so we can't read it or write it.
    assert!(res.get::<A>().is_err());
    assert!(res.get_mut::<A>().is_err());
    // The resource doesn't exist, so we can't read it or write it.
    assert!(res.get::<B>().is_err());
    assert!(res.get_mut::<B>().is_err());
    // The resource exists and we have read access, so we can read it but not write it.
    let c = res.get::<C>().unwrap();
    assert!(res.get_mut::<C>().is_err());
    // The resource exists and we have write access, so we can read it or write it.
    let d = res.get::<D>().unwrap();
    let d = res.get_mut::<D>().unwrap();
    // The type parameter can be left out if it can be determined from use.
    let c: Ref<C> = res.get().unwrap();
}
#
# world.run_system_once(system);
```

This can be used alongside ordinary [`Res`](crate::system::ResMut) and [`ResMut`](crate::system::ResMut) parameters if they do not conflict.

```
# use bevy_ecs::{prelude::*, system::*};
#
# #[derive(Default, Resource)]
# struct A;
#
# #[derive(Default, Resource)]
# struct B;
#
# #[derive(Default, Resource)]
# struct C;
#
# let mut world = World::new();
# world.init_resource::<A>();
# world.init_resource::<B>();
# world.init_resource::<C>();
#
let system = (
    FilteredResourcesMutParamBuilder::new(|builder| {
        builder.add_read::<A>().add_write::<B>();
    }),
    ParamBuilder,
    ParamBuilder,
)
    .build_state(&mut world)
    .build_system(resource_system);

// Read access to A does not conflict with read access to A or write access to C.
// Write access to B does not conflict with access to A or C.
fn resource_system(mut filtered: FilteredResourcesMut, res_a: Res<A>, res_mut_c: ResMut<C>) {
    let res_a_2: Ref<A> = filtered.get::<A>().unwrap();
    let res_mut_b: Mut<B> = filtered.get_mut::<B>().unwrap();
}
#
# world.run_system_once(system);
```

But it will conflict if it tries to read the same resource that another parameter writes,
or write the same resource that another parameter reads.

```should_panic
# use bevy_ecs::{prelude::*, system::*};
#
# #[derive(Default, Resource)]
# struct A;
#
# let mut world = World::new();
# world.init_resource::<A>();
#
let system = (
    FilteredResourcesMutParamBuilder::new(|builder| {
        builder.add_write::<A>();
    }),
    ParamBuilder,
)
    .build_state(&mut world)
    .build_system(invalid_resource_system);

// Read access to A conflicts with write access to A.
fn invalid_resource_system(filtered: FilteredResourcesMut, res_a: Res<A>) { }
#
# world.run_system_once(system);
```

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn as_readonly(self: &Self) -> FilteredResources<'s>` - Gets read-only access to all of the resources this `FilteredResourcesMut` can access.
- `fn reborrow(self: & mut Self) -> FilteredResourcesMut<'s>` - Returns a new instance with a shorter lifetime.
- `fn access(self: &Self) -> &Access` - Returns a reference to the underlying [`Access`].
- `fn has_read<R>(self: &Self) -> bool` - Returns `true` if the `FilteredResources` has read access to the given resource.
- `fn has_write<R>(self: &Self) -> bool` - Returns `true` if the `FilteredResources` has write access to the given resource.
- `fn get<R>(self: &Self) -> Result<Ref<R>, ResourceFetchError>` - Gets a reference to the resource of the given type if it exists and the `FilteredResources` has access to it.
- `fn get_by_id(self: &Self, component_id: ComponentId) -> Result<Ptr, ResourceFetchError>` - Gets a pointer to the resource with the given [`ComponentId`] if it exists and the `FilteredResources` has access to it.
- `fn get_mut<R>(self: & mut Self) -> Result<Mut<R>, ResourceFetchError>` - Gets a mutable reference to the resource of the given type if it exists and the `FilteredResources` has access to it.
- `fn get_mut_by_id(self: & mut Self, component_id: ComponentId) -> Result<MutUntyped, ResourceFetchError>` - Gets a mutable pointer to the resource with the given [`ComponentId`] if it exists and the `FilteredResources` has access to it.
- `fn into_mut<R>(self: Self) -> Result<Mut<'w, R>, ResourceFetchError>` - Consumes self and gets mutable access to resource of the given type with the world `'w` lifetime if it exists and the `FilteredResources` has access to it.
- `fn into_mut_by_id(self: Self, component_id: ComponentId) -> Result<MutUntyped<'w>, ResourceFetchError>` - Consumes self and gets mutable access to resource with the given [`ComponentId`] with the world `'w` lifetime if it exists and the `FilteredResources` has access to it.

**Trait Implementations:**

- **From**
  - `fn from(value: &'w  mut World) -> Self`
- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(access: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'world, 'state>(state: &'state  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'world>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`



## bevy_ecs::world::filtered_resource::FilteredResourcesMutBuilder

*Struct*

Builder struct to define the access for a [`FilteredResourcesMut`].

This is passed to a callback in [`FilteredResourcesMutParamBuilder`](crate::system::FilteredResourcesMutParamBuilder).

**Generic Parameters:**
- 'w

**Methods:**

- `fn new(world: &'w  mut World) -> Self` - Creates a new builder with no access.
- `fn access(self: &Self) -> &Access` - Returns a reference to the underlying [`Access`].
- `fn add_read_all(self: & mut Self) -> & mut Self` - Add accesses required to read all resources.
- `fn add_read<R>(self: & mut Self) -> & mut Self` - Add accesses required to read the resource of the given type.
- `fn add_read_by_id(self: & mut Self, component_id: ComponentId) -> & mut Self` - Add accesses required to read the resource with the given [`ComponentId`].
- `fn add_write_all(self: & mut Self) -> & mut Self` - Add accesses required to get mutable access to all resources.
- `fn add_write<R>(self: & mut Self) -> & mut Self` - Add accesses required to get mutable access to the resource of the given type.
- `fn add_write_by_id(self: & mut Self, component_id: ComponentId) -> & mut Self` - Add accesses required to get mutable access to the resource with the given [`ComponentId`].
- `fn build(self: Self) -> Access` - Create an [`Access`] that represents the accesses of the builder.



