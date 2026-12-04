**sharded_slab > pool > Pool**

# Module: pool::Pool

## Contents

**Functions**

- [`clear`](#clear) - Remove the value using the storage associated with the given key from the pool, returning
- [`create`](#create) - Creates a new object in the pool, returning an [`RefMut`] guard that
- [`create_owned`](#create_owned) - Creates a new object in the pool, returning an [`OwnedRefMut`] guard that
- [`get`](#get) - Return a borrowed reference to the value associated with the given key.

---

## sharded_slab::pool::Pool::clear

*Function*

Remove the value using the storage associated with the given key from the pool, returning
`true` if the value was removed.

This method does _not_ block the current thread until the value can be
cleared. Instead, if another thread is currently accessing that value, this marks it to be
cleared by that thread when it is done accessing that value.

# Examples

```rust
# use sharded_slab::Pool;
let pool: Pool<String> = Pool::new();

// Check out an item from the pool.
let mut item = pool.create().unwrap();
let key = item.key();
item.push_str("hello world");
drop(item);

assert_eq!(pool.get(key).unwrap(), String::from("hello world"));

pool.clear(key);
assert!(pool.get(key).is_none());
```

```
# use sharded_slab::Pool;
let pool: Pool<String> = Pool::new();

let key = pool.create_with(|item| item.push_str("Hello world!")).unwrap();

// Clearing a key that doesn't exist in the `Pool` will return `false`
assert_eq!(pool.clear(key + 69420), false);

// Clearing a key that does exist returns `true`
assert!(pool.clear(key));

// Clearing a key that has previously been cleared will return `false`
assert_eq!(pool.clear(key), false);
```
[`clear`]: #method.clear

```rust
fn clear(self: &Self, key: usize) -> bool
```



## sharded_slab::pool::Pool::create

*Function*

Creates a new object in the pool, returning an [`RefMut`] guard that
may be used to mutate the new object.

If this function returns `None`, then the shard for the current thread is full and no items
can be added until some are removed, or the maximum number of shards has been reached.

# Examples
```rust
# use sharded_slab::Pool;
# use std::thread;
let pool: Pool<String> = Pool::new();

// Create a new pooled item, returning a guard that allows mutable
// access to the new item.
let mut item = pool.create().unwrap();
// Return a key that allows indexing the created item once the guard
// has been dropped.
let key = item.key();

// Mutate the item.
item.push_str("Hello");
// Drop the guard, releasing mutable access to the new item.
drop(item);

/// Other threads may now (immutably) access the item using the returned key.
thread::spawn(move || {
   assert_eq!(pool.get(key).unwrap(), String::from("Hello"));
}).join().unwrap();
```

[`RefMut`]: crate::pool::RefMut

```rust
fn create(self: &Self) -> Option<RefMut<T, C>>
```



## sharded_slab::pool::Pool::create_owned

*Function*

Creates a new object in the pool, returning an [`OwnedRefMut`] guard that
may be used to mutate the new object.

If this function returns `None`, then the shard for the current thread
is full and no items can be added until some are removed, or the maximum
number of shards has been reached.

Unlike [`create`], which borrows the pool, this method _clones_ the `Arc`
around the pool if a value exists for the given key. This means that the
returned [`OwnedRefMut`] can be held for an arbitrary lifetime. However,
this method requires that the pool itself be wrapped in an `Arc`.

An `OwnedRefMut<T>` functions more or less identically to an owned
`Box<T>`: it can be passed to functions, stored in structure fields, and
borrowed mutably or immutably, and can be owned for arbitrary lifetimes.
The difference is that, unlike a `Box<T>`, the memory allocation for the
`T` lives in the `Pool`; when an `OwnedRefMut` is created, it may reuse
memory that was allocated for a previous pooled object that has been
cleared. Additionally, the `OwnedRefMut` may be [downgraded] to an
[`OwnedRef`] which may be shared freely, essentially turning the `Box`
into an `Arc`.

# Examples

```rust
# use sharded_slab::Pool;
# use std::thread;
use std::sync::Arc;

let pool: Arc<Pool<String>> = Arc::new(Pool::new());

// Create a new pooled item, returning an owned guard that allows mutable
// access to the new item.
let mut item = pool.clone().create_owned().unwrap();
// Return a key that allows indexing the created item once the guard
// has been dropped.
let key = item.key();

// Mutate the item.
item.push_str("Hello");
// Drop the guard, releasing mutable access to the new item.
drop(item);

/// Other threads may now (immutably) access the item using the returned key.
thread::spawn(move || {
   assert_eq!(pool.get(key).unwrap(), String::from("Hello"));
}).join().unwrap();
```

```rust
# use sharded_slab::Pool;
use std::sync::Arc;

let pool: Arc<Pool<String>> = Arc::new(Pool::new());

// Create a new item, returning an owned, mutable guard.
let mut value = pool.clone().create_owned().unwrap();

// Now, the original `Arc` clone of the pool may be dropped, but the
// returned `OwnedRefMut` can still access the value.
drop(pool);

value.push_str("hello world");
assert_eq!(value, String::from("hello world"));
```

Unlike [`RefMut`], an `OwnedRefMut` may be stored in a struct which must live
for the `'static` lifetime:

```
# use sharded_slab::Pool;
use sharded_slab::pool::OwnedRefMut;
use std::sync::Arc;

pub struct MyStruct {
    pool_ref: OwnedRefMut<String>,
    // ... other fields ...
}

// Suppose this is some arbitrary function which requires a value that
// lives for the 'static lifetime...
fn function_requiring_static<T: 'static>(t: &T) {
    // ... do something extremely important and interesting ...
}

let pool: Arc<Pool<String>> = Arc::new(Pool::new());

// Create a new item, returning a mutable owned reference.
let pool_ref = pool.clone().create_owned().unwrap();

let my_struct = MyStruct {
    pool_ref,
    // ...
};

// We can use `my_struct` anywhere where it is required to have the
// `'static` lifetime:
function_requiring_static(&my_struct);
```

`OwnedRefMut`s may be sent between threads:

```
# use sharded_slab::Pool;
use std::{thread, sync::Arc};

let pool: Arc<Pool<String>> = Arc::new(Pool::new());

let mut value = pool.clone().create_owned().unwrap();
let key = value.key();

thread::spawn(move || {
    value.push_str("hello world");
    // ...
}).join().unwrap();

// Once the `OwnedRefMut` has been dropped by the other thread, we may
// now access the value immutably on this thread.

assert_eq!(pool.get(key).unwrap(), String::from("hello world"));
```

Downgrading from a mutable to an immutable reference:

```
# use sharded_slab::Pool;
use std::{thread, sync::Arc};

let pool: Arc<Pool<String>> = Arc::new(Pool::new());

let mut value = pool.clone().create_owned().unwrap();
let key = value.key();
value.push_str("hello world");

// Downgrade the mutable owned ref to an immutable owned ref.
let value = value.downgrade();

// Once the `OwnedRefMut` has been downgraded, other threads may
// immutably access the pooled value:
thread::spawn(move || {
    assert_eq!(pool.get(key).unwrap(), String::from("hello world"));
}).join().unwrap();

// This thread can still access the pooled value through the
// immutable owned ref:
assert_eq!(value, String::from("hello world"));
```

[`create`]: Pool::create
[`OwnedRef`]: crate::pool::OwnedRef
[`RefMut`]: crate::pool::RefMut
[`OwnedRefMut`]: crate::pool::OwnedRefMut
[downgraded]: crate::pool::OwnedRefMut::downgrade

```rust
fn create_owned(self: Arc<Self>) -> Option<OwnedRefMut<T, C>>
```



## sharded_slab::pool::Pool::get

*Function*

Return a borrowed reference to the value associated with the given key.

If the pool does not contain a value for the given key, `None` is returned instead.

# Examples

```rust
# use sharded_slab::Pool;
let pool: Pool<String> = Pool::new();
let key = pool.create_with(|item| item.push_str("hello world")).unwrap();

assert_eq!(pool.get(key).unwrap(), String::from("hello world"));
assert!(pool.get(12345).is_none());
```

```rust
fn get(self: &Self, key: usize) -> Option<Ref<T, C>>
```



