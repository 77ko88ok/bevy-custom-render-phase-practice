**zerovec > map > map > ZeroMap**

# Module: map::map::ZeroMap

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Obtain a borrowed version of this map
- [`get_copied`](#get_copied) - For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`.
- [`iter`](#iter) - Produce an ordered iterator over key-value pairs

---

## zerovec::map::map::ZeroMap::as_borrowed

*Function*

Obtain a borrowed version of this map

```rust
fn as_borrowed(self: &'a Self) -> ZeroMapBorrowed<'a, K, V>
```



## zerovec::map::map::ZeroMap::get_copied

*Function*

For cases when `V` is fixed-size, obtain a direct copy of `V` instead of `V::ULE`.

# Examples

```rust
use zerovec::ZeroMap;

let mut map = ZeroMap::new();
map.insert(&1, &'a');
map.insert(&2, &'b');
assert_eq!(map.get_copied(&1), Some('a'));
assert_eq!(map.get_copied(&3), None);

```rust
fn get_copied(self: &Self, key: &K) -> Option<V>
```



## zerovec::map::map::ZeroMap::iter

*Function*

Produce an ordered iterator over key-value pairs

```rust
fn iter<'b>(self: &'b Self) -> impl Trait
```



