**bevy_ecs > component > info > Components**

# Module: component::info::Components

## Contents

**Functions**

- [`any_queued`](#any_queued) - Returns `true` if there are any components registered with this instance. Otherwise, this returns `false`.
- [`component_id`](#component_id) - Returns the [`ComponentId`] of the given [`Component`] type `T`.
- [`get_id`](#get_id) - Type-erased equivalent of [`Components::component_id()`].
- [`get_valid_id`](#get_valid_id) - Type-erased equivalent of [`Components::valid_component_id()`].
- [`num_queued`](#num_queued) - Returns the number of components registered with this instance.
- [`valid_component_id`](#valid_component_id) - Returns the [`ComponentId`] of the given [`Component`] type `T` if it is fully registered.

---

## bevy_ecs::component::info::Components::any_queued

*Function*

Returns `true` if there are any components registered with this instance. Otherwise, this returns `false`.

```rust
fn any_queued(self: &Self) -> bool
```



## bevy_ecs::component::info::Components::component_id

*Function*

Returns the [`ComponentId`] of the given [`Component`] type `T`.

The returned `ComponentId` is specific to the `Components` instance
it was retrieved from and should not be used with another `Components`
instance.

Returns [`None`] if the `Component` type has not yet been initialized using
[`ComponentsRegistrator::register_component()`](super::ComponentsRegistrator::register_component) or
[`ComponentsQueuedRegistrator::queue_register_component()`](super::ComponentsQueuedRegistrator::queue_register_component).

```
use bevy_ecs::prelude::*;

let mut world = World::new();

#[derive(Component)]
struct ComponentA;

let component_a_id = world.register_component::<ComponentA>();

assert_eq!(component_a_id, world.components().component_id::<ComponentA>().unwrap())
```

# See also

* [`ComponentIdFor`](super::ComponentIdFor)
* [`Components::get_id()`]
* [`World::component_id()`](crate::world::World::component_id)

```rust
fn component_id<T>(self: &Self) -> Option<ComponentId>
```



## bevy_ecs::component::info::Components::get_id

*Function*

Type-erased equivalent of [`Components::component_id()`].

```rust
fn get_id(self: &Self, type_id: TypeId) -> Option<ComponentId>
```



## bevy_ecs::component::info::Components::get_valid_id

*Function*

Type-erased equivalent of [`Components::valid_component_id()`].

```rust
fn get_valid_id(self: &Self, type_id: TypeId) -> Option<ComponentId>
```



## bevy_ecs::component::info::Components::num_queued

*Function*

Returns the number of components registered with this instance.

```rust
fn num_queued(self: &Self) -> usize
```



## bevy_ecs::component::info::Components::valid_component_id

*Function*

Returns the [`ComponentId`] of the given [`Component`] type `T` if it is fully registered.
If you want to include queued registration, see [`Components::component_id()`].

```
use bevy_ecs::prelude::*;

let mut world = World::new();

#[derive(Component)]
struct ComponentA;

let component_a_id = world.register_component::<ComponentA>();

assert_eq!(component_a_id, world.components().valid_component_id::<ComponentA>().unwrap())
```

# See also

* [`Components::get_valid_id()`]
* [`World::component_id()`](crate::world::World::component_id)

```rust
fn valid_component_id<T>(self: &Self) -> Option<ComponentId>
```



