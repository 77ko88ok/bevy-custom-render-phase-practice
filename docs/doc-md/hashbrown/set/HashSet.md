**hashbrown > set > HashSet**

# Module: set::HashSet

## Contents

**Functions**

- [`retain`](#retain) - Retains only the elements specified by the predicate.
- [`try_reserve`](#try_reserve) - Tries to reserve capacity for at least `additional` more elements to be inserted
- [`with_capacity_and_hasher`](#with_capacity_and_hasher) - Creates an empty `HashSet` with the specified capacity, using
- [`with_capacity_and_hasher_in`](#with_capacity_and_hasher_in) - Creates an empty `HashSet` with the specified capacity, using
- [`with_hasher`](#with_hasher) - Creates a new empty hash set which will use the given hasher to hash
- [`with_hasher_in`](#with_hasher_in) - Creates a new empty hash set which will use the given hasher to hash

---

## hashbrown::set::HashSet::retain

*Function*

Retains only the elements specified by the predicate.

In other words, remove all elements `e` such that `f(&e)` returns `false`.

# Examples

```
use hashbrown::HashSet;

let xs = [1,2,3,4,5,6];
let mut set: HashSet<i32> = xs.into_iter().collect();
set.retain(|&k| k % 2 == 0);
assert_eq!(set.len(), 3);
```

```rust
fn retain<F>(self: & mut Self, f: F)
```



## hashbrown::set::HashSet::try_reserve

*Function*

Tries to reserve capacity for at least `additional` more elements to be inserted
in the given `HashSet<K,V>`. The collection may reserve more space to avoid
frequent reallocations.

# Errors

If the capacity overflows, or the allocator reports a failure, then an error
is returned.

# Examples

```
use hashbrown::HashSet;
let mut set: HashSet<i32> = HashSet::new();
set.try_reserve(10).expect("why is the test harness OOMing on 10 bytes?");
```

```rust
fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>
```



## hashbrown::set::HashSet::with_capacity_and_hasher

*Function*

Creates an empty `HashSet` with the specified capacity, using
`hasher` to hash the keys.

The hash set will be able to hold at least `capacity` elements without
reallocating. If `capacity` is 0, the hash set will not allocate.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashSet` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashSet`].

The `hash_builder` passed should implement the [`BuildHasher`] trait for
the `HashSet` to be useful, see its documentation for details.

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html
[`BuildHasher`]: https://doc.rust-lang.org/std/hash/trait.BuildHasher.html

# Examples

```
use hashbrown::HashSet;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut set = HashSet::with_capacity_and_hasher(10, s);
set.insert(1);
```

```rust
fn with_capacity_and_hasher(capacity: usize, hasher: S) -> Self
```



## hashbrown::set::HashSet::with_capacity_and_hasher_in

*Function*

Creates an empty `HashSet` with the specified capacity, using
`hasher` to hash the keys.

The hash set will be able to hold at least `capacity` elements without
reallocating. If `capacity` is 0, the hash set will not allocate.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashSet` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashSet`].

The `hash_builder` passed should implement the [`BuildHasher`] trait for
the `HashSet` to be useful, see its documentation for details.

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html
[`BuildHasher`]: https://doc.rust-lang.org/std/hash/trait.BuildHasher.html

# Examples

```
use hashbrown::HashSet;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut set = HashSet::with_capacity_and_hasher(10, s);
set.insert(1);
```

```rust
fn with_capacity_and_hasher_in(capacity: usize, hasher: S, alloc: A) -> Self
```



## hashbrown::set::HashSet::with_hasher

*Function*

Creates a new empty hash set which will use the given hasher to hash
keys.

The hash set is initially created with a capacity of 0, so it will not
allocate until it is first inserted into.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashSet` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashSet`].

The `hash_builder` passed should implement the [`BuildHasher`] trait for
the `HashSet` to be useful, see its documentation for details.

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html
[`BuildHasher`]: https://doc.rust-lang.org/std/hash/trait.BuildHasher.html

# Examples

```
use hashbrown::HashSet;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut set = HashSet::with_hasher(s);
set.insert(2);
```

```rust
fn with_hasher(hasher: S) -> Self
```



## hashbrown::set::HashSet::with_hasher_in

*Function*

Creates a new empty hash set which will use the given hasher to hash
keys.

The hash set is initially created with a capacity of 0, so it will not
allocate until it is first inserted into.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashSet` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashSet`].

The `hash_builder` passed should implement the [`BuildHasher`] trait for
the `HashSet` to be useful, see its documentation for details.

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html
[`BuildHasher`]: https://doc.rust-lang.org/std/hash/trait.BuildHasher.html

# Examples

```
use hashbrown::HashSet;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut set = HashSet::with_hasher(s);
set.insert(2);
```

```rust
fn with_hasher_in(hasher: S, alloc: A) -> Self
```



