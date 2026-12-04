**bevy_ecs > system > commands > parallel_scope**

# Module: system::commands::parallel_scope

## Contents

**Structs**

- [`ParallelCommands`](#parallelcommands) - An alternative to [`Commands`] that can be used in parallel contexts, such as those

---

## bevy_ecs::system::commands::parallel_scope::ParallelCommands

*Struct*

An alternative to [`Commands`] that can be used in parallel contexts, such as those
in [`Query::par_iter`](crate::system::Query::par_iter).

For cases where multiple non-computation-heavy (lightweight) bundles of the same
[`Bundle`](crate::prelude::Bundle) type need to be spawned, consider using
[`Commands::spawn_batch`] for better performance.

# Note

Because command application order will depend on how many threads are ran,
non-commutative commands may result in non-deterministic results.

# Example

```
# use bevy_ecs::prelude::*;
# use bevy_tasks::ComputeTaskPool;
#
# #[derive(Component)]
# struct Velocity;
# impl Velocity { fn magnitude(&self) -> f32 { 42.0 } }
fn parallel_command_system(
    mut query: Query<(Entity, &Velocity)>,
    par_commands: ParallelCommands
) {
    query.par_iter().for_each(|(entity, velocity)| {
        if velocity.magnitude() > 10.0 {
            par_commands.command_scope(|mut commands| {
                commands.entity(entity).despawn();
            });
        }
    });
}
# bevy_ecs::system::assert_is_system(parallel_command_system);
```

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn command_scope<R, impl FnOnce(Commands) -> R>(self: &Self, f: impl Trait) -> R` - Temporarily provides access to the [`Commands`] for the current thread.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



