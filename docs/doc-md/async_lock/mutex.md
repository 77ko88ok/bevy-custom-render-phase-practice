**async_lock > mutex**

# Module: mutex

## Contents

**Structs**

- [`Lock`](#lock) - The future returned by [`Mutex::lock`].
- [`LockArc`](#lockarc) - The future returned by [`Mutex::lock_arc`].
- [`Mutex`](#mutex) - An async mutex.
- [`MutexGuard`](#mutexguard) - A guard that releases the mutex when dropped.
- [`MutexGuardArc`](#mutexguardarc) - An owned guard that releases the mutex when dropped.

---

## async_lock::mutex::Lock

*Struct*

The future returned by [`Mutex::lock`].

**Generic Parameters:**
- 'a
- T

**Traits:** Send, Sync

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::mutex::LockArc

*Struct*

The future returned by [`Mutex::lock_arc`].

**Generic Parameters:**
- T

**Traits:** Send, Sync

**Trait Implementations:**

- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::mutex::Mutex

*Struct*

An async mutex.

The locking mechanism uses eventual fairness to ensure locking will be fair on average without
sacrificing performance. This is done by forcing a fair lock whenever a lock operation is
starved for longer than 0.5 milliseconds.

# Examples

```
# futures_lite::future::block_on(async {
use async_lock::Mutex;

let m = Mutex::new(1);

let mut guard = m.lock().await;
*guard = 2;

assert!(m.try_lock().is_none());
drop(guard);
assert_eq!(*m.try_lock().unwrap(), 2);
# })
```

**Generic Parameters:**
- T

**Methods:**

- `fn lock(self: &Self) -> Lock<T>` - Acquires the mutex.
- `fn lock_blocking(self: &Self) -> MutexGuard<T>` - Acquires the mutex using the blocking strategy.
- `fn try_lock(self: &Self) -> Option<MutexGuard<T>>` - Attempts to acquire the mutex.
- `fn get_mut(self: & mut Self) -> & mut T` - Returns a mutable reference to the underlying data.
- `fn lock_arc(self: &Arc<Self>) -> LockArc<T>` - Acquires the mutex and clones a reference to it.
- `fn lock_arc_blocking(self: &Arc<Self>) -> MutexGuardArc<T>` - Acquires the mutex and clones a reference to it using the blocking strategy.
- `fn try_lock_arc(self: &Arc<Self>) -> Option<MutexGuardArc<T>>` - Attempts to acquire the mutex and clone a reference to it.
- `fn new(data: T) -> Mutex<T>` - Creates a new async mutex.
- `fn into_inner(self: Self) -> T` - Consumes the mutex, returning the underlying data.

**Traits:** Send, Sync

**Trait Implementations:**

- **Default**
  - `fn default() -> Mutex<T>`
- **From**
  - `fn from(val: T) -> Mutex<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## async_lock::mutex::MutexGuard

*Struct*

A guard that releases the mutex when dropped.

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `()`

**Methods:**

- `fn source(guard: &MutexGuard<'a, T>) -> &'a Mutex<T>` - Returns a reference to the mutex a guard came from.

**Traits:** Sync, Send

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut T`
- **Deref**
  - `fn deref(self: &Self) -> &T`



## async_lock::mutex::MutexGuardArc

*Struct*

An owned guard that releases the mutex when dropped.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn source(guard: &Self) -> &Arc<Mutex<T>>` - Returns a reference to the mutex a guard came from.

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



