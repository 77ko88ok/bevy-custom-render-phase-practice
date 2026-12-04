**bevy_winit > winit_monitors**

# Module: winit_monitors

## Contents

**Structs**

- [`WinitMonitors`](#winitmonitors) - Stores [`winit`] monitors and their corresponding entities

---

## bevy_winit::winit_monitors::WinitMonitors

*Struct*

Stores [`winit`] monitors and their corresponding entities

# Known Issues

On some platforms, physically disconnecting a monitor might result in a
panic in [`winit`]'s loop. This will lead to a crash in the bevy app. See
[13669] for investigations and discussions.

[13669]: https://github.com/bevyengine/bevy/pull/13669

**Methods:**

- `fn nth(self: &Self, n: usize) -> Option<MonitorHandle>` - Gets the [`MonitorHandle`] at index `n`.
- `fn find_entity(self: &Self, entity: Entity) -> Option<MonitorHandle>` - Gets the [`MonitorHandle`] associated with a `Monitor` entity.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



