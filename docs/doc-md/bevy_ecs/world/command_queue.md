**bevy_ecs > world > command_queue**

# Module: world::command_queue

## Contents

**Structs**

- [`CommandQueue`](#commandqueue) - Densely and efficiently stores a queue of heterogenous types implementing [`Command`].

---

## bevy_ecs::world::command_queue::CommandQueue

*Struct*

Densely and efficiently stores a queue of heterogenous types implementing [`Command`].

**Methods:**

- `fn silent() -> Self` - Create a queue that does not warn when dropped.
- `fn push<C>(self: & mut Self, command: C)` - Push a [`Command`] onto the queue.
- `fn apply(self: & mut Self, world: & mut World)` - Execute the queued [`Command`]s in the world after applying any commands in the world's internal queue.
- `fn append(self: & mut Self, other: & mut CommandQueue)` - Take all commands from `other` and append them to `self`, leaving `other` empty
- `fn is_empty(self: &Self) -> bool` - Returns false if there are any commands in the queue
- `fn silence_drop_warning(self: & mut Self)` - Silences drop warning if commands are unapplied.

**Traits:** Send, Sync

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **SystemBuffer**
  - `fn apply(self: & mut Self, _system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(self: & mut Self, _system_meta: &SystemMeta, world: DeferredWorld)`



