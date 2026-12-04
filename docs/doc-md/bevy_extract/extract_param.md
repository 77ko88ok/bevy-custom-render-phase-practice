**bevy_extract > extract_param**

# Module: extract_param

## Contents

**Structs**

- [`Extract`](#extract) - A helper for accessing [`MainWorld`] content using a system parameter.

---

## bevy_extract::extract_param::Extract

*Struct*

A helper for accessing [`MainWorld`] content using a system parameter.

A [`SystemParam`] adapter which applies the contained `SystemParam` to the [`World`]
contained in [`MainWorld`]. This parameter only works for systems run
during the [`ExtractSchedule`](crate::ExtractSchedule).

This requires that the contained [`SystemParam`] does not mutate the world, as it
uses a read-only reference to [`MainWorld`] internally.

## Context

[`ExtractSchedule`] is used to extract (move) data from the simulation world ([`MainWorld`]) to the
sub world.
This design is used to allow performing calculations related to a prior frame at the same
time as the next frame is simulated, which increases throughput (FPS).

[`Extract`] is used to get data from the main world during [`ExtractSchedule`].

## Examples

```
use bevy_ecs::prelude::*;
use bevy_extract::Extract;
use bevy_extract::sync_world::SubEntity;
use bevy_derive::AppLabel;
# #[derive(AppLabel, Debug, Hash, PartialEq, Eq, Clone, Default, Copy)]
# struct ExtractApp;
# #[derive(Component)]
// Do make sure to sync the cloud entities before extracting them.
# struct Cloud;
fn extract_clouds(mut commands: Commands, clouds: Extract<Query<SubEntity<ExtractApp>, With<Cloud>>>) {
    for cloud in &clouds {
        commands.entity(cloud).insert(Cloud);
    }
}
```

[`ExtractSchedule`]: crate::ExtractSchedule

**Generic Parameters:**
- 'w
- 's
- P

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`



