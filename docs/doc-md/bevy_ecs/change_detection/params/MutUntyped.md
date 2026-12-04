**bevy_ecs > change_detection > params > MutUntyped**

# Module: change_detection::params::MutUntyped

## Contents

**Functions**

- [`map_unchanged`](#map_unchanged) - Turn this [`MutUntyped`] into a [`Mut`] by mapping the inner [`PtrMut`] to another value,

---

## bevy_ecs::change_detection::params::MutUntyped::map_unchanged

*Function*

Turn this [`MutUntyped`] into a [`Mut`] by mapping the inner [`PtrMut`] to another value,
without flagging a change.
This function is the untyped equivalent of [`Mut::map_unchanged`].

You should never modify the argument passed to the closure – if you want to modify the data without flagging a change, consider using [`bypass_change_detection`](DetectChangesMut::bypass_change_detection) to make your intent explicit.

If you know the type of the value you can do
```no_run
# use bevy_ecs::change_detection::{Mut, MutUntyped};
# let mut_untyped: MutUntyped = unimplemented!();
// SAFETY: ptr is of type `u8`
mut_untyped.map_unchanged(|ptr| unsafe { ptr.deref_mut::<u8>() });
```
If you have a [`ReflectFromPtr`](bevy_reflect::ReflectFromPtr) that you know belongs to this [`MutUntyped`],
you can do
```no_run
# use bevy_ecs::change_detection::{Mut, MutUntyped};
# let mut_untyped: MutUntyped = unimplemented!();
# let reflect_from_ptr: bevy_reflect::ReflectFromPtr = unimplemented!();
// SAFETY: from the context it is known that `ReflectFromPtr` was made for the type of the `MutUntyped`
mut_untyped.map_unchanged(|ptr| unsafe { reflect_from_ptr.ptr_as_reflect_mut(ptr) });
```

```rust
fn map_unchanged<T, impl FnOnce(PtrMut<'w>) -> &'w mut T>(self: Self, f: impl Trait) -> Mut<'w, T>
```



