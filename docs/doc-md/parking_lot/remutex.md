**parking_lot > remutex**

# Module: remutex

## Contents

**Structs**

- [`RawThreadId`](#rawthreadid) - Implementation of the `GetThreadId` trait for `lock_api::ReentrantMutex`.

**Functions**

- [`const_reentrant_mutex`](#const_reentrant_mutex) - Creates a new reentrant mutex in an unlocked state ready for use.

**Type Aliases**

- [`MappedReentrantMutexGuard`](#mappedreentrantmutexguard) - An RAII mutex guard returned by `ReentrantMutexGuard::map`, which can point to a
- [`ReentrantMutex`](#reentrantmutex) - A mutex which can be recursively locked by a single thread.
- [`ReentrantMutexGuard`](#reentrantmutexguard) - An RAII implementation of a "scoped lock" of a reentrant mutex. When this structure

---

## parking_lot::remutex::MappedReentrantMutexGuard

*Type Alias*: `lock_api::MappedReentrantMutexGuard<'a, crate::raw_mutex::RawMutex, RawThreadId, T>`

An RAII mutex guard returned by `ReentrantMutexGuard::map`, which can point to a
subfield of the protected data.

The main difference between `MappedReentrantMutexGuard` and `ReentrantMutexGuard` is that the
former doesn't support temporarily unlocking and re-locking, since that
could introduce soundness issues if the locked object is modified by another
thread.



## parking_lot::remutex::RawThreadId

*Struct*

Implementation of the `GetThreadId` trait for `lock_api::ReentrantMutex`.

**Unit Struct**

**Trait Implementations:**

- **GetThreadId**
  - `fn nonzero_thread_id(self: &Self) -> NonZeroUsize`



## parking_lot::remutex::ReentrantMutex

*Type Alias*: `lock_api::ReentrantMutex<crate::raw_mutex::RawMutex, RawThreadId, T>`

A mutex which can be recursively locked by a single thread.

This type is identical to `Mutex` except for the following points:

- Locking multiple times from the same thread will work correctly instead of
  deadlocking.
- `ReentrantMutexGuard` does not give mutable references to the locked data.
  Use a `RefCell` if you need this.

See [`Mutex`](crate::Mutex) for more details about the underlying mutex
primitive.



## parking_lot::remutex::ReentrantMutexGuard

*Type Alias*: `lock_api::ReentrantMutexGuard<'a, crate::raw_mutex::RawMutex, RawThreadId, T>`

An RAII implementation of a "scoped lock" of a reentrant mutex. When this structure
is dropped (falls out of scope), the lock will be unlocked.

The data protected by the mutex can be accessed through this guard via its
`Deref` implementation.



## parking_lot::remutex::const_reentrant_mutex

*Function*

Creates a new reentrant mutex in an unlocked state ready for use.

This allows creating a reentrant mutex in a constant context on stable Rust.

```rust
fn const_reentrant_mutex<T>(val: T) -> ReentrantMutex<T>
```



