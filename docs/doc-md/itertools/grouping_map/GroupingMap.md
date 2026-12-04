**itertools > grouping_map > GroupingMap**

# Module: grouping_map::GroupingMap

## Contents

**Functions**

- [`fold`](#fold) - Groups elements from the `GroupingMap` source by key and applies `operation` to the elements
- [`reduce`](#reduce) - Groups elements from the `GroupingMap` source by key and applies `operation` to the elements

---

## itertools::grouping_map::GroupingMap::fold

*Function*

Groups elements from the `GroupingMap` source by key and applies `operation` to the elements
of each group sequentially, passing the previously accumulated value, a reference to the key
and the current element as arguments, and stores the results in a new map.

`init` is the value from which will be cloned the initial value of each accumulator.

`operation` is a function that is invoked on each element with the following parameters:
 - the current value of the accumulator of the group;
 - a reference to the key of the group this element belongs to;
 - the element from the source being accumulated.

Return a `HashMap` associating the key of each group with the result of folding that group's elements.

```
use itertools::Itertools;

let lookup = (1..=7)
    .into_grouping_map_by(|&n| n % 3)
    .fold(0, |acc, _key, val| acc + val);

assert_eq!(lookup[&0], 3 + 6);
assert_eq!(lookup[&1], 1 + 4 + 7);
assert_eq!(lookup[&2], 2 + 5);
assert_eq!(lookup.len(), 3);
```

```rust
fn fold<FO, R>(self: Self, init: R, operation: FO) -> HashMap<K, R>
```



## itertools::grouping_map::GroupingMap::reduce

*Function*

Groups elements from the `GroupingMap` source by key and applies `operation` to the elements
of each group sequentially, passing the previously accumulated value, a reference to the key
and the current element as arguments, and stores the results in a new map.

This is similar to [`fold`] but the initial value of the accumulator is the first element of the group.

`operation` is a function that is invoked on each element with the following parameters:
 - the current value of the accumulator of the group;
 - a reference to the key of the group this element belongs to;
 - the element from the source being accumulated.

Return a `HashMap` associating the key of each group with the result of folding that group's elements.

[`fold`]: GroupingMap::fold

```
use itertools::Itertools;

let lookup = (1..=7)
    .into_grouping_map_by(|&n| n % 3)
    .reduce(|acc, _key, val| acc + val);

assert_eq!(lookup[&0], 3 + 6);
assert_eq!(lookup[&1], 1 + 4 + 7);
assert_eq!(lookup[&2], 2 + 5);
assert_eq!(lookup.len(), 3);
```

```rust
fn reduce<FO>(self: Self, operation: FO) -> HashMap<K, V>
```



