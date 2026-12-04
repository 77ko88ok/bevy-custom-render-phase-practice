**async_lock > rwlock > RwLock**

# Module: rwlock::RwLock

## Contents

**Functions**

- [`read`](#read) - Acquires a read lock.
- [`read_arc`](#read_arc) - Acquires an owned, reference-counted read lock.
- [`upgradable_read`](#upgradable_read) - Acquires a read lock with the possibility to upgrade to a write lock.
- [`upgradable_read_arc`](#upgradable_read_arc) - Acquires an owned, reference-counted read lock with the possibility
- [`write`](#write) - Acquires a write lock.
- [`write_arc`](#write_arc) - Acquires an owned, reference-counted write lock.

---

## async_lock::rwlock::RwLock::read

*Function*

Acquires a read lock.

Returns a guard that releases the lock when dropped.

Note that attempts to acquire a read lock will block if there are also concurrent attempts
to acquire a write lock.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::RwLock;

let lock = RwLock::new(1);

let reader = lock.read().await;
assert_eq!(*reader, 1);

assert!(lock.try_read().is_some());
# })
```

```rust
fn read(self: &Self) -> Read<T>
```



## async_lock::rwlock::RwLock::read_arc

*Function*

Acquires an owned, reference-counted read lock.

Returns a guard that releases the lock when dropped.

Note that attempts to acquire a read lock will block if there are also concurrent attempts
to acquire a write lock.

# Examples

```
# futures_lite::future::block_on(async {
use std::sync::Arc;
use async_lock::RwLock;

let lock = Arc::new(RwLock::new(1));

let reader = lock.read_arc().await;
assert_eq!(*reader, 1);

assert!(lock.try_read_arc().is_some());
# })
```

```rust
fn read_arc<'a>(self: &'a Arc<Self>) -> ReadArc<'a, T>
```



## async_lock::rwlock::RwLock::upgradable_read

*Function*

Acquires a read lock with the possibility to upgrade to a write lock.

Returns a guard that releases the lock when dropped.

Upgradable read lock reserves the right to be upgraded to a write lock, which means there
can be at most one upgradable read lock at a time.

Note that attempts to acquire an upgradable read lock will block if there are concurrent
attempts to acquire another upgradable read lock or a write lock.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::{RwLock, RwLockUpgradableReadGuard};

let lock = RwLock::new(1);

let reader = lock.upgradable_read().await;
assert_eq!(*reader, 1);
assert_eq!(*lock.try_read().unwrap(), 1);

let mut writer = RwLockUpgradableReadGuard::upgrade(reader).await;
*writer = 2;
# })
```

```rust
fn upgradable_read(self: &Self) -> UpgradableRead<T>
```



## async_lock::rwlock::RwLock::upgradable_read_arc

*Function*

Acquires an owned, reference-counted read lock with the possibility
to upgrade to a write lock.

Returns a guard that releases the lock when dropped.

Upgradable read lock reserves the right to be upgraded to a write lock, which means there
can be at most one upgradable read lock at a time.

Note that attempts to acquire an upgradable read lock will block if there are concurrent
attempts to acquire another upgradable read lock or a write lock.

# Examples

```
# futures_lite::future::block_on(async {
use std::sync::Arc;
use async_lock::{RwLock, RwLockUpgradableReadGuardArc};

let lock = Arc::new(RwLock::new(1));

let reader = lock.upgradable_read_arc().await;
assert_eq!(*reader, 1);
assert_eq!(*lock.try_read_arc().unwrap(), 1);

let mut writer = RwLockUpgradableReadGuardArc::upgrade(reader).await;
*writer = 2;
# })
```

```rust
fn upgradable_read_arc<'a>(self: &'a Arc<Self>) -> UpgradableReadArc<'a, T>
```



## async_lock::rwlock::RwLock::write

*Function*

Acquires a write lock.

Returns a guard that releases the lock when dropped.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::RwLock;

let lock = RwLock::new(1);

let writer = lock.write().await;
assert!(lock.try_read().is_none());
# })
```

```rust
fn write(self: &Self) -> Write<T>
```



## async_lock::rwlock::RwLock::write_arc

*Function*

Acquires an owned, reference-counted write lock.

Returns a guard that releases the lock when dropped.

# Examples

```
# futures_lite::future::block_on(async {
use std::sync::Arc;
use async_lock::RwLock;

let lock = Arc::new(RwLock::new(1));

let writer = lock.write_arc().await;
assert!(lock.try_read_arc().is_none());
# })
```

```rust
fn write_arc<'a>(self: &'a Arc<Self>) -> WriteArc<'a, T>
```



