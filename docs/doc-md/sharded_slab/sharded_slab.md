**sharded_slab**

# Module: sharded_slab

## Contents

**Modules**

- [`implementation`](#implementation) - Notes on `sharded-slab`'s implementation and design.
- [`pool`](#pool) - A lock-free concurrent object pool.

**Structs**

- [`Entry`](#entry) - A handle that allows access to an occupied entry in a [`Slab`].
- [`OwnedEntry`](#ownedentry) - An owned reference to an occupied entry in a [`Slab`].
- [`Slab`](#slab) - A sharded slab.
- [`VacantEntry`](#vacantentry) - A handle to a vacant entry in a [`Slab`].

---

## sharded_slab::Entry

*Struct*

A handle that allows access to an occupied entry in a [`Slab`].

While the guard exists, it indicates to the slab that the item the guard
references is currently being accessed. If the item is removed from the slab
while a guard exists, the removal will be deferred until all guards are
dropped.

**Generic Parameters:**
- 'a
- T
- C

**Methods:**

- `fn key(self: &Self) -> usize` - Returns the key used to access the guard.

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &T) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## sharded_slab::OwnedEntry

*Struct*

An owned reference to an occupied entry in a [`Slab`].

While the guard exists, it indicates to the slab that the item the guard
references is currently being accessed. If the item is removed from the slab
while the guard exists, the  removal will be deferred until all guards are
dropped.

Unlike [`Entry`], which borrows the slab, an `OwnedEntry` clones the [`Arc`]
around the slab. Therefore, it keeps the slab from being dropped until all
such guards have been dropped. This means that an `OwnedEntry` may be held for
an arbitrary lifetime.

# Examples

```
# use sharded_slab::Slab;
use std::sync::Arc;

let slab: Arc<Slab<&'static str>> = Arc::new(Slab::new());
let key = slab.insert("hello world").unwrap();

// Look up the created key, returning an `OwnedEntry`.
let value = slab.clone().get_owned(key).unwrap();

// Now, the original `Arc` clone of the slab may be dropped, but the
// returned `OwnedEntry` can still access the value.
assert_eq!(value, "hello world");
```

Unlike [`Entry`], an `OwnedEntry` may be stored in a struct which must live
for the `'static` lifetime:

```
# use sharded_slab::Slab;
use sharded_slab::OwnedEntry;
use std::sync::Arc;

pub struct MyStruct {
    entry: OwnedEntry<&'static str>,
    // ... other fields ...
}

// Suppose this is some arbitrary function which requires a value that
// lives for the 'static lifetime...
fn function_requiring_static<T: 'static>(t: &T) {
    // ... do something extremely important and interesting ...
}

let slab: Arc<Slab<&'static str>> = Arc::new(Slab::new());
let key = slab.insert("hello world").unwrap();

// Look up the created key, returning an `OwnedEntry`.
let entry = slab.clone().get_owned(key).unwrap();
let my_struct = MyStruct {
    entry,
    // ...
};

// We can use `my_struct` anywhere where it is required to have the
// `'static` lifetime:
function_requiring_static(&my_struct);
```

`OwnedEntry`s may be sent between threads:

```
# use sharded_slab::Slab;
use std::{thread, sync::Arc};

let slab: Arc<Slab<&'static str>> = Arc::new(Slab::new());
let key = slab.insert("hello world").unwrap();

// Look up the created key, returning an `OwnedEntry`.
let value = slab.clone().get_owned(key).unwrap();

thread::spawn(move || {
    assert_eq!(value, "hello world");
    // ...
}).join().unwrap();
```

[`get`]: Slab::get
[`Arc`]: std::sync::Arc

**Generic Parameters:**
- T
- C

**Methods:**

- `fn key(self: &Self) -> usize` - Returns the key used to access this guard

**Traits:** Send, Sync

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &T) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## sharded_slab::Slab

*Struct*

A sharded slab.

See the [crate-level documentation](crate) for details on using this type.

**Generic Parameters:**
- T
- C

**Methods:**

- `fn new() -> Self` - Returns a new slab with the default configuration parameters.
- `fn new_with_config<C>() -> Slab<T, C>` - Returns a new slab with the provided configuration parameters.
- `fn insert(self: &Self, value: T) -> Option<usize>` - Inserts a value into the slab, returning the integer index at which that
- `fn vacant_entry(self: &Self) -> Option<VacantEntry<T, C>>` - Return a handle to a vacant entry allowing for further manipulation.
- `fn remove(self: &Self, idx: usize) -> bool` - Remove the value at the given index in the slab, returning `true` if a
- `fn take(self: &Self, idx: usize) -> Option<T>` - Removes the value associated with the given key from the slab, returning
- `fn get(self: &Self, key: usize) -> Option<Entry<T, C>>` - Return a reference to the value associated with the given key.
- `fn get_owned(self: Arc<Self>, key: usize) -> Option<OwnedEntry<T, C>>` - Return an owned reference to the value at the given index.
- `fn contains(self: &Self, key: usize) -> bool` - Returns `true` if the slab contains a value for the given key.
- `fn unique_iter(self: & mut Self) -> iter::UniqueIter<T, C>` - Returns an iterator over all the items in the slab.

**Traits:** Sync, Send

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## sharded_slab::VacantEntry

*Struct*

A handle to a vacant entry in a [`Slab`].

`VacantEntry` allows constructing values with the key that they will be
assigned to.

# Examples

```
# use sharded_slab::Slab;
let mut slab = Slab::new();

let hello = {
    let entry = slab.vacant_entry().unwrap();
    let key = entry.key();

    entry.insert((key, "hello"));
    key
};

assert_eq!(hello, slab.get(hello).unwrap().0);
assert_eq!("hello", slab.get(hello).unwrap().1);
```

**Generic Parameters:**
- 'a
- T
- C

**Methods:**

- `fn insert(self: Self, val: T)` - Insert a value in the entry.
- `fn key(self: &Self) -> usize` - Return the integer index at which this entry will be inserted.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: implementation

Notes on `sharded-slab`'s implementation and design.

# Design

The sharded slab's design is strongly inspired by the ideas presented by
Leijen, Zorn, and de Moura in [Mimalloc: Free List Sharding in
Action][mimalloc]. In this report, the authors present a novel design for a
memory allocator based on a concept of _free list sharding_.

Memory allocators must keep track of what memory regions are not currently
allocated ("free") in order to provide them to future allocation requests.
The term [_free list_][freelist] refers to a technique for performing this
bookkeeping, where each free block stores a pointer to the next free block,
forming a linked list. The memory allocator keeps a pointer to the most
recently freed block, the _head_ of the free list. To allocate more memory,
the allocator pops from the free list by setting the head pointer to the
next free block of the current head block, and returning the previous head.
To deallocate a block, the block is pushed to the free list by setting its
first word to the current head pointer, and the head pointer is set to point
to the deallocated block. Most implementations of slab allocators backed by
arrays or vectors use a similar technique, where pointers are replaced by
indices into the backing array.

When allocations and deallocations can occur concurrently across threads,
they must synchronize accesses to the free list; either by putting the
entire allocator state inside of a lock, or by using atomic operations to
treat the free list as a lock-free structure (such as a [Treiber stack]). In
both cases, there is a significant performance cost — even when the free
list is lock-free, it is likely that a noticeable amount of time will be
spent in compare-and-swap loops. Ideally, the global synchronzation point
created by the single global free list could be avoided as much as possible.

The approach presented by Leijen, Zorn, and de Moura is to introduce
sharding and thus increase the granularity of synchronization significantly.
In mimalloc, the heap is _sharded_ so that each thread has its own
thread-local heap. Objects are always allocated from the local heap of the
thread where the allocation is performed. Because allocations are always
done from a thread's local heap, they need not be synchronized.

However, since objects can move between threads before being deallocated,
_deallocations_ may still occur concurrently. Therefore, Leijen et al.
introduce a concept of _local_ and _global_ free lists. When an object is
deallocated on the same thread it was originally allocated on, it is placed
on the local free list; if it is deallocated on another thread, it goes on
the global free list for the heap of the thread from which it originated. To
allocate, the local free list is used first; if it is empty, the entire
global free list is popped onto the local free list. Since the local free
list is only ever accessed by the thread it belongs to, it does not require
synchronization at all, and because the global free list is popped from
infrequently, the cost of synchronization has a reduced impact. A majority
of allocations can occur without any synchronization at all; and
deallocations only require synchronization when an object has left its
parent thread (a relatively uncommon case).

[mimalloc]: https://www.microsoft.com/en-us/research/uploads/prod/2019/06/mimalloc-tr-v1.pdf
[freelist]: https://en.wikipedia.org/wiki/Free_list
[Treiber stack]: https://en.wikipedia.org/wiki/Treiber_stack

# Implementation

A slab is represented as an array of [`MAX_THREADS`] _shards_. A shard
consists of a vector of one or more _pages_ plus associated metadata.
Finally, a page consists of an array of _slots_, head indices for the local
and remote free lists.

```text
┌─────────────┐
│ shard 1     │
│             │    ┌─────────────┐        ┌────────┐
│ pages───────┼───▶│ page 1      │        │        │
├─────────────┤    ├─────────────┤  ┌────▶│  next──┼─┐
│ shard 2     │    │ page 2      │  │     ├────────┤ │
├─────────────┤    │             │  │     │XXXXXXXX│ │
│ shard 3     │    │ local_head──┼──┘     ├────────┤ │
└─────────────┘    │ remote_head─┼──┐     │        │◀┘
      ...          ├─────────────┤  │     │  next──┼─┐
┌─────────────┐    │ page 3      │  │     ├────────┤ │
│ shard n     │    └─────────────┘  │     │XXXXXXXX│ │
└─────────────┘          ...        │     ├────────┤ │
                   ┌─────────────┐  │     │XXXXXXXX│ │
                   │ page n      │  │     ├────────┤ │
                   └─────────────┘  │     │        │◀┘
                                    └────▶│  next──┼───▶  ...
                                          ├────────┤
                                          │XXXXXXXX│
                                          └────────┘
```


The size of the first page in a shard is always a power of two, and every
subsequent page added after the first is twice as large as the page that
preceeds it.

```text

pg.
┌───┐   ┌─┬─┐
│ 0 │───▶ │ │
├───┤   ├─┼─┼─┬─┐
│ 1 │───▶ │ │ │ │
├───┤   ├─┼─┼─┼─┼─┬─┬─┬─┐
│ 2 │───▶ │ │ │ │ │ │ │ │
├───┤   ├─┼─┼─┼─┼─┼─┼─┼─┼─┬─┬─┬─┬─┬─┬─┬─┐
│ 3 │───▶ │ │ │ │ │ │ │ │ │ │ │ │ │ │ │ │
└───┘   └─┴─┴─┴─┴─┴─┴─┴─┴─┴─┴─┴─┴─┴─┴─┴─┘
```

When searching for a free slot, the smallest page is searched first, and if
it is full, the search proceeds to the next page until either a free slot is
found or all available pages have been searched. If all available pages have
been searched and the maximum number of pages has not yet been reached, a
new page is then allocated.

Since every page is twice as large as the previous page, and all page sizes
are powers of two, we can determine the page index that contains a given
address by shifting the address down by the smallest page size and
looking at how many twos places necessary to represent that number,
telling us what power of two page size it fits inside of. We can
determine the number of twos places by counting the number of leading
zeros (unused twos places) in the number's binary representation, and
subtracting that count from the total number of bits in a word.

The formula for determining the page number that contains an offset is thus:

```rust,ignore
WIDTH - ((offset + INITIAL_PAGE_SIZE) >> INDEX_SHIFT).leading_zeros()
```

where `WIDTH` is the number of bits in a `usize`, and `INDEX_SHIFT` is

```rust,ignore
INITIAL_PAGE_SIZE.trailing_zeros() + 1;
```

[`MAX_THREADS`]: https://docs.rs/sharded-slab/latest/sharded_slab/trait.Config.html#associatedconstant.MAX_THREADS



## Module: pool

A lock-free concurrent object pool.

See the [`Pool` type's documentation][pool] for details on the object pool API and how
it differs from the [`Slab`] API.

[pool]: ../struct.Pool.html
[`Slab`]: ../struct.Slab.html



