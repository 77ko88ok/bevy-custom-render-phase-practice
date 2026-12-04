# crossbeam_utils

Miscellaneous tools for concurrent programming.

## Atomics

* [`AtomicCell`], a thread-safe mutable memory location.
* [`AtomicConsume`], for reading from primitive atomic types with "consume" ordering.

## Thread synchronization

* [`Parker`], a thread parking primitive.
* [`ShardedLock`], a sharded reader-writer lock with fast concurrent reads.
* [`WaitGroup`], for synchronizing the beginning or end of some computation.

## Utilities

* [`Backoff`], for exponential backoff in spin loops.
* [`CachePadded`], for padding and aligning a value to the length of a cache line.
* [`scope`], for spawning threads that borrow local variables from the stack.

[`AtomicCell`]: atomic::AtomicCell
[`AtomicConsume`]: atomic::AtomicConsume
[`Parker`]: sync::Parker
[`ShardedLock`]: sync::ShardedLock
[`WaitGroup`]: sync::WaitGroup
[`scope`]: thread::scope

## Modules

### [`crossbeam_utils`](crossbeam_utils.md)

*3 modules*

### [`atomic::atomic_cell`](atomic/atomic_cell.md)

*1 struct*

### [`atomic::atomic_cell::AtomicCell`](atomic/atomic_cell/AtomicCell.md)

*1 function*

### [`atomic::consume`](atomic/consume.md)

*1 trait*

### [`backoff`](backoff.md)

*1 struct*

### [`backoff::Backoff`](backoff/Backoff.md)

*2 functions*

### [`cache_padded`](cache_padded.md)

*1 struct*

### [`sync::parker`](sync/parker.md)

*2 structs*

### [`sync::parker::Parker`](sync/parker/Parker.md)

*4 functions*

### [`sync::parker::Unparker`](sync/parker/Unparker.md)

*2 functions*

### [`sync::sharded_lock`](sync/sharded_lock.md)

*3 structs*

### [`sync::wait_group`](sync/wait_group.md)

*1 struct*

### [`thread`](thread.md)

*1 function, 3 structs*

### [`thread::Scope`](thread/Scope.md)

*1 function*

### [`thread::ScopedJoinHandle`](thread/ScopedJoinHandle.md)

*1 function*

### [`thread::ScopedThreadBuilder`](thread/ScopedThreadBuilder.md)

*3 functions*

