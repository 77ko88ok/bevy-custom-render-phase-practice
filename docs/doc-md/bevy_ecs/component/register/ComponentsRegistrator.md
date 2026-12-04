**bevy_ecs > component > register > ComponentsRegistrator**

# Module: component::register::ComponentsRegistrator

## Contents

**Functions**

- [`apply_queued_registrations`](#apply_queued_registrations) - Applies every queued registration.
- [`register_component`](#register_component) - Registers a [`Component`] of type `T` with this instance.
- [`register_component_with_descriptor`](#register_component_with_descriptor) - Registers a component described by `descriptor`.
- [`register_non_send`](#register_non_send) - Registers a [non-send resource](crate::system::NonSend) of type `T` with this instance.

---

## bevy_ecs::component::register::ComponentsRegistrator::apply_queued_registrations

*Function*

Applies every queued registration.
This ensures that every valid [`ComponentId`] is registered,
enabling retrieving [`ComponentInfo`](super::ComponentInfo), etc.

```rust
fn apply_queued_registrations(self: & mut Self)
```



## bevy_ecs::component::register::ComponentsRegistrator::register_component

*Function*

Registers a [`Component`] of type `T` with this instance.
If a component of this type has already been registered, this will return
the ID of the pre-existing component.

# See also

* [`Components::component_id()`]
* [`ComponentsRegistrator::register_component_with_descriptor()`]

```rust
fn register_component<T>(self: & mut Self) -> ComponentId
```



## bevy_ecs::component::register::ComponentsRegistrator::register_component_with_descriptor

*Function*

Registers a component described by `descriptor`.

# Note

If this method is called multiple times with identical descriptors, a distinct [`ComponentId`]
will be created for each one.

This can also be used to register resources and non-send data.

# Warning

When registering a custom resource be sure to add [`crate::resource::IsResource`] as a required component,

# See also

* [`Components::component_id()`]
* [`ComponentsRegistrator::register_component()`]

```rust
fn register_component_with_descriptor(self: & mut Self, descriptor: ComponentDescriptor) -> ComponentId
```



## bevy_ecs::component::register::ComponentsRegistrator::register_non_send

*Function*

Registers a [non-send resource](crate::system::NonSend) of type `T` with this instance.
If a resource of this type has already been registered, this will return
the ID of the pre-existing resource.

```rust
fn register_non_send<T>(self: & mut Self) -> ComponentId
```



