**bevy_ecs > message > message_registry**

# Module: message::message_registry

## Contents

**Structs**

- [`MessageRegistry`](#messageregistry) - A registry of all of the [`Messages`] in the [`World`], used by [`message_update_system`](crate::message::message_update_system)

**Enums**

- [`ShouldUpdateMessages`](#shouldupdatemessages) - Controls whether or not the messages in an [`MessageRegistry`] should be updated.

---

## bevy_ecs::message::message_registry::MessageRegistry

*Struct*

A registry of all of the [`Messages`] in the [`World`], used by [`message_update_system`](crate::message::message_update_system)
to update all of the messages.

**Fields:**
- `should_update: ShouldUpdateMessages` - Should the messages be updated?

**Methods:**

- `fn register_message<T>(world: & mut World)` - Registers a message type to be updated in a given [`World`]
- `fn run_updates(self: & mut Self, world: & mut World, last_change_tick: Tick)` - Updates all of the registered messages in the World.
- `fn deregister_messages<T>(world: & mut World)` - Removes a message from the world and its associated [`MessageRegistry`].

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ecs::message::message_registry::ShouldUpdateMessages

*Enum*

Controls whether or not the messages in an [`MessageRegistry`] should be updated.

**Variants:**
- `Always` - Without any fixed timestep, messages should always be updated each frame.
- `Waiting` - We need to wait until at least one pass of the fixed update schedules to update the messages.
- `Ready` - At least one pass of the fixed update schedules has occurred, and the messages are ready to be updated.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



