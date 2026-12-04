**itertools > grouping_map**

# Module: grouping_map

## Contents

**Structs**

- [`GroupingMap`](#groupingmap) - `GroupingMap` is an intermediate struct for efficient group-and-fold operations.
- [`GroupingMapFn`](#groupingmapfn)

**Type Aliases**

- [`GroupingMapBy`](#groupingmapby) - `GroupingMapBy` is an intermediate struct for efficient group-and-fold operations.

---

## itertools::grouping_map::GroupingMap

*Struct*

`GroupingMap` is an intermediate struct for efficient group-and-fold operations.
It groups elements by their key and at the same time fold each group
using some aggregating operation.

No method on this struct performs temporary allocations.

**Generic Parameters:**
- I

**Methods:**

- `fn aggregate<FO, R>(self: Self, operation: FO) -> HashMap<K, R>` - This is the generic way to perform any operation on a `GroupingMap`.
- `fn fold_with<FI, FO, R>(self: Self, init: FI, operation: FO) -> HashMap<K, R>` - Groups elements from the `GroupingMap` source by key and applies `operation` to the elements
- `fn fold<FO, R>(self: Self, init: R, operation: FO) -> HashMap<K, R>` - Groups elements from the `GroupingMap` source by key and applies `operation` to the elements
- `fn reduce<FO>(self: Self, operation: FO) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and applies `operation` to the elements
- `fn fold_first<FO>(self: Self, operation: FO) -> HashMap<K, V>` - See [`.reduce()`](GroupingMap::reduce).
- `fn collect<C>(self: Self) -> HashMap<K, C>` - Groups elements from the `GroupingMap` source by key and collects the elements of each group in
- `fn max(self: Self) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and finds the maximum of each group.
- `fn max_by<F>(self: Self, compare: F) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and finds the maximum of each group
- `fn max_by_key<F, CK>(self: Self, f: F) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and finds the element of each group
- `fn min(self: Self) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and finds the minimum of each group.
- `fn min_by<F>(self: Self, compare: F) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and finds the minimum of each group
- `fn min_by_key<F, CK>(self: Self, f: F) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and finds the element of each group
- `fn minmax(self: Self) -> HashMap<K, MinMaxResult<V>>` - Groups elements from the `GroupingMap` source by key and find the maximum and minimum of
- `fn minmax_by<F>(self: Self, compare: F) -> HashMap<K, MinMaxResult<V>>` - Groups elements from the `GroupingMap` source by key and find the maximum and minimum of
- `fn minmax_by_key<F, CK>(self: Self, f: F) -> HashMap<K, MinMaxResult<V>>` - Groups elements from the `GroupingMap` source by key and find the elements of each group
- `fn sum(self: Self) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and sums them.
- `fn product(self: Self) -> HashMap<K, V>` - Groups elements from the `GroupingMap` source by key and multiply them.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## itertools::grouping_map::GroupingMapBy

*Type Alias*: `GroupingMap<crate::MapSpecialCase<I, GroupingMapFn<F>>>`

`GroupingMapBy` is an intermediate struct for efficient group-and-fold operations.

See [`GroupingMap`] for more informations.



## itertools::grouping_map::GroupingMapFn

*Struct*

**Generic Parameters:**
- F

**Tuple Struct**: `()`



