**hashbrown > map > HashMap**

# Module: map::HashMap

## Contents

**Functions**

- [`get_disjoint_key_value_mut`](#get_disjoint_key_value_mut) - Attempts to get mutable references to `N` values in the map at once, with immutable
- [`get_disjoint_mut`](#get_disjoint_mut) - Attempts to get mutable references to `N` values in the map at once.
- [`retain`](#retain) - Retains only the elements specified by the predicate. Keeps the
- [`try_insert`](#try_insert) - Tries to insert a key-value pair into the map, and returns
- [`try_reserve`](#try_reserve) - Tries to reserve capacity for at least `additional` more elements to be inserted
- [`with_capacity_and_hasher`](#with_capacity_and_hasher) - Creates an empty `HashMap` with the specified capacity, using `hash_builder`
- [`with_capacity_and_hasher_in`](#with_capacity_and_hasher_in) - Creates an empty `HashMap` with the specified capacity, using `hash_builder`
- [`with_hasher`](#with_hasher) - Creates an empty `HashMap` which will use the given hash builder to hash
- [`with_hasher_in`](#with_hasher_in) - Creates an empty `HashMap` which will use the given hash builder to hash

---

## hashbrown::map::HashMap::get_disjoint_key_value_mut

*Function*

Attempts to get mutable references to `N` values in the map at once, with immutable
references to the corresponding keys.

Returns an array of length `N` with the results of each query. For soundness, at most one
mutable reference will be returned to any value. `None` will be used if the key is missing.

# Panics

Panics if any keys are overlapping.

# Examples

```
use hashbrown::HashMap;

let mut libraries = HashMap::new();
libraries.insert("Bodleian Library".to_string(), 1602);
libraries.insert("Athenæum".to_string(), 1807);
libraries.insert("Herzogin-Anna-Amalia-Bibliothek".to_string(), 1691);
libraries.insert("Library of Congress".to_string(), 1800);

let got = libraries.get_disjoint_key_value_mut([
    "Bodleian Library",
    "Herzogin-Anna-Amalia-Bibliothek",
]);
assert_eq!(
    got,
    [
        Some((&"Bodleian Library".to_string(), &mut 1602)),
        Some((&"Herzogin-Anna-Amalia-Bibliothek".to_string(), &mut 1691)),
    ],
);
// Missing keys result in None
let got = libraries.get_disjoint_key_value_mut([
    "Bodleian Library",
    "Gewandhaus",
]);
assert_eq!(got, [Some((&"Bodleian Library".to_string(), &mut 1602)), None]);
```

```should_panic
use hashbrown::HashMap;

let mut libraries = HashMap::new();
libraries.insert("Bodleian Library".to_string(), 1602);
libraries.insert("Herzogin-Anna-Amalia-Bibliothek".to_string(), 1691);

// Duplicate keys result in panic!
let got = libraries.get_disjoint_key_value_mut([
    "Bodleian Library",
    "Herzogin-Anna-Amalia-Bibliothek",
    "Herzogin-Anna-Amalia-Bibliothek",
]);
```

```rust
fn get_disjoint_key_value_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(&K, & mut V)>; N]
```



## hashbrown::map::HashMap::get_disjoint_mut

*Function*

Attempts to get mutable references to `N` values in the map at once.

Returns an array of length `N` with the results of each query. For soundness, at most one
mutable reference will be returned to any value. `None` will be used if the key is missing.

# Panics

Panics if any keys are overlapping.

# Examples

```
use hashbrown::HashMap;

let mut libraries = HashMap::new();
libraries.insert("Bodleian Library".to_string(), 1602);
libraries.insert("Athenæum".to_string(), 1807);
libraries.insert("Herzogin-Anna-Amalia-Bibliothek".to_string(), 1691);
libraries.insert("Library of Congress".to_string(), 1800);

// Get Athenæum and Bodleian Library
let [Some(a), Some(b)] = libraries.get_disjoint_mut([
    "Athenæum",
    "Bodleian Library",
]) else { panic!() };

// Assert values of Athenæum and Library of Congress
let got = libraries.get_disjoint_mut([
    "Athenæum",
    "Library of Congress",
]);
assert_eq!(
    got,
    [
        Some(&mut 1807),
        Some(&mut 1800),
    ],
);

// Missing keys result in None
let got = libraries.get_disjoint_mut([
    "Athenæum",
    "New York Public Library",
]);
assert_eq!(
    got,
    [
        Some(&mut 1807),
        None
    ]
);
```

```should_panic
use hashbrown::HashMap;

let mut libraries = HashMap::new();
libraries.insert("Athenæum".to_string(), 1807);

// Duplicate keys panic!
let got = libraries.get_disjoint_mut([
    "Athenæum",
    "Athenæum",
]);
```

```rust
fn get_disjoint_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]
```



## hashbrown::map::HashMap::retain

*Function*

Retains only the elements specified by the predicate. Keeps the
allocated memory for reuse.

In other words, remove all pairs `(k, v)` such that `f(&k, &mut v)` returns `false`.
The elements are visited in unsorted (and unspecified) order.

# Examples

```
use hashbrown::HashMap;

let mut map: HashMap<i32, i32> = (0..8).map(|x|(x, x*10)).collect();
assert_eq!(map.len(), 8);

map.retain(|&k, _| k % 2 == 0);

// We can see, that the number of elements inside map is changed.
assert_eq!(map.len(), 4);

let mut vec: Vec<(i32, i32)> = map.iter().map(|(&k, &v)| (k, v)).collect();
vec.sort_unstable();
assert_eq!(vec, [(0, 0), (2, 20), (4, 40), (6, 60)]);
```

```rust
fn retain<F>(self: & mut Self, f: F)
```



## hashbrown::map::HashMap::try_insert

*Function*

Tries to insert a key-value pair into the map, and returns
a mutable reference to the value in the entry.

# Errors

If the map already had this key present, nothing is updated, and
an error containing the occupied entry and the value is returned.

# Examples

Basic usage:

```
use hashbrown::HashMap;
use hashbrown::hash_map::OccupiedError;

let mut map = HashMap::new();
assert_eq!(map.try_insert(37, "a").unwrap(), &"a");

match map.try_insert(37, "b") {
    Err(OccupiedError { entry, value }) => {
        assert_eq!(entry.key(), &37);
        assert_eq!(entry.get(), &"a");
        assert_eq!(value, "b");
    }
    _ => panic!()
}
```

```rust
fn try_insert(self: & mut Self, key: K, value: V) -> Result<& mut V, OccupiedError<K, V, S, A>>
```



## hashbrown::map::HashMap::try_reserve

*Function*

Tries to reserve capacity for at least `additional` more elements to be inserted
in the given `HashMap<K,V>`. The collection may reserve more space to avoid
frequent reallocations.

# Errors

If the capacity overflows, or the allocator reports a failure, then an error
is returned.

# Examples

```
use hashbrown::HashMap;

let mut map: HashMap<&str, isize> = HashMap::new();
// Map is empty and doesn't allocate memory
assert_eq!(map.capacity(), 0);

map.try_reserve(10).expect("why is the test harness OOMing on 10 bytes?");

// And now map can hold at least 10 elements
assert!(map.capacity() >= 10);
```
If the capacity overflows, or the allocator reports a failure, then an error
is returned:
```
# fn test() {
use hashbrown::HashMap;
use hashbrown::TryReserveError;
let mut map: HashMap<i32, i32> = HashMap::new();

match map.try_reserve(usize::MAX) {
    Err(error) => match error {
        TryReserveError::CapacityOverflow => {}
        _ => panic!("TryReserveError::AllocError ?"),
    },
    _ => panic!(),
}
# }
# fn main() {
#     #[cfg(not(miri))]
#     test()
# }
```

```rust
fn try_reserve(self: & mut Self, additional: usize) -> Result<(), TryReserveError>
```



## hashbrown::map::HashMap::with_capacity_and_hasher

*Function*

Creates an empty `HashMap` with the specified capacity, using `hash_builder`
to hash the keys.

The hash map will be able to hold at least `capacity` elements without
reallocating. If `capacity` is 0, the hash map will not allocate.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashMap` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashMap`].

The `hash_builder` passed should implement the [`BuildHasher`] trait for
the `HashMap` to be useful, see its documentation for details.

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html
[`BuildHasher`]: https://doc.rust-lang.org/std/hash/trait.BuildHasher.html

# Examples

```
use hashbrown::HashMap;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut map = HashMap::with_capacity_and_hasher(10, s);
assert_eq!(map.len(), 0);
assert!(map.capacity() >= 10);

map.insert(1, 2);
```

```rust
fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self
```



## hashbrown::map::HashMap::with_capacity_and_hasher_in

*Function*

Creates an empty `HashMap` with the specified capacity, using `hash_builder`
to hash the keys. It will be allocated with the given allocator.

The hash map will be able to hold at least `capacity` elements without
reallocating. If `capacity` is 0, the hash map will not allocate.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashMap` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashMap`].

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html

# Examples

```
use hashbrown::HashMap;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut map = HashMap::with_capacity_and_hasher(10, s);
map.insert(1, 2);
```

```rust
fn with_capacity_and_hasher_in(capacity: usize, hash_builder: S, alloc: A) -> Self
```



## hashbrown::map::HashMap::with_hasher

*Function*

Creates an empty `HashMap` which will use the given hash builder to hash
keys.

The hash map is initially created with a capacity of 0, so it will not
allocate until it is first inserted into.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashMap` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashMap`].

The `hash_builder` passed should implement the [`BuildHasher`] trait for
the `HashMap` to be useful, see its documentation for details.

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html
[`BuildHasher`]: https://doc.rust-lang.org/std/hash/trait.BuildHasher.html

# Examples

```
use hashbrown::HashMap;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut map = HashMap::with_hasher(s);
assert_eq!(map.len(), 0);
assert_eq!(map.capacity(), 0);

map.insert(1, 2);
```

```rust
fn with_hasher(hash_builder: S) -> Self
```



## hashbrown::map::HashMap::with_hasher_in

*Function*

Creates an empty `HashMap` which will use the given hash builder to hash
keys. It will be allocated with the given allocator.

The hash map is initially created with a capacity of 0, so it will not allocate until it
is first inserted into.

# HashDoS resistance

The `hash_builder` normally use a fixed key by default and that does
not allow the `HashMap` to be protected against attacks such as [`HashDoS`].
Users who require HashDoS resistance should explicitly use
[`std::collections::hash_map::RandomState`]
as the hasher when creating a [`HashMap`].

[`HashDoS`]: https://en.wikipedia.org/wiki/Collision_attack
[`std::collections::hash_map::RandomState`]: https://doc.rust-lang.org/std/collections/hash_map/struct.RandomState.html

# Examples

```
use hashbrown::HashMap;
use hashbrown::DefaultHashBuilder;

let s = DefaultHashBuilder::default();
let mut map = HashMap::with_hasher(s);
map.insert(1, 2);
```

```rust
fn with_hasher_in(hash_builder: S, alloc: A) -> Self
```



