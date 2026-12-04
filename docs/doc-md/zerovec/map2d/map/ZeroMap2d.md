**zerovec > map2d > map > ZeroMap2d**

# Module: map2d::map::ZeroMap2d

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Obtain a borrowed version of this map
- [`get0`](#get0) - Gets a cursor for `key0`. If `None`, then `key0` is not in the map. If `Some`,
- [`iter0`](#iter0) - Produce an ordered iterator over keys0, which can then be used to get an iterator

---

## zerovec::map2d::map::ZeroMap2d::as_borrowed

*Function*

Obtain a borrowed version of this map

```rust
fn as_borrowed(self: &'a Self) -> ZeroMap2dBorrowed<'a, K0, K1, V>
```



## zerovec::map2d::map::ZeroMap2d::get0

*Function*

Gets a cursor for `key0`. If `None`, then `key0` is not in the map. If `Some`,
then `key0` is in the map, and `key1` can be queried.

```rust
use zerovec::ZeroMap2d;

let mut map = ZeroMap2d::new();
map.insert(&1u32, "one", "foo");
map.insert(&2, "one", "bar");
map.insert(&2, "two", "baz");
assert_eq!(map.get0(&1).unwrap().get1("one").unwrap(), "foo");
assert_eq!(map.get0(&1).unwrap().get1("two"), None);
assert_eq!(map.get0(&2).unwrap().get1("one").unwrap(), "bar");
assert_eq!(map.get0(&2).unwrap().get1("two").unwrap(), "baz");
assert_eq!(map.get0(&3), None);
```

```rust
fn get0<'l>(self: &'l Self, key0: &K0) -> Option<ZeroMap2dCursor<'l, 'a, K0, K1, V>>
```



## zerovec::map2d::map::ZeroMap2d::iter0

*Function*

Produce an ordered iterator over keys0, which can then be used to get an iterator
over keys1 for a particular key0.

# Example

Loop over all elements of a [`ZeroMap2d`]:

```
use zerovec::ZeroMap2d;

let mut map: ZeroMap2d<u16, u16, str> = ZeroMap2d::new();
map.insert(&1, &1, "foo");
map.insert(&2, &3, "bar");
map.insert(&2, &4, "baz");

let mut total_value = 0;

for cursor in map.iter0() {
    for (key1, value) in cursor.iter1() {
        // This code runs for every (key0, key1) pair
        total_value += cursor.key0().as_unsigned_int() as usize;
        total_value += key1.as_unsigned_int() as usize;
        total_value += value.len();
    }
}

assert_eq!(total_value, 22);
```

```rust
fn iter0<'l>(self: &'l Self) -> impl Trait
```



