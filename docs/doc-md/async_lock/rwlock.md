**async_lock > rwlock**

# Module: rwlock

## Contents

**Structs**

- [`RwLock`](#rwlock) - An async reader-writer lock.
- [`RwLockReadGuard`](#rwlockreadguard) - A guard that releases the read lock when dropped.
- [`RwLockReadGuardArc`](#rwlockreadguardarc) - An owned, reference-counting guard that releases the read lock when dropped.
- [`RwLockUpgradableReadGuard`](#rwlockupgradablereadguard) - A guard that releases the upgradable read lock when dropped.
- [`RwLockUpgradableReadGuardArc`](#rwlockupgradablereadguardarc) - An owned, reference-counting guard that releases the upgradable read lock when dropped.
- [`RwLockWriteGuard`](#rwlockwriteguard) - A guard that releases the write lock when dropped.
- [`RwLockWriteGuardArc`](#rwlockwriteguardarc) - An owned, reference-counted guard that releases the write lock when dropped.

---

## async_lock::rwlock::RwLock

*Struct*

An async reader-writer lock.

This type of lock allows multiple readers or one writer at any point in time.

The locking strategy is write-preferring, which means writers are never starved.
Releasing a write lock wakes the next blocked reader and the next blocked writer.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::RwLock;

let lock = RwLock::new(5);

// Multiple read locks can be held at a time.
let r1 = lock.read().await;
let r2 = lock.read().await;
assert_eq!(*r1, 5);
assert_eq!(*r2, 5);
drop((r1, r2));

// Only one write lock can be held at a time.
let mut w = lock.write().await;
*w += 1;
assert_eq!(*w, 6);
# })
```

**Generic Parameters:**
- T

**Methods:**

- `fn new(t: T) -> RwLock<T>` - Creates a new reader-writer lock.
- `fn into_inner(self: Self) -> T` - Unwraps the lock and returns the inner value.
- `fn try_read_arc(self: &Arc<Self>) -> Option<RwLockReadGuardArc<T>>` - Attempts to acquire an an owned, reference-counted read lock.
- `fn read_arc<'a>(self: &'a Arc<Self>) -> ReadArc<'a, T>` - Acquires an owned, reference-counted read lock.
- `fn read_arc_blocking(self: &Arc<Self>) -> RwLockReadGuardArc<T>` - Acquires an owned, reference-counted read lock.
- `fn try_read(self: &Self) -> Option<RwLockReadGuard<T>>` - Attempts to acquire a read lock.
- `fn read(self: &Self) -> Read<T>` - Acquires a read lock.
- `fn read_blocking(self: &Self) -> RwLockReadGuard<T>` - Acquires a read lock.
- `fn try_upgradable_read(self: &Self) -> Option<RwLockUpgradableReadGuard<T>>` - Attempts to acquire a read lock with the possibility to upgrade to a write lock.
- `fn upgradable_read(self: &Self) -> UpgradableRead<T>` - Acquires a read lock with the possibility to upgrade to a write lock.
- `fn upgradable_read_blocking(self: &Self) -> RwLockUpgradableReadGuard<T>` - Attempts to acquire a read lock with the possibility to upgrade to a write lock.
- `fn upgradable_read_arc_blocking(self: &Arc<Self>) -> RwLockUpgradableReadGuardArc<T>` - Attempts to acquire an owned, reference-counted read lock
- `fn try_upgradable_read_arc(self: &Arc<Self>) -> Option<RwLockUpgradableReadGuardArc<T>>` - Attempts to acquire an owned, reference-counted read lock with the possibility to
- `fn upgradable_read_arc<'a>(self: &'a Arc<Self>) -> UpgradableReadArc<'a, T>` - Acquires an owned, reference-counted read lock with the possibility
- `fn try_write(self: &Self) -> Option<RwLockWriteGuard<T>>` - Attempts to acquire a write lock.
- `fn write(self: &Self) -> Write<T>` - Acquires a write lock.
- `fn write_blocking(self: &Self) -> RwLockWriteGuard<T>` - Acquires a write lock.
- `fn try_write_arc(self: &Arc<Self>) -> Option<RwLockWriteGuardArc<T>>` - Attempts to acquire an owned, reference-counted write lock.
- `fn write_arc<'a>(self: &'a Arc<Self>) -> WriteArc<'a, T>` - Acquires an owned, reference-counted write lock.
- `fn write_arc_blocking(self: &Arc<Self>) -> RwLockWriteGuardArc<T>` - Acquires an owned, reference-counted write lock.
- `fn get_mut(self: & mut Self) -> & mut T` - Returns a mutable reference to the inner value.

**Traits:** Sync, Send

**Trait Implementations:**

- **Default**
  - `fn default() -> RwLock<T>`
- **From**
  - `fn from(val: T) -> RwLock<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_lock::rwlock::RwLockReadGuard

*Struct*

A guard that releases the read lock when dropped.

**Generic Parameters:**
- 'a
- T

**Traits:** Send, Sync

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Deref**
  - `fn deref(self: &Self) -> &T`



## async_lock::rwlock::RwLockReadGuardArc

*Struct*

An owned, reference-counting guard that releases the read lock when dropped.

**Generic Parameters:**
- T

**Traits:** Sync, Send

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Deref**
  - `fn deref(self: &Self) -> &T`



## async_lock::rwlock::RwLockUpgradableReadGuard

*Struct*

A guard that releases the upgradable read lock when dropped.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn downgrade(guard: Self) -> RwLockReadGuard<'a, T>` - Downgrades into a regular reader guard.
- `fn try_upgrade(guard: Self) -> Result<RwLockWriteGuard<'a, T>, Self>` - Attempts to upgrade into a write lock.
- `fn upgrade(guard: Self) -> Upgrade<'a, T>` - Upgrades into a write lock.
- `fn upgrade_blocking(guard: Self) -> RwLockWriteGuard<'a, T>` - Upgrades into a write lock.

**Traits:** Sync, Send

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Deref**
  - `fn deref(self: &Self) -> &T`



## async_lock::rwlock::RwLockUpgradableReadGuardArc

*Struct*

An owned, reference-counting guard that releases the upgradable read lock when dropped.

**Generic Parameters:**
- T

**Methods:**

- `fn downgrade(guard: Self) -> RwLockReadGuardArc<T>` - Downgrades into a regular reader guard.
- `fn try_upgrade(guard: Self) -> Result<RwLockWriteGuardArc<T>, Self>` - Attempts to upgrade into a write lock.
- `fn upgrade(guard: Self) -> UpgradeArc<T>` - Upgrades into a write lock.
- `fn upgrade_blocking(guard: Self) -> RwLockWriteGuardArc<T>` - Upgrades into a write lock.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_lock::rwlock::RwLockWriteGuard

*Struct*

A guard that releases the write lock when dropped.

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn downgrade(guard: Self) -> RwLockReadGuard<'a, T>` - Downgrades into a regular reader guard.
- `fn downgrade_to_upgradable(guard: Self) -> RwLockUpgradableReadGuard<'a, T>` - Downgrades into an upgradable reader guard.

**Traits:** Sync, Send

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



## async_lock::rwlock::RwLockWriteGuardArc

*Struct*

An owned, reference-counted guard that releases the write lock when dropped.

**Generic Parameters:**
- T

**Methods:**

- `fn downgrade_to_upgradable(guard: Self) -> RwLockUpgradableReadGuardArc<T>` - Downgrades into an upgradable reader guard.
- `fn downgrade(guard: Self) -> RwLockReadGuardArc<T>` - Downgrades into a regular reader guard.

**Traits:** Send, Sync

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut T`
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



