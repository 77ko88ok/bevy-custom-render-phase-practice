**petgraph > unionfind**

# Module: unionfind

## Contents

**Structs**

- [`UnionFind`](#unionfind) - `UnionFind<K>` is a disjoint-set data structure. It tracks set membership of *n* elements

---

## petgraph::unionfind::UnionFind

*Struct*

`UnionFind<K>` is a disjoint-set data structure. It tracks set membership of *n* elements
indexed from *0* to *n - 1*. The scalar type is `K` which must be an unsigned integer type.

<http://en.wikipedia.org/wiki/Disjoint-set_data_structure>

Too awesome not to quote:

“The amortized time per operation is **O(α(n))** where **α(n)** is the
inverse of **f(x) = A(x, x)** with **A** being the extremely fast-growing Ackermann function.”

**Generic Parameters:**
- K

**Methods:**

- `fn with_capacity(capacity: usize) -> Self` - Constructs a new, empty `UnionFind<K>` with at least the specified capacity.
- `fn capacity(self: &Self) -> usize` - Returns the total number of elements the `UnionFind` can hold without reallocating.
- `fn reserve(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more elements to be inserted
- `fn reserve_exact(self: & mut Self, additional: usize)` - Reserves the minimum capacity for at least `additional` more elements to
- `fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve capacity for at least `additional` more elements to be inserted
- `fn try_reserve_exact(self: & mut Self, additional: usize) -> Result<(), TryReserveError>` - Tries to reserve the minimum capacity for at least `additional`
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the `UnionFind` as much as possible.
- `fn shrink_to(self: & mut Self, min_capacity: usize)` - Shrinks the capacity of the `UnionFind` with a lower bound.
- `fn new(n: usize) -> Self` - Create a new `UnionFind` of `n` disjoint sets.
- `fn new_empty() -> Self` - Create a new `UnionFind` with no elements.
- `fn len(self: &Self) -> usize` - Returns the number of elements in the union-find data-structure.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are no elements in the union-find data-structure.
- `fn new_set(self: & mut Self) -> K` - Adds a new disjoint set and returns the index of the new set.
- `fn find(self: &Self, x: K) -> K` - Return the representative for `x`.
- `fn try_find(self: &Self, x: K) -> Option<K>` - Return the representative for `x` or `None` if `x` is out of bounds.
- `fn find_mut(self: & mut Self, x: K) -> K` - Return the representative for `x`.
- `fn try_find_mut(self: & mut Self, x: K) -> Option<K>` - Return the representative for `x` or `None` if `x` is out of bounds.
- `fn equiv(self: &Self, x: K, y: K) -> bool` - Returns `true` if the given elements belong to the same set, and returns
- `fn try_equiv(self: &Self, x: K, y: K) -> Result<bool, K>` - Returns `Ok(true)` if the given elements belong to the same set, and returns
- `fn union(self: & mut Self, x: K, y: K) -> bool` - Unify the two sets containing `x` and `y`.
- `fn try_union(self: & mut Self, x: K, y: K) -> Result<bool, K>` - Unify the two sets containing `x` and `y`.
- `fn into_labeling(self: Self) -> Vec<K>` - Return a vector mapping each element to its representative.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



