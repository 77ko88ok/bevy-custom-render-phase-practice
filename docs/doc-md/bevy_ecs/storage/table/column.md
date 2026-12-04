**bevy_ecs > storage > table > column**

# Module: storage::table::column

## Contents

**Structs**

- [`Column`](#column) - A type-erased contiguous container for data of a homogeneous type.

---

## bevy_ecs::storage::table::column::Column

*Struct*

A type-erased contiguous container for data of a homogeneous type.

Conceptually, a `Column` is very similar to a type-erased `Box<[T]>`.
It also stores the change detection ticks for its components, kept in two separate
contiguous buffers internally. An element shares its data across these buffers by using the
same index (i.e. the entity at row 3 has it's data at index 3 and its change detection ticks at index 3).

Like many other low-level storage types, `Column` has a limited and highly unsafe
interface. It's highly advised to use higher level types and their safe abstractions
instead of working directly with `Column`.

For performance reasons, `Column` does not store its capacity and length.
This type is used by [`Table`] and [`ComponentSparseSet`], where the corresponding capacity
and length can be found.

[`Table`]: crate::storage::Table
[`ComponentSparseSet`]: crate::storage::ComponentSparseSet

**Methods:**

- `fn with_capacity(component_info: &ComponentInfo, capacity: usize) -> Self` - Create a new [`Column`] with the given `capacity`.
- `fn get_data_slice<T>(self: &Self, len: usize) -> &[UnsafeCell<T>]` - Get a slice to the data stored in this [`Column`].
- `fn get_added_ticks_slice(self: &Self, len: usize) -> &[UnsafeCell<Tick>]` - Get a slice to the added [`ticks`](Tick) in this [`Column`].
- `fn get_changed_ticks_slice(self: &Self, len: usize) -> &[UnsafeCell<Tick>]` - Get a slice to the changed [`ticks`](Tick) in this [`Column`].
- `fn get_changed_by_slice(self: &Self, len: usize) -> MaybeLocation<&[UnsafeCell<&'static Location<'static>>]>` - Get a slice to the calling locations that last changed each value in this [`Column`]
- `fn get_data_unchecked(self: &Self, row: TableRow) -> Ptr` - Fetches a read-only reference to the data at `row`. This does not
- `fn get_changed_by_unchecked(self: &Self, row: TableRow) -> MaybeLocation<&UnsafeCell<&'static Location<'static>>>` - Fetches the calling location that last changed the value at `row`.
- `fn get_added_tick_unchecked(self: &Self, row: TableRow) -> &UnsafeCell<Tick>` - Fetches the "added" change detection tick for the value at `row`.
- `fn get_changed_tick_unchecked(self: &Self, row: TableRow) -> &UnsafeCell<Tick>` - Fetches the "changed" change detection tick for the value at `row`
- `fn get_ticks_unchecked(self: &Self, row: TableRow) -> ComponentTicks` - Fetches the change detection ticks for the value at `row`.
- `fn get_drop(self: &Self) -> Option<fn(...)>` - Returns the drop function for elements of the column,
- `fn get_summary_tick(self: &Self) -> Option<&AtomicTick>` - Returns a reference to the summary tick for this column, if the

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



