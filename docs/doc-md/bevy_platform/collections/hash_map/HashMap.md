**bevy_platform > collections > hash_map > HashMap**

# Module: collections::hash_map::HashMap

## Contents

**Functions**

- [`get_disjoint_key_value_mut`](#get_disjoint_key_value_mut) - Attempts to get mutable references to `N` values in the map at once, with immutable
- [`get_disjoint_mut`](#get_disjoint_mut) - Attempts to get mutable references to `N` values in the map at once.

---

## bevy_platform::collections::hash_map::HashMap::get_disjoint_key_value_mut

*Function*

Attempts to get mutable references to `N` values in the map at once, with immutable
references to the corresponding keys.

Refer to [`get_disjoint_key_value_mut`](hb::HashMap::get_disjoint_key_value_mut) for further details.

# Examples

```rust
# use bevy_platform::collections::HashMap;
let mut map = HashMap::new();

map.insert("foo", 0);
map.insert("bar", 1);
map.insert("baz", 2);

let result = map.get_disjoint_key_value_mut(["foo", "bar"]);

assert_eq!(result, [Some((&"foo", &mut 0)), Some((&"bar", &mut 1))]);
```

```rust
fn get_disjoint_key_value_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<(&K, & mut V)>; N]
```



## bevy_platform::collections::hash_map::HashMap::get_disjoint_mut

*Function*

Attempts to get mutable references to `N` values in the map at once.

Refer to [`get_disjoint_mut`](hb::HashMap::get_disjoint_mut) for further details.

# Examples

```rust
# use bevy_platform::collections::HashMap;
let mut map = HashMap::new();

map.insert("foo", 0);
map.insert("bar", 1);
map.insert("baz", 2);

let result = map.get_disjoint_mut(["foo", "bar"]);

assert_eq!(result, [Some(&mut 0), Some(&mut 1)]);
```

```rust
fn get_disjoint_mut<Q, const N>(self: & mut Self, ks: [&Q; N]) -> [Option<& mut V>; N]
```



