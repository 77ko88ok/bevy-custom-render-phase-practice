**crossbeam_utils > sync > sharded_lock**

# Module: sync::sharded_lock

## Contents

**Structs**

- [`ShardedLock`](#shardedlock) - A sharded reader-writer lock.
- [`ShardedLockReadGuard`](#shardedlockreadguard) - A guard used to release the shared read access of a [`ShardedLock`] when dropped.
- [`ShardedLockWriteGuard`](#shardedlockwriteguard) - A guard used to release the exclusive write access of a [`ShardedLock`] when dropped.

---

## crossbeam_utils::sync::sharded_lock::ShardedLock

*Struct*

A sharded reader-writer lock.

This lock is equivalent to [`RwLock`], except read operations are faster and write operations
are slower.

A `ShardedLock` is internally made of a list of *shards*, each being a [`RwLock`] occupying a
single cache line. Read operations will pick one of the shards depending on the current thread
and lock it. Write operations need to lock all shards in succession.

By splitting the lock into shards, concurrent read operations will in most cases choose
different shards and thus update different cache lines, which is good for scalability. However,
write operations need to do more work and are therefore slower than usual.

The priority policy of the lock is dependent on the underlying operating system's
implementation, and this type does not guarantee that any particular policy will be used.

# Poisoning

A `ShardedLock`, like [`RwLock`], will become poisoned on a panic. Note that it may only be
poisoned if a panic occurs while a write operation is in progress. If a panic occurs in any
read operation, the lock will not be poisoned.

# Examples

```
use crossbeam_utils::sync::ShardedLock;

let lock = ShardedLock::new(5);

// Any number of read locks can be held at once.
{
    let r1 = lock.read().unwrap();
    let r2 = lock.read().unwrap();
    assert_eq!(*r1, 5);
    assert_eq!(*r2, 5);
} // Read locks are dropped at this point.

// However, only one write lock may be held.
{
    let mut w = lock.write().unwrap();
    *w += 1;
    assert_eq!(*w, 6);
} // Write lock is dropped here.
```

[`RwLock`]: std::sync::RwLock

**Generic Parameters:**
- T

**Methods:**

- `fn is_poisoned(self: &Self) -> bool` - Returns `true` if the lock is poisoned.
- `fn get_mut(self: & mut Self) -> LockResult<& mut T>` - Returns a mutable reference to the underlying data.
- `fn try_read(self: &Self) -> TryLockResult<ShardedLockReadGuard<T>>` - Attempts to acquire this lock with shared read access.
- `fn read(self: &Self) -> LockResult<ShardedLockReadGuard<T>>` - Locks with shared read access, blocking the current thread until it can be acquired.
- `fn try_write(self: &Self) -> TryLockResult<ShardedLockWriteGuard<T>>` - Attempts to acquire this lock with exclusive write access.
- `fn write(self: &Self) -> LockResult<ShardedLockWriteGuard<T>>` - Locks with exclusive write access, blocking the current thread until it can be acquired.
- `fn new(value: T) -> ShardedLock<T>` - Creates a new sharded reader-writer lock.
- `fn into_inner(self: Self) -> LockResult<T>` - Consumes this lock, returning the underlying data.

**Traits:** Sync, Send

**Trait Implementations:**

- **From**
  - `fn from(t: T) -> Self`
- **Default**
  - `fn default() -> ShardedLock<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## crossbeam_utils::sync::sharded_lock::ShardedLockReadGuard

*Struct*

A guard used to release the shared read access of a [`ShardedLock`] when dropped.

**Generic Parameters:**
- 'a
- T

**Traits:** Sync

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &T`



## crossbeam_utils::sync::sharded_lock::ShardedLockWriteGuard

*Struct*

A guard used to release the exclusive write access of a [`ShardedLock`] when dropped.

**Generic Parameters:**
- 'a
- T

**Traits:** Sync

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut T`
- **Deref**
  - `fn deref(self: &Self) -> &T`



