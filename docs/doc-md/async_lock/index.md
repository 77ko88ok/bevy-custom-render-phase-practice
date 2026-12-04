# async_lock

Async synchronization primitives.

This crate provides the following primitives:

* [`Barrier`] - enables tasks to synchronize all together at the same time.
* [`Mutex`] - a mutual exclusion lock.
* [`OnceCell`] - a memory location that can be written to at most once.
* [`RwLock`] - a reader-writer lock, allowing any number of readers or a single writer.
* [`Semaphore`] - limits the number of concurrent operations.

## Relationship with `std::sync`

In general, you should consider using [`std::sync`] types over types from this crate.

There are two primary use cases for types from this crate:

- You need to use a synchronization primitive in a `no_std` environment.
- You need to hold a lock across an `.await` point.
  (Holding an [`std::sync`] lock guard across an `.await` will make your future non-`Send`,
  and is also highly likely to cause deadlocks.)

If you already use `libstd` and you aren't holding locks across await points (there is a
Clippy lint called [`await_holding_lock`] that emits warnings for this scenario), you should
consider [`std::sync`] instead of this crate. Those types are optimized for the currently
running operating system, are less complex and are generally much faster.

In contrast, `async-lock`'s notification system uses `std::sync::Mutex` under the hood if
the `std` feature is enabled, and will fall back to a significantly slower strategy if it is
not. So, there are few cases where `async-lock` is a win for performance over [`std::sync`].

[`std::sync`]: https://doc.rust-lang.org/std/sync/index.html
[`await_holding_lock`]: https://rust-lang.github.io/rust-clippy/stable/index.html#/await_holding_lock

## Modules

### [`async_lock`](async_lock.md)

*1 module*

### [`barrier`](barrier.md)

*3 structs*

### [`barrier::Barrier`](barrier/Barrier.md)

*1 function*

### [`mutex`](mutex.md)

*5 structs*

### [`mutex::Mutex`](mutex/Mutex.md)

*2 functions*

### [`once_cell`](once_cell.md)

*1 struct*

### [`once_cell::OnceCell`](once_cell/OnceCell.md)

*2 functions*

### [`rwlock`](rwlock.md)

*7 structs*

### [`rwlock::RwLock`](rwlock/RwLock.md)

*6 functions*

### [`rwlock::RwLockUpgradableReadGuard`](rwlock/RwLockUpgradableReadGuard.md)

*1 function*

### [`rwlock::RwLockUpgradableReadGuardArc`](rwlock/RwLockUpgradableReadGuardArc.md)

*1 function*

### [`rwlock::futures`](rwlock/futures.md)

*8 structs*

### [`semaphore`](semaphore.md)

*5 structs*

### [`semaphore::Semaphore`](semaphore/Semaphore.md)

*2 functions*

