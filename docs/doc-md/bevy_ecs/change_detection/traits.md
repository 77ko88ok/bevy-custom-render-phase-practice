**bevy_ecs > change_detection > traits**

# Module: change_detection::traits

## Contents

**Traits**

- [`DetectChanges`](#detectchanges) - Types that can read change detection information.
- [`DetectChangesMut`](#detectchangesmut) - Types that implement reliable change detection.

---

## bevy_ecs::change_detection::traits::DetectChanges

*Trait*

Types that can read change detection information.
This change detection is controlled by [`DetectChangesMut`] types such as [`ResMut`].

## Example
Using types that implement [`DetectChanges`], such as [`Res`], provide
a way to query if a value has been mutated in another system.

```
use bevy_ecs::prelude::*;

#[derive(Resource)]
struct MyResource(u32);

fn my_system(mut resource: Res<MyResource>) {
    if resource.is_changed() {
        println!("My component was mutated!");
    }
}
```

[`Res`]: crate::change_detection::params::Res
[`ResMut`]: crate::change_detection::params::ResMut

**Methods:**

- `is_added`: Returns `true` if this value was added after the system last ran.
- `is_changed`: Returns `true` if this value was added or mutably dereferenced
- `is_added_after`: Returns `true` if this value was added after the `other` tick.
- `is_changed_after`: Returns `true` if this value was added or mutably dereferenced
- `last_changed`: Returns the change tick recording the time this data was most recently changed.
- `added`: Returns the change tick recording the time this data was added.
- `this_run`: Returns the change tick of the current run of this system.
- `last_run`: Returns the change tick of the last run of this system.
- `changed_by`: The location that last caused this to change.



## bevy_ecs::change_detection::traits::DetectChangesMut

*Trait*

Types that implement reliable change detection.

## Example
Using types that implement [`DetectChangesMut`], such as [`ResMut`], provide
a way to query if a value has been mutated in another system.
Normally change detection is triggered by either [`DerefMut`] or [`AsMut`], however
it can be manually triggered via [`set_changed`](DetectChangesMut::set_changed).

To ensure that changes are only triggered when the value actually differs,
check if the value would change before assignment, such as by checking that `new != old`.
You must be *sure* that you are not mutably dereferencing in this process.

[`set_if_neq`](DetectChangesMut::set_if_neq) is a helper
method for this common functionality.

```
use bevy_ecs::prelude::*;

#[derive(Resource)]
struct MyResource(u32);

fn my_system(mut resource: ResMut<MyResource>) {
    if resource.is_changed() {
        println!("My resource was mutated!");
    }

   resource.0 = 42; // triggers change detection via [`DerefMut`]
}
```

[`ResMut`]: crate::change_detection::params::ResMut
[`DerefMut`]: core::ops::DerefMut

**Methods:**

- `Inner`: The type contained within this smart pointer
- `set_changed`: Flags this value as having been changed.
- `set_added`: Flags this value as having been added.
- `set_last_changed`: Manually sets the change tick recording the time when this data was last mutated.
- `set_last_added`: Manually sets the added tick recording the time when this data was last added.
- `bypass_change_detection`: Manually bypasses change detection, allowing you to mutate the underlying value without updating the change tick.
- `set_if_neq`: Overwrites this smart pointer with the given value, if and only if `*self != value`.
- `replace_if_neq`: Overwrites this smart pointer with the given value, if and only if `*self != value`,
- `clone_from_if_neq`: Overwrites this smart pointer with a clone of the given value, if and only if `*self != value`.



