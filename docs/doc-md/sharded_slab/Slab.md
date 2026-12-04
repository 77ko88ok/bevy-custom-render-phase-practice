**sharded_slab > Slab**

# Module: Slab

## Contents

**Functions**

- [`get`](#get) - Return a reference to the value associated with the given key.
- [`insert`](#insert) - Inserts a value into the slab, returning the integer index at which that
- [`remove`](#remove) - Remove the value at the given index in the slab, returning `true` if a
- [`take`](#take) - Removes the value associated with the given key from the slab, returning

---

## sharded_slab::Slab::get

*Function*

Return a reference to the value associated with the given key.

If the slab does not contain a value for the given key, or if the
maximum number of concurrent references to the slot has been reached,
`None` is returned instead.

# Examples

```rust
let slab = sharded_slab::Slab::new();
let key = slab.insert("hello world").unwrap();

assert_eq!(slab.get(key).unwrap(), "hello world");
assert!(slab.get(12345).is_none());
```

```rust
fn get(self: &Self, key: usize) -> Option<Entry<T, C>>
```



## sharded_slab::Slab::insert

*Function*

Inserts a value into the slab, returning the integer index at which that
value was inserted. This index can then be used to access the entry.

If this function returns `None`, then the shard for the current thread
is full and no items can be added until some are removed, or the maximum
number of shards has been reached.

# Examples
```rust
# use sharded_slab::Slab;
let slab = Slab::new();

let key = slab.insert("hello world").unwrap();
assert_eq!(slab.get(key).unwrap(), "hello world");
```

```rust
fn insert(self: &Self, value: T) -> Option<usize>
```



## sharded_slab::Slab::remove

*Function*

Remove the value at the given index in the slab, returning `true` if a
value was removed.

Unlike [`take`], this method does _not_ block the current thread until
the value can be removed. Instead, if another thread is currently
accessing that value, this marks it to be removed by that thread when it
finishes accessing the value.

# Examples

```rust
let slab = sharded_slab::Slab::new();
let key = slab.insert("hello world").unwrap();

// Remove the item from the slab.
assert!(slab.remove(key));

// Now, the slot is empty.
assert!(!slab.contains(key));
```

```rust
use std::sync::Arc;

let slab = Arc::new(sharded_slab::Slab::new());
let key = slab.insert("hello world").unwrap();

let slab2 = slab.clone();
let thread2 = std::thread::spawn(move || {
    // Depending on when this thread begins executing, the item may
    // or may not have already been removed...
    if let Some(item) = slab2.get(key) {
        assert_eq!(item, "hello world");
    }
});

// The item will be removed by thread2 when it finishes accessing it.
assert!(slab.remove(key));

thread2.join().unwrap();
assert!(!slab.contains(key));
```
[`take`]: Slab::take

```rust
fn remove(self: &Self, idx: usize) -> bool
```



## sharded_slab::Slab::take

*Function*

Removes the value associated with the given key from the slab, returning
it.

If the slab does not contain a value for that key, `None` is returned
instead.

If the value associated with the given key is currently being
accessed by another thread, this method will block the current thread
until the item is no longer accessed. If this is not desired, use
[`remove`] instead.

**Note**: This method blocks the calling thread by spinning until the
currently outstanding references are released. Spinning for long periods
of time can result in high CPU time and power consumption. Therefore,
`take` should only be called when other references to the slot are
expected to be dropped soon (e.g., when all accesses are relatively
short).

# Examples

```rust
let slab = sharded_slab::Slab::new();
let key = slab.insert("hello world").unwrap();

// Remove the item from the slab, returning it.
assert_eq!(slab.take(key), Some("hello world"));

// Now, the slot is empty.
assert!(!slab.contains(key));
```

```rust
use std::sync::Arc;

let slab = Arc::new(sharded_slab::Slab::new());
let key = slab.insert("hello world").unwrap();

let slab2 = slab.clone();
let thread2 = std::thread::spawn(move || {
    // Depending on when this thread begins executing, the item may
    // or may not have already been removed...
    if let Some(item) = slab2.get(key) {
        assert_eq!(item, "hello world");
    }
});

// The item will only be removed when the other thread finishes
// accessing it.
assert_eq!(slab.take(key), Some("hello world"));

thread2.join().unwrap();
assert!(!slab.contains(key));
```
[`remove`]: Slab::remove

```rust
fn take(self: &Self, idx: usize) -> Option<T>
```



