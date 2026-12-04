**bevy_ecs > component > register**

# Module: component::register

## Contents

**Structs**

- [`ComponentIds`](#componentids) - Generates [`ComponentId`]s.
- [`ComponentsQueuedRegistrator`](#componentsqueuedregistrator) - A type that enables queuing registration in [`Components`].
- [`ComponentsRegistrator`](#componentsregistrator) - A [`Components`] wrapper that enables additional features, like registration.
- [`QueuedComponents`](#queuedcomponents) - Allows queuing components to be registered.

---

## bevy_ecs::component::register::ComponentIds

*Struct*

Generates [`ComponentId`]s.

**Methods:**

- `fn peek(self: &Self) -> ComponentId` - Peeks the next [`ComponentId`] to be generated without generating it.
- `fn next(self: &Self) -> ComponentId` - Generates and returns the next [`ComponentId`].
- `fn peek_mut(self: & mut Self) -> ComponentId` - Peeks the next [`ComponentId`] to be generated without generating it.
- `fn next_mut(self: & mut Self) -> ComponentId` - Generates and returns the next [`ComponentId`].
- `fn len(self: &Self) -> usize` - Returns the number of [`ComponentId`]s generated.
- `fn is_empty(self: &Self) -> bool` - Returns true if and only if no ids have been generated.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::component::register::ComponentsQueuedRegistrator

*Struct*

A type that enables queuing registration in [`Components`].

# Note

These queued registrations return [`ComponentId`]s.
These ids are not yet valid, but they will become valid
when either [`ComponentsRegistrator::apply_queued_registrations`] is called or the same registration is made directly.
In either case, the returned [`ComponentId`]s will be correct, but they are not correct yet.

Generally, that means these [`ComponentId`]s can be safely used for read-only purposes.
Modifying the contents of the world through these [`ComponentId`]s directly without waiting for them to be fully registered
and without then confirming that they have been fully registered is not supported.
Hence, extra care is needed with these [`ComponentId`]s to ensure all safety rules are followed.

As a rule of thumb, if you have mutable access to [`ComponentsRegistrator`], prefer to use that instead.
Use this only if you need to know the id of a component but do not need to modify the contents of the world based on that id.

**Generic Parameters:**
- 'w

**Methods:**

- `fn new(components: &'w Components, ids: &'w ComponentIds) -> Self` - Constructs a new [`ComponentsQueuedRegistrator`].
- `fn queue_register_component<T>(self: &Self) -> ComponentId` - This is a queued version of [`ComponentsRegistrator::register_component`].
- `fn queue_register_component_with_descriptor(self: &Self, descriptor: ComponentDescriptor) -> ComponentId` - This is a queued version of [`ComponentsRegistrator::register_component_with_descriptor`].
- `fn queue_register_non_send<T>(self: &Self) -> ComponentId` - This is a queued version of [`ComponentsRegistrator::register_non_send`].

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::component::register::ComponentsRegistrator

*Struct*

A [`Components`] wrapper that enables additional features, like registration.

**Generic Parameters:**
- 'w

**Methods:**

- `fn new(components: &'w  mut Components, ids: &'w  mut ComponentIds) -> Self` - Constructs a new [`ComponentsRegistrator`].
- `fn as_queued(self: &Self) -> ComponentsQueuedRegistrator` - Converts this [`ComponentsRegistrator`] into a [`ComponentsQueuedRegistrator`].
- `fn apply_queued_registrations(self: & mut Self)` - Applies every queued registration.
- `fn register_component<T>(self: & mut Self) -> ComponentId` - Registers a [`Component`] of type `T` with this instance.
- `fn register_component_with_descriptor(self: & mut Self, descriptor: ComponentDescriptor) -> ComponentId` - Registers a component described by `descriptor`.
- `fn register_non_send<T>(self: & mut Self) -> ComponentId` - Registers a [non-send resource](crate::system::NonSend) of type `T` with this instance.
- `fn any_queued_mut(self: & mut Self) -> bool` - Equivalent of `Components::any_queued_mut`
- `fn num_queued_mut(self: & mut Self) -> usize` - Equivalent of `Components::any_queued_mut`

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::component::register::QueuedComponents

*Struct*

Allows queuing components to be registered.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



