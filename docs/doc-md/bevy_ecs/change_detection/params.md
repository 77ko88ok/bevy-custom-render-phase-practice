**bevy_ecs > change_detection > params**

# Module: change_detection::params

## Contents

**Structs**

- [`ContiguousComponentTicksMut`](#contiguouscomponentticksmut) - Data type storing contiguously lying ticks, which may be accessed to mutate.
- [`ContiguousComponentTicksRef`](#contiguouscomponentticksref) - Data type storing contiguously lying ticks.
- [`ContiguousMut`](#contiguousmut) - Data type returned by [`ContiguousQueryData::fetch_contiguous`](crate::query::ContiguousQueryData::fetch_contiguous)
- [`ContiguousRef`](#contiguousref) - Contiguous equivalent of [`Ref<T>`].
- [`Mut`](#mut) - Unique mutable borrow of an entity's component or of a resource.
- [`MutUntyped`](#mutuntyped) - Unique mutable borrow of resources or an entity's component.
- [`NonSend`](#nonsend) - Shared borrow of a non-[`Send`] resource.
- [`NonSendMut`](#nonsendmut) - Unique borrow of a non-[`Send`] resource.
- [`Ref`](#ref) - Shared borrow of an entity's component with access to change detection.
- [`Res`](#res) - Shared borrow of a [`Resource`].
- [`ResMut`](#resmut) - Unique mutable borrow of a [`Resource`].

---

## bevy_ecs::change_detection::params::ContiguousComponentTicksMut

*Struct*

Data type storing contiguously lying ticks, which may be accessed to mutate.

Retrievable via [`ContiguousMut::split`] and probably only useful if you want to use the following
methods:
- [`ContiguousComponentTicksMut::is_changed_iter`],
- [`ContiguousComponentTicksMut::is_added_iter`]

**Generic Parameters:**
- 'w

**Methods:**

- `fn new(added: &'w  mut [Tick], changed: &'w  mut [Tick], summary_tick: Option<&'w AtomicTick>, last_run: Tick, this_run: Tick, caller: MaybeLocation<&'w  mut [&'static Location<'static>]>) -> Option<Self>` - Creates a new `ContiguousComponentTicksMut` using provided values or returns [`None`] if lengths of
- `fn added(self: &Self) -> &[Tick]` - Returns added ticks' slice.
- `fn changed(self: &Self) -> &[Tick]` - Returns changed ticks' slice.
- `fn changed_by(self: &Self) -> MaybeLocation<&[&'static Location<'static>]>` - Returns changed by locations' slice.
- `fn added_mut(self: & mut Self) -> & mut [Tick]` - Returns mutable added ticks' slice.
- `fn changed_mut(self: & mut Self) -> & mut [Tick]` - Returns mutable changed ticks' slice.
- `fn changed_by_mut(self: & mut Self) -> MaybeLocation<& mut [&'static Location<'static>]>` - Returns mutable changed by locations' slice.
- `fn last_run(self: &Self) -> Tick` - Returns the tick the system last ran.
- `fn this_run(self: &Self) -> Tick` - Returns the tick of the current system's run.
- `fn is_changed_iter(self: &Self) -> impl Trait` - Returns an iterator where the i-th item corresponds to whether the i-th component was
- `fn is_added_iter(self: &Self) -> impl Trait` - Returns an iterator where the i-th item corresponds to whether the i-th component was
- `fn mark_all_as_changed(self: & mut Self)` - Marks every tick as changed.
- `fn reborrow(self: & mut Self) -> ContiguousComponentTicksMut` - Returns a `ContiguousComponentTicksMut` with a smaller lifetime.
- `fn slice(self: Self, range: Range<u32>) -> Self` - Narrows the range of rows that this set of ticks represents.



## bevy_ecs::change_detection::params::ContiguousComponentTicksRef

*Struct*

Data type storing contiguously lying ticks.

Retrievable via [`ContiguousRef::split`] and probably only useful if you want to use the following
methods:
- [`ContiguousComponentTicksRef::is_changed_iter`],
- [`ContiguousComponentTicksRef::is_added_iter`]

**Generic Parameters:**
- 'w

**Methods:**

- `fn new(added: &'w [Tick], changed: &'w [Tick], summary_tick: Option<&'w AtomicTick>, last_run: Tick, this_run: Tick, caller: MaybeLocation<&'w [&'static Location<'static>]>) -> Option<Self>` - Creates a new `ContiguousComponentTicksRef` using provided values or returns [`None`] if lengths of
- `fn added(self: &Self) -> &'w [Tick]` - Returns added ticks' slice.
- `fn changed(self: &Self) -> &'w [Tick]` - Returns changed ticks' slice.
- `fn changed_by(self: &Self) -> MaybeLocation<&[&'static Location<'static>]>` - Returns changed by locations' slice.
- `fn last_run(self: &Self) -> Tick` - Returns the tick the system last ran.
- `fn this_run(self: &Self) -> Tick` - Returns the tick of the current system's run.
- `fn is_changed_iter(self: &Self) -> impl Trait` - Returns an iterator where the i-th item corresponds to whether the i-th component was
- `fn is_added_iter(self: &Self) -> impl Trait` - Returns an iterator where the i-th item corresponds to whether the i-th component was
- `fn slice(self: Self, range: Range<u32>) -> Self` - Narrows the range of rows that this set of ticks represents.
- `fn summary_tick_is_changed(self: &Self) -> Option<bool>` - Returns `Some(true)` if this component has a summary tick and any

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: ContiguousComponentTicksMut<'w>) -> Self`



## bevy_ecs::change_detection::params::ContiguousMut

*Struct*

Data type returned by [`ContiguousQueryData::fetch_contiguous`](crate::query::ContiguousQueryData::fetch_contiguous)
for [`Mut<T>`] and `&mut T`

# Warning
Implementations of [`DerefMut`], [`AsMut`] and [`IntoIterator`] update change ticks, which may effect performance.

**Generic Parameters:**
- 'w
- T

**Methods:**

- `fn bypass_change_detection(self: & mut Self) -> & mut [T]` - Manually bypasses change detection, allowing you to mutate the underlying values without updating the change tick,
- `fn added_ticks_slice(self: &Self) -> &[Tick]` - Returns the immutable added ticks' slice.
- `fn changed_ticks_slice(self: &Self) -> &[Tick]` - Returns the immutable changed ticks' slice.
- `fn changed_by_ticks_mut(self: &Self) -> MaybeLocation<&[&'static Location<'static>]>` - Returns the mutable changed by ticks' slice
- `fn last_run_tick(self: &Self) -> Tick` - Returns the tick when the system last ran.
- `fn this_run_tick(self: &Self) -> Tick` - Returns the tick of the system's current run.
- `fn added_ticks_slice_mut(self: & mut Self) -> & mut [Tick]` - Returns the mutable added ticks' slice.
- `fn changed_ticks_slice_mut(self: & mut Self) -> & mut [Tick]` - Returns the mutable changed ticks' slice.
- `fn changed_by_ticks_slice_mut(self: & mut Self) -> MaybeLocation<& mut [&'static Location<'static>]>` - Returns the mutable changed by ticks' slice
- `fn mark_all_as_changed(self: & mut Self)` - Marks all components as changed.
- `fn new(value: &'w  mut [T], added: &'w  mut [Tick], changed: &'w  mut [Tick], summary_tick: Option<&'w AtomicTick>, last_run: Tick, this_run: Tick, caller: MaybeLocation<&'w  mut [&'static Location<'static>]>) -> Option<Self>` - Creates a new `ContiguousMut` using provided values or returns [`None`] if lengths of
- `fn reborrow(self: & mut Self) -> ContiguousMut<T>` - Returns a `ContiguousMut<T>` with a smaller lifetime.
- `fn split(this: Self) -> (&'w  mut [T], ContiguousComponentTicksMut<'w>)` - Splits [`ContiguousMut`] into it's inner data types. It may be useful, when you want to
- `fn bypass_change_detection_split(this: Self) -> (&'w  mut [T], ContiguousComponentTicksMut<'w>)` - Splits [`ContiguousMut`] into it's inner data types. It may be useful, when you want to
- `fn from_parts(value: &'w  mut [T], ticks: ContiguousComponentTicksMut<'w>) -> Option<Self>` - Reverse of [`ContiguousMut::split`] and [`ContiguousMut::bypass_change_detection_split`],
- `fn slice(self: Self, range: Range<u32>) -> Self` - Narrows the range of rows that this [`ContiguousMut`] represents.

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [T]`



## bevy_ecs::change_detection::params::ContiguousRef

*Struct*

Contiguous equivalent of [`Ref<T>`].

Data type returned by [`ContiguousQueryData::fetch_contiguous`](crate::query::ContiguousQueryData::fetch_contiguous) for [`Ref<T>`].

**Generic Parameters:**
- 'w
- T

**Methods:**

- `fn into_inner(self: Self) -> &'w [T]` - Returns the reference wrapped by this type. The reference is allowed to outlive `self`, which makes this method more flexible than simply borrowing `self`.
- `fn added_ticks_slice(self: &Self) -> &'w [Tick]` - Returns the added ticks.
- `fn changed_ticks_slice(self: &Self) -> &'w [Tick]` - Returns the changed ticks.
- `fn changed_by_ticks_slice(self: &Self) -> MaybeLocation<&[&'static Location<'static>]>` - Returns the changed by ticks.
- `fn last_run_tick(self: &Self) -> Tick` - Returns the tick when the system last ran.
- `fn this_run_tick(self: &Self) -> Tick` - Returns the tick of the system's current run.
- `fn new(value: &'w [T], added: &'w [Tick], changed: &'w [Tick], summary_tick: Option<&'w AtomicTick>, last_run: Tick, this_run: Tick, caller: MaybeLocation<&'w [&'static Location<'static>]>) -> Option<Self>` - Creates a new `ContiguousRef` using provided values or returns [`None`] if lengths of
- `fn split(this: Self) -> (&'w [T], ContiguousComponentTicksRef<'w>)` - Splits [`ContiguousRef`] into it's inner data types.
- `fn from_parts(value: &'w [T], ticks: ContiguousComponentTicksRef<'w>) -> Option<Self>` - Reverse of [`ContiguousRef::split`], constructing a [`ContiguousRef`] using components'
- `fn slice(self: Self, range: Range<u32>) -> Self` - Narrows the set of rows that this [`ContiguousRef`] represents.

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(value: ContiguousMut<'w, T>) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[T]`



## bevy_ecs::change_detection::params::Mut

*Struct*

Unique mutable borrow of an entity's component or of a resource.

This can be used in queries to access change detection from immutable query methods, as opposed
to `&mut T` which only provides access to change detection from mutable query methods.

```rust
# use bevy_ecs::prelude::*;
# use bevy_ecs::query::QueryData;
#
#[derive(Component, Clone, Debug)]
struct Name(String);

#[derive(Component, Clone, Copy, Debug)]
struct Health(f32);

fn my_system(mut query: Query<(Mut<Name>, &mut Health)>) {
    // Mutable access provides change detection information for both parameters:
    // - `name` has type `Mut<Name>`
    // - `health` has type `Mut<Health>`
    for (name, health) in query.iter_mut() {
        println!("Name: {:?} (last changed {:?})", name, name.last_changed());
        println!("Health: {:?} (last changed: {:?})", health, health.last_changed());
#        println!("{}{}", name.0, health.0); // Silence dead_code warning
    }

    // Immutable access only provides change detection for `Name`:
    // - `name` has type `Ref<Name>`
    // - `health` has type `&Health`
    for (name, health) in query.iter() {
        println!("Name: {:?} (last changed {:?})", name, name.last_changed());
        println!("Health: {:?}", health);
    }
}

# bevy_ecs::system::assert_is_system(my_system);
```

**Generic Parameters:**
- 'w
- T

**Methods:**

- `fn new(value: &'w  mut T, added: &'w  mut Tick, last_changed: &'w  mut Tick, summary_tick: Option<&'w AtomicTick>, last_run: Tick, this_run: Tick, caller: MaybeLocation<&'w  mut &'static Location<'static>>) -> Self` - Creates a new change-detection enabled smart pointer.
- `fn set_ticks(self: & mut Self, last_run: Tick, this_run: Tick)` - Overwrite the `last_run` and `this_run` tick that are used for change detection.
- `fn into_inner(self: Self) -> &'w  mut T` - Consume `self` and return a mutable reference to the
- `fn reborrow(self: & mut Self) -> Mut<T>` - Returns a `Mut<>` with a smaller lifetime.
- `fn map_unchanged<U, impl FnOnce(&mut T) -> &mut U>(self: Self, f: impl Trait) -> Mut<'w, U>` - Maps to an inner value by applying a function to the contained reference, without flagging a change.
- `fn filter_map_unchanged<U, impl FnOnce(&mut T) -> Option<&mut U>>(self: Self, f: impl Trait) -> Option<Mut<'w, U>>` - Optionally maps to an inner value by applying a function to the contained reference.
- `fn try_map_unchanged<U, E, impl FnOnce(&mut T) -> Result<&mut U, E>>(self: Self, f: impl Trait) -> Result<Mut<'w, U>, E>` - Optionally maps to an inner value by applying a function to the contained reference, returns an error on failure.
- `fn as_deref_mut(self: & mut Self) -> Mut<<T as Deref>::Target>` - Allows you access to the dereferenced value of this pointer without immediately

**Traits:** SingleEntityQueryData, ArchetypeQueryData, IterQueryData

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **From**
  - `fn from(other: ResMut<'w, T>) -> Mut<'w, T>` - Convert this `ResMut` into a `Mut`. This allows keeping the change-detection feature of `Mut`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **From**
  - `fn from(other: NonSendMut<'w, T>) -> Mut<'w, T>` - Convert this `NonSendMut` into a `Mut`. This allows keeping the change-detection feature of `Mut`
- **DetectChanges**
  - `fn is_added(self: &Self) -> bool`
  - `fn is_changed(self: &Self) -> bool`
  - `fn is_added_after(self: &Self, other: Tick) -> bool`
  - `fn is_changed_after(self: &Self, other: Tick) -> bool`
  - `fn last_changed(self: &Self) -> Tick`
  - `fn added(self: &Self) -> Tick`
  - `fn this_run(self: &Self) -> Tick`
  - `fn last_run(self: &Self) -> Tick`
  - `fn changed_by(self: &Self) -> MaybeLocation`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DetectChangesMut**
  - `fn set_changed(self: & mut Self)`
  - `fn set_added(self: & mut Self)`
  - `fn set_last_changed(self: & mut Self, last_changed: Tick)`
  - `fn set_last_added(self: & mut Self, last_added: Tick)`
  - `fn bypass_change_detection(self: & mut Self) -> & mut <Self as >::Inner`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, state: &ComponentId, last_run: Tick, this_run: Tick) -> WriteFetch<'w, T>`
  - `fn set_archetype<'w>(fetch: & mut WriteFetch<'w, T>, state: &ComponentId, archetype: &'w Archetype, table: &'w Table)`
  - `fn set_table<'w>(fetch: & mut WriteFetch<'w, T>, state: &ComponentId, table: &'w Table)`
  - `fn update_component_access(component_id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<ComponentId>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`



## bevy_ecs::change_detection::params::MutUntyped

*Struct*

Unique mutable borrow of resources or an entity's component.

Similar to [`Mut`], but not generic over the component type, instead
exposing the raw pointer as a `*mut ()`.

Usually you don't need to use this and can instead use the APIs returning a
[`Mut`], but in situations where the types are not known at compile time
or are defined outside of rust this can be used.

**Generic Parameters:**
- 'w

**Methods:**

- `fn into_inner(self: Self) -> PtrMut<'w>` - Returns the pointer to the value, marking it as changed.
- `fn reborrow(self: & mut Self) -> MutUntyped` - Returns a [`MutUntyped`] with a smaller lifetime.
- `fn has_changed_since(self: &Self, tick: Tick) -> bool` - Returns `true` if this value was changed or mutably dereferenced
- `fn as_mut(self: & mut Self) -> PtrMut` - Returns a pointer to the value without taking ownership of this smart pointer, marking it as changed.
- `fn as_ref(self: &Self) -> Ptr` - Returns an immutable pointer to the value without taking ownership.
- `fn map_unchanged<T, impl FnOnce(PtrMut<'w>) -> &'w mut T>(self: Self, f: impl Trait) -> Mut<'w, T>` - Turn this [`MutUntyped`] into a [`Mut`] by mapping the inner [`PtrMut`] to another value,
- `fn with_type<T>(self: Self) -> Mut<'w, T>` - Transforms this [`MutUntyped`] into a [`Mut<T>`] with the same lifetime.

**Trait Implementations:**

- **DetectChanges**
  - `fn is_added(self: &Self) -> bool`
  - `fn is_changed(self: &Self) -> bool`
  - `fn is_added_after(self: &Self, other: Tick) -> bool`
  - `fn is_changed_after(self: &Self, other: Tick) -> bool`
  - `fn last_changed(self: &Self) -> Tick`
  - `fn changed_by(self: &Self) -> MaybeLocation`
  - `fn added(self: &Self) -> Tick`
  - `fn this_run(self: &Self) -> Tick`
  - `fn last_run(self: &Self) -> Tick`
- **From**
  - `fn from(value: Mut<'w, T>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **DetectChangesMut**
  - `fn set_changed(self: & mut Self)`
  - `fn set_added(self: & mut Self)`
  - `fn set_last_changed(self: & mut Self, last_changed: Tick)`
  - `fn set_last_added(self: & mut Self, last_added: Tick)`
  - `fn bypass_change_detection(self: & mut Self) -> & mut <Self as >::Inner`



## bevy_ecs::change_detection::params::NonSend

*Struct*

Shared borrow of a non-[`Send`] resource.

Only [`Send`] resources may be accessed with the [`Res`] [`SystemParam`](crate::system::SystemParam). In case that the
resource does not implement `Send`, this `SystemParam` wrapper can be used. This will instruct
the scheduler to instead run the system on the main thread so that it doesn't send the resource
over to another thread.

This [`SystemParam`](crate::system::SystemParam) fails validation if the non-send resource doesn't exist.
This will cause a panic. To skip this system without panicking when the resource
is missing, use [`If<NonSend<T>>`](crate::system::If).

Use [`Option<NonSend<T>>`] instead if the resource might not always exist
and you want to handle that case yourself.

**Generic Parameters:**
- 'w
- T

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **DetectChanges**
  - `fn is_added(self: &Self) -> bool`
  - `fn is_changed(self: &Self) -> bool`
  - `fn is_added_after(self: &Self, other: Tick) -> bool`
  - `fn is_changed_after(self: &Self, other: Tick) -> bool`
  - `fn last_changed(self: &Self) -> Tick`
  - `fn added(self: &Self) -> Tick`
  - `fn this_run(self: &Self) -> Tick`
  - `fn last_run(self: &Self) -> Tick`
  - `fn changed_by(self: &Self) -> MaybeLocation`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(component_id: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'w, 's>(component_id: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(other: NonSendMut<'w, T>) -> Self`



## bevy_ecs::change_detection::params::NonSendMut

*Struct*

Unique borrow of a non-[`Send`] resource.

Only [`Send`] resources may be accessed with the [`ResMut`] [`SystemParam`](crate::system::SystemParam). In case that the
resource does not implement `Send`, this `SystemParam` wrapper can be used. This will instruct
the scheduler to instead run the system on the main thread so that it doesn't send the resource
over to another thread.

This [`SystemParam`](crate::system::SystemParam) fails validation if non-send resource doesn't exist.
This will cause a panic. To skip this system without panicking when the resource
is missing, use [`If<NonSendMut<T>>`](crate::system::If).

Use [`Option<NonSendMut<T>>`] instead if the resource might not always exist
and you want to handle that case yourself.

**Generic Parameters:**
- 'w
- T

**Methods:**

- `fn into_inner(self: Self) -> &'w  mut T` - Consume `self` and return a mutable reference to the
- `fn reborrow(self: & mut Self) -> Mut<T>` - Returns a `Mut<>` with a smaller lifetime.
- `fn map_unchanged<U, impl FnOnce(&mut T) -> &mut U>(self: Self, f: impl Trait) -> Mut<'w, U>` - Maps to an inner value by applying a function to the contained reference, without flagging a change.
- `fn filter_map_unchanged<U, impl FnOnce(&mut T) -> Option<&mut U>>(self: Self, f: impl Trait) -> Option<Mut<'w, U>>` - Optionally maps to an inner value by applying a function to the contained reference.
- `fn try_map_unchanged<U, E, impl FnOnce(&mut T) -> Result<&mut U, E>>(self: Self, f: impl Trait) -> Result<Mut<'w, U>, E>` - Optionally maps to an inner value by applying a function to the contained reference, returns an error on failure.
- `fn as_deref_mut(self: & mut Self) -> Mut<<T as Deref>::Target>` - Allows you access to the dereferenced value of this pointer without immediately

**Trait Implementations:**

- **DetectChanges**
  - `fn is_added(self: &Self) -> bool`
  - `fn is_changed(self: &Self) -> bool`
  - `fn is_added_after(self: &Self, other: Tick) -> bool`
  - `fn is_changed_after(self: &Self, other: Tick) -> bool`
  - `fn last_changed(self: &Self) -> Tick`
  - `fn added(self: &Self) -> Tick`
  - `fn this_run(self: &Self) -> Tick`
  - `fn last_run(self: &Self) -> Tick`
  - `fn changed_by(self: &Self) -> MaybeLocation`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DetectChangesMut**
  - `fn set_changed(self: & mut Self)`
  - `fn set_added(self: & mut Self)`
  - `fn set_last_changed(self: & mut Self, last_changed: Tick)`
  - `fn set_last_added(self: & mut Self, last_added: Tick)`
  - `fn bypass_change_detection(self: & mut Self) -> & mut <Self as >::Inner`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(component_id: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'w, 's>(component_id: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`



## bevy_ecs::change_detection::params::Ref

*Struct*

Shared borrow of an entity's component with access to change detection.
Similar to [`Mut`] but is immutable and so doesn't require unique access.

# Examples

These two systems produce the same output.

```
# use bevy_ecs::change_detection::DetectChanges;
# use bevy_ecs::query::{Changed, With};
# use bevy_ecs::system::Query;
# use bevy_ecs::world::Ref;
# use bevy_ecs_macros::Component;
# #[derive(Component)]
# struct MyComponent;

fn how_many_changed_1(query: Query<(), Changed<MyComponent>>) {
    println!("{} changed", query.iter().count());
}

fn how_many_changed_2(query: Query<Ref<MyComponent>>) {
    println!("{} changed", query.iter().filter(|c| c.is_changed()).count());
}
```

**Generic Parameters:**
- 'w
- T

**Methods:**

- `fn into_inner(self: Self) -> &'w T` - Returns the reference wrapped by this type. The reference is allowed to outlive `self`, which makes this method more flexible than simply borrowing `self`.
- `fn map<U, impl FnOnce(&T) -> &U>(self: Self, f: impl Trait) -> Ref<'w, U>` - Map `Ref` to a different type using `f`.
- `fn new(value: &'w T, added: &'w Tick, changed: &'w Tick, last_run: Tick, this_run: Tick, caller: MaybeLocation<&'w &'static Location<'static>>) -> Ref<'w, T>` - Create a new `Ref` using provided values.
- `fn set_ticks(self: & mut Self, last_run: Tick, this_run: Tick)` - Overwrite the `last_run` and `this_run` tick that are used for change detection.

**Traits:** ReadOnlyQueryData, IterQueryData, Copy, SingleEntityQueryData, ArchetypeQueryData

**Trait Implementations:**

- **ReleaseStateQueryData**
  - `fn release_state<'w>(item: <Self as >::Item) -> <Self as >::Item`
- **ContiguousQueryData**
  - `fn fetch_contiguous<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entities: &'w [Entity], range: Range<u32>) -> <Self as >::Contiguous`
- **DetectChanges**
  - `fn is_added(self: &Self) -> bool`
  - `fn is_changed(self: &Self) -> bool`
  - `fn is_added_after(self: &Self, other: Tick) -> bool`
  - `fn is_changed_after(self: &Self, other: Tick) -> bool`
  - `fn last_changed(self: &Self) -> Tick`
  - `fn added(self: &Self) -> Tick`
  - `fn this_run(self: &Self) -> Tick`
  - `fn last_run(self: &Self) -> Tick`
  - `fn changed_by(self: &Self) -> MaybeLocation`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(mut_ref: Mut<'w, T>) -> Self`
- **WorldQuery**
  - `fn shrink_fetch<'wlong, 'wshort>(fetch: <Self as >::Fetch) -> <Self as >::Fetch`
  - `fn init_fetch<'w, 's>(world: UnsafeWorldCell<'w>, component_id: &ComponentId, last_run: Tick, this_run: Tick) -> RefFetch<'w, T>`
  - `fn set_archetype<'w>(fetch: & mut RefFetch<'w, T>, component_id: &ComponentId, _archetype: &'w Archetype, table: &'w Table)`
  - `fn set_table<'w>(fetch: & mut RefFetch<'w, T>, component_id: &ComponentId, table: &'w Table)`
  - `fn update_component_access(component_id: &ComponentId, access: & mut FilteredAccess)`
  - `fn init_nested_access(_state: &<Self as >::State, _system_name: Option<&str>, _component_access_set: & mut FilteredAccessSet, _world: UnsafeWorldCell)`
  - `fn init_state(world: & mut World) -> ComponentId`
  - `fn get_state(components: &Components) -> Option<<Self as >::State>`
  - `fn matches_component_set<impl Fn(ComponentId) -> bool>(state: &ComponentId, set_contains_id: &impl Trait) -> bool`
  - `fn update_archetypes(_state: & mut <Self as >::State, _world: UnsafeWorldCell)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **QueryData**
  - `fn shrink<'wlong, 'wshort, 's>(item: <Self as >::Item) -> <Self as >::Item`
  - `fn fetch<'w, 's>(_state: &'s <Self as >::State, fetch: & mut <Self as >::Fetch, entity: Entity, table_row: TableRow) -> Option<<Self as >::Item>`
  - `fn iter_access(state: &<Self as >::State) -> impl Trait`
- **From**
  - `fn from(res: Res<'w, T>) -> Self` - Convert a `Res` into a `Ref`. This allows keeping the change-detection feature of `Ref`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::change_detection::params::Res

*Struct*

Shared borrow of a [`Resource`].

See the [`Resource`] documentation for usage.

If you need a unique mutable borrow, use [`ResMut`] instead.

This [`SystemParam`](crate::system::SystemParam) fails validation if resource doesn't exist.
This will cause a panic. To skip this system without panicking when the resource
is missing, use [`If<Res<T>>`](crate::system::If).

Use [`Option<Res<T>>`] instead if the resource might not always exist
and you want to handle that case yourself.

**Generic Parameters:**
- 'w
- T

**Methods:**

- `fn clone(this: &Self) -> Self` - Copies a reference to a resource.
- `fn into_inner(self: Self) -> &'w T` - Due to lifetime limitations of the `Deref` trait, this method can be used to obtain a

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(component_id: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'w, 's>(component_id: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **DetectChanges**
  - `fn is_added(self: &Self) -> bool`
  - `fn is_changed(self: &Self) -> bool`
  - `fn is_added_after(self: &Self, other: Tick) -> bool`
  - `fn is_changed_after(self: &Self, other: Tick) -> bool`
  - `fn last_changed(self: &Self) -> Tick`
  - `fn added(self: &Self) -> Tick`
  - `fn this_run(self: &Self) -> Tick`
  - `fn last_run(self: &Self) -> Tick`
  - `fn changed_by(self: &Self) -> MaybeLocation`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(res: ResMut<'w, T>) -> Self`



## bevy_ecs::change_detection::params::ResMut

*Struct*

Unique mutable borrow of a [`Resource`].

See the [`Resource`] documentation for usage.

If you need a shared borrow, use [`Res`] instead.

This [`SystemParam`](crate::system::SystemParam) fails validation if resource doesn't exist.
This will cause a panic. To skip this system without panicking when the resource
is missing, use [`If<ResMut<T>>`](crate::system::If).

Use [`Option<ResMut<T>>`] instead if the resource might not always exist
and you want to handle that case yourself.

**Generic Parameters:**
- 'w
- T

**Methods:**

- `fn into_inner(self: Self) -> &'w  mut T` - Consume `self` and return a mutable reference to the
- `fn reborrow(self: & mut Self) -> Mut<T>` - Returns a `Mut<>` with a smaller lifetime.
- `fn map_unchanged<U, impl FnOnce(&mut T) -> &mut U>(self: Self, f: impl Trait) -> Mut<'w, U>` - Maps to an inner value by applying a function to the contained reference, without flagging a change.
- `fn filter_map_unchanged<U, impl FnOnce(&mut T) -> Option<&mut U>>(self: Self, f: impl Trait) -> Option<Mut<'w, U>>` - Optionally maps to an inner value by applying a function to the contained reference.
- `fn try_map_unchanged<U, E, impl FnOnce(&mut T) -> Result<&mut U, E>>(self: Self, f: impl Trait) -> Result<Mut<'w, U>, E>` - Optionally maps to an inner value by applying a function to the contained reference, returns an error on failure.
- `fn as_deref_mut(self: & mut Self) -> Mut<<T as Deref>::Target>` - Allows you access to the dereferenced value of this pointer without immediately

**Trait Implementations:**

- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **DetectChangesMut**
  - `fn set_changed(self: & mut Self)`
  - `fn set_added(self: & mut Self)`
  - `fn set_last_changed(self: & mut Self, last_changed: Tick)`
  - `fn set_last_added(self: & mut Self, last_added: Tick)`
  - `fn bypass_change_detection(self: & mut Self) -> & mut <Self as >::Inner`
- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(component_id: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn get_param<'w, 's>(component_id: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **DetectChanges**
  - `fn is_added(self: &Self) -> bool`
  - `fn is_changed(self: &Self) -> bool`
  - `fn is_added_after(self: &Self, other: Tick) -> bool`
  - `fn is_changed_after(self: &Self, other: Tick) -> bool`
  - `fn last_changed(self: &Self) -> Tick`
  - `fn added(self: &Self) -> Tick`
  - `fn this_run(self: &Self) -> Tick`
  - `fn last_run(self: &Self) -> Tick`
  - `fn changed_by(self: &Self) -> MaybeLocation`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`



