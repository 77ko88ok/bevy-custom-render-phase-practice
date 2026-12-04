**async_lock > semaphore**

# Module: semaphore

## Contents

**Structs**

- [`Acquire`](#acquire) - The future returned by [`Semaphore::acquire`].
- [`AcquireArc`](#acquirearc) - The future returned by [`Semaphore::acquire_arc`].
- [`Semaphore`](#semaphore) - A counter for limiting the number of concurrent operations.
- [`SemaphoreGuard`](#semaphoreguard) - A guard that releases the acquired permit.
- [`SemaphoreGuardArc`](#semaphoreguardarc) - An owned guard that releases the acquired permit.

---

## async_lock::semaphore::Acquire

*Struct*

The future returned by [`Semaphore::acquire`].

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::semaphore::AcquireArc

*Struct*

The future returned by [`Semaphore::acquire_arc`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::semaphore::Semaphore

*Struct*

A counter for limiting the number of concurrent operations.

**Methods:**

- `fn new(n: usize) -> Semaphore` - Creates a new semaphore with a limit of `n` concurrent operations.
- `fn try_acquire(self: &Self) -> Option<SemaphoreGuard>` - Attempts to get a permit for a concurrent operation.
- `fn acquire(self: &Self) -> Acquire` - Waits for a permit for a concurrent operation.
- `fn acquire_blocking(self: &Self) -> SemaphoreGuard` - Waits for a permit for a concurrent operation.
- `fn try_acquire_arc(self: &Arc<Self>) -> Option<SemaphoreGuardArc>` - Attempts to get an owned permit for a concurrent operation.
- `fn acquire_arc(self: &Arc<Self>) -> AcquireArc` - Waits for an owned permit for a concurrent operation.
- `fn acquire_arc_blocking(self: &Arc<Self>) -> SemaphoreGuardArc` - Waits for an owned permit for a concurrent operation.
- `fn add_permits(self: &Self, n: usize)` - Adds `n` additional permits to the semaphore.
- `fn available_permits(self: &Self) -> usize` - Returns the current number of available permits.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_lock::semaphore::SemaphoreGuard

*Struct*

A guard that releases the acquired permit.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn forget(self: Self)` - Drops the guard _without_ releasing the acquired permit.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_lock::semaphore::SemaphoreGuardArc

*Struct*

An owned guard that releases the acquired permit.

**Tuple Struct**: `()`

**Methods:**

- `fn forget(self: Self)` - Drops the guard _without_ releasing the acquired permit.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



