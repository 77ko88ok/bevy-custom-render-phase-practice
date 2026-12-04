**itertools > combinations**

# Module: combinations

## Contents

**Structs**

- [`CombinationsGeneric`](#combinationsgeneric) - An iterator to iterate through all the `k`-length combinations in an iterator.

**Traits**

- [`PoolIndex`](#poolindex) - A type holding indices of elements in a pool or buffer of items from an inner iterator

**Type Aliases**

- [`ArrayCombinations`](#arraycombinations) - Iterator for const generic combinations returned by [`.array_combinations()`](crate::Itertools::array_combinations)
- [`Combinations`](#combinations) - Iterator for `Vec` valued combinations returned by [`.combinations()`](crate::Itertools::combinations)

---

## itertools::combinations::ArrayCombinations

*Type Alias*: `CombinationsGeneric<I, [usize; K]>`

Iterator for const generic combinations returned by [`.array_combinations()`](crate::Itertools::array_combinations)



## itertools::combinations::Combinations

*Type Alias*: `CombinationsGeneric<I, alloc::vec::Vec<usize>>`

Iterator for `Vec` valued combinations returned by [`.combinations()`](crate::Itertools::combinations)



## itertools::combinations::CombinationsGeneric

*Struct*

An iterator to iterate through all the `k`-length combinations in an iterator.

See [`.combinations()`](crate::Itertools::combinations) and [`.array_combinations()`](crate::Itertools::array_combinations) for more information.

**Generic Parameters:**
- I
- Idx



## itertools::combinations::PoolIndex

*Trait*

A type holding indices of elements in a pool or buffer of items from an inner iterator
and used to pick out different combinations in a generic way.

**Methods:**

- `Item`
- `extract_item`
- `len`



