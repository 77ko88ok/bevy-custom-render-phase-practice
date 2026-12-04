**zerovec > map > vecs**

# Module: map::vecs

## Contents

**Traits**

- [`MutableZeroVecLike`](#mutablezeroveclike) - Trait abstracting over [`ZeroVec`] and [`VarZeroVec`], for use in [`ZeroMap`](super::ZeroMap). **You
- [`ZeroVecLike`](#zeroveclike) - Trait abstracting over [`ZeroVec`] and [`VarZeroVec`], for use in [`ZeroMap`](super::ZeroMap). **You

---

## zerovec::map::vecs::MutableZeroVecLike

*Trait*

Trait abstracting over [`ZeroVec`] and [`VarZeroVec`], for use in [`ZeroMap`](super::ZeroMap). **You
should not be implementing or calling this trait directly.**

This trait augments [`ZeroVecLike`] with methods allowing for mutation of the underlying
vector for owned vector types.

Methods are prefixed with `zvl_*` to avoid clashes with methods on the types themselves

**Methods:**

- `OwnedType`: The type returned by `Self::remove()` and `Self::replace()`
- `zvl_insert`: Insert an element at `index`
- `zvl_remove`: Remove the element at `index` (panicking if nonexistant)
- `zvl_replace`: Replace the element at `index` with another one, returning the old element
- `zvl_push`: Push an element to the end of this vector
- `zvl_with_capacity`: Create a new, empty vector, with given capacity
- `zvl_clear`: Remove all elements from the vector
- `zvl_reserve`: Reserve space for `addl` additional elements
- `zvl_permute`: Applies the permutation such that `before.zvl_get(permutation[i]) == after.zvl_get(i)`.
- `owned_as_t`: Convert an owned value to a borrowed T
- `zvl_from_borrowed`: Construct from the borrowed version of the type
- `zvl_as_borrowed_inner`: Extract the inner borrowed variant if possible. Returns `None` if the data is owned.



## zerovec::map::vecs::ZeroVecLike

*Trait*

Trait abstracting over [`ZeroVec`] and [`VarZeroVec`], for use in [`ZeroMap`](super::ZeroMap). **You
should not be implementing or calling this trait directly.**

The T type is the type received by [`Self::zvl_binary_search()`], as well as the one used
for human-readable serialization.

Methods are prefixed with `zvl_*` to avoid clashes with methods on the types themselves

**Methods:**

- `GetType`: The type returned by `Self::get()`
- `SliceVariant`: A fully borrowed version of this
- `zvl_new_borrowed`: Create a new, empty borrowed variant
- `zvl_binary_search`: Search for a key in a sorted vector, returns `Ok(index)` if found,
- `zvl_binary_search_in_range`: Search for a key within a certain range in a sorted vector.
- `zvl_binary_search_by`: Search for a key in a sorted vector by a predicate, returns `Ok(index)` if found,
- `zvl_binary_search_in_range_by`: Search for a key within a certain range in a sorted vector by a predicate.
- `zvl_get`: Get element at `index`
- `zvl_len`: The length of this vector
- `zvl_is_ascending`: Check if this vector is in ascending order according to `T`s `Ord` impl
- `zvl_is_empty`: Check if this vector is empty
- `zvl_as_borrowed`: Construct a borrowed variant by borrowing from `&self`.
- `t_cmp_get`: Compare this type with a `Self::GetType`. This must produce the same result as
- `get_cmp_get`: Compare two values of `Self::GetType`. This must produce the same result as
- `zvl_get_as_t`: Obtain a reference to T, passed to a closure



