**futures_lite > future**

# Module: future

## Contents

**Structs**

- [`CatchUnwind`](#catchunwind) - Future for the [`FutureExt::catch_unwind()`] method.
- [`Fuse`](#fuse) - [`Future`] for the [`fuse`] method.
- [`Or`](#or) - Future for the [`or()`] function and the [`FutureExt::or()`] method.
- [`PollFn`](#pollfn) - Future for the [`poll_fn()`] function.
- [`PollOnce`](#pollonce) - Future for the [`poll_once()`] function.
- [`Race`](#race) - Future for the [`race()`] function and the [`FutureExt::race()`] method.
- [`TryZip`](#tryzip) - Future for the [`try_zip()`] function.
- [`YieldNow`](#yieldnow) - Future for the [`yield_now()`] function.
- [`Zip`](#zip) - Future for the [`zip()`] function.

**Functions**

- [`block_on`](#block_on) - Blocks the current thread on a future.
- [`fuse`](#fuse) - Fuse a future such that `poll` will never again be called once it has
- [`or`](#or) - Returns the result of the future that completes first, preferring `future1` if both are ready.
- [`poll_fn`](#poll_fn) - Creates a future from a function returning [`Poll`].
- [`poll_once`](#poll_once) - Polls a future just once and returns an [`Option`] with the result.
- [`race`](#race) - Returns the result of the future that completes first, with no preference if both are ready.
- [`race_with_seed`](#race_with_seed) - Race two futures but with a predefined random seed.
- [`try_zip`](#try_zip) - Joins two fallible futures, waiting for both to complete or one of them to error.
- [`yield_now`](#yield_now) - Wakes the current task and returns [`Poll::Pending`] once.
- [`zip`](#zip) - Joins two futures, waiting for both to complete.

**Traits**

- [`FutureExt`](#futureext) - Extension trait for [`Future`].

**Type Aliases**

- [`Boxed`](#boxed) - Type alias for `Pin<Box<dyn Future<Output = T> + Send + 'static>>`.
- [`BoxedLocal`](#boxedlocal) - Type alias for `Pin<Box<dyn Future<Output = T> + 'static>>`.

---

## futures_lite::future::Boxed

*Type Alias*: `core::pin::Pin<alloc::boxed::Box<dyn Future>>`

Type alias for `Pin<Box<dyn Future<Output = T> + Send + 'static>>`.

# Examples

```
use futures_lite::future::{self, FutureExt};

// These two lines are equivalent:
let f1: future::Boxed<i32> = async { 1 + 2 }.boxed();
let f2: future::Boxed<i32> = Box::pin(async { 1 + 2 });
```



## futures_lite::future::BoxedLocal

*Type Alias*: `core::pin::Pin<alloc::boxed::Box<dyn Future>>`

Type alias for `Pin<Box<dyn Future<Output = T> + 'static>>`.

# Examples

```
use futures_lite::future::{self, FutureExt};

// These two lines are equivalent:
let f1: future::BoxedLocal<i32> = async { 1 + 2 }.boxed_local();
let f2: future::BoxedLocal<i32> = Box::pin(async { 1 + 2 });
```



## futures_lite::future::CatchUnwind

*Struct*

Future for the [`FutureExt::catch_unwind()`] method.

**Generic Parameters:**
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::future::Fuse

*Struct*

[`Future`] for the [`fuse`] method.

**Generic Parameters:**
- Fut

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Fut as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::future::FutureExt

*Trait*

Extension trait for [`Future`].

**Methods:**

- `poll`: A convenience for calling [`Future::poll()`] on `!`[`Unpin`] types.
- `or`: Returns the result of `self` or `other` future, preferring `self` if both are ready.
- `race`: Returns the result of `self` or `other` future, with no preference if both are ready.
- `catch_unwind`: Catches panics while polling the future.
- `boxed`: Boxes the future and changes its type to `dyn Future + Send + 'a`.
- `boxed_local`: Boxes the future and changes its type to `dyn Future + 'a`.



## futures_lite::future::Or

*Struct*

Future for the [`or()`] function and the [`FutureExt::or()`] method.

**Generic Parameters:**
- F1
- F2

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::future::PollFn

*Struct*

Future for the [`poll_fn()`] function.

**Generic Parameters:**
- F

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## futures_lite::future::PollOnce

*Struct*

Future for the [`poll_once()`] function.

**Generic Parameters:**
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::future::Race

*Struct*

Future for the [`race()`] function and the [`FutureExt::race()`] method.

**Generic Parameters:**
- F1
- F2

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::future::TryZip

*Struct*

Future for the [`try_zip()`] function.

**Generic Parameters:**
- F1
- T1
- F2
- T2

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::future::YieldNow

*Struct*

Future for the [`yield_now()`] function.

**Tuple Struct**: `()`

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::future::Zip

*Struct*

Future for the [`zip()`] function.

**Generic Parameters:**
- F1
- F2

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::future::block_on

*Function*

Blocks the current thread on a future.

# Examples

```
use futures_lite::future;

let val = future::block_on(async {
    1 + 2
});

assert_eq!(val, 3);
```

```rust
fn block_on<T, impl Future<Output = T>>(future: impl Trait) -> T
```



## futures_lite::future::fuse

*Function*

Fuse a future such that `poll` will never again be called once it has
completed. This method can be used to turn any `Future` into a
`FusedFuture`.

Normally, once a future has returned `Poll::Ready` from `poll`,
any further calls could exhibit bad behavior such as blocking
forever, panicking, never returning, etc. If it is known that `poll`
may be called too often then this method can be used to ensure that it
has defined semantics.

If a `fuse`d future is `poll`ed after having returned `Poll::Ready`
previously, it will return `Poll::Pending`, from `poll` again (and will
continue to do so for all future calls to `poll`).

This combinator will drop the underlying future as soon as it has been
completed to ensure resources are reclaimed as soon as possible.

```rust
fn fuse<F>(future: F) -> Fuse<F>
```



## futures_lite::future::or

*Function*

Returns the result of the future that completes first, preferring `future1` if both are ready.

If you need to treat the two futures fairly without a preference for either, use the [`race()`]
function or the [`FutureExt::race()`] method.

# Examples

```
use futures_lite::future::{self, pending, ready};

# spin_on::spin_on(async {
assert_eq!(future::or(ready(1), pending()).await, 1);
assert_eq!(future::or(pending(), ready(2)).await, 2);

// The first future wins.
assert_eq!(future::or(ready(1), ready(2)).await, 1);
# })
```

```rust
fn or<T, F1, F2>(future1: F1, future2: F2) -> Or<F1, F2>
```



## futures_lite::future::poll_fn

*Function*

Creates a future from a function returning [`Poll`].

# Examples

```
use futures_lite::future;
use std::task::{Context, Poll};

# spin_on::spin_on(async {
fn f(_: &mut Context<'_>) -> Poll<i32> {
    Poll::Ready(7)
}

assert_eq!(future::poll_fn(f).await, 7);
# })
```

```rust
fn poll_fn<T, F>(f: F) -> PollFn<F>
```



## futures_lite::future::poll_once

*Function*

Polls a future just once and returns an [`Option`] with the result.

# Examples

```
use futures_lite::future;

# spin_on::spin_on(async {
assert_eq!(future::poll_once(future::pending::<()>()).await, None);
assert_eq!(future::poll_once(future::ready(42)).await, Some(42));
# })
```

```rust
fn poll_once<T, F>(f: F) -> PollOnce<F>
```



## futures_lite::future::race

*Function*

Returns the result of the future that completes first, with no preference if both are ready.

Each time [`Race`] is polled, the two inner futures are polled in random order. Therefore, no
future takes precedence over the other if both can complete at the same time.

If you have preference for one of the futures, use the [`or()`] function or the
[`FutureExt::or()`] method.

# Examples

```
use futures_lite::future::{self, pending, ready};

# spin_on::spin_on(async {
assert_eq!(future::race(ready(1), pending()).await, 1);
assert_eq!(future::race(pending(), ready(2)).await, 2);

// One of the two futures is randomly chosen as the winner.
let res = future::race(ready(1), ready(2)).await;
# })
```

```rust
fn race<T, F1, F2>(future1: F1, future2: F2) -> Race<F1, F2>
```



## futures_lite::future::race_with_seed

*Function*

Race two futures but with a predefined random seed.

This function is identical to [`race`], but instead of using a random seed from a thread-local
RNG, it allows the user to provide a seed. It is useful for when you already have a source of
randomness available, or if you want to use a fixed seed.

See documentation of the [`race`] function for features and caveats.

# Examples

```
use futures_lite::future::{self, pending, ready};

// A fixed seed is used, so the result is deterministic.
const SEED: u64 = 0x42;

# spin_on::spin_on(async {
assert_eq!(future::race_with_seed(ready(1), pending(), SEED).await, 1);
assert_eq!(future::race_with_seed(pending(), ready(2), SEED).await, 2);

// One of the two futures is randomly chosen as the winner.
let res = future::race_with_seed(ready(1), ready(2), SEED).await;
# })
```

```rust
fn race_with_seed<T, F1, F2>(future1: F1, future2: F2, seed: u64) -> Race<F1, F2>
```



## futures_lite::future::try_zip

*Function*

Joins two fallible futures, waiting for both to complete or one of them to error.

# Examples

```
use futures_lite::future;

# spin_on::spin_on(async {
let a = async { Ok::<i32, i32>(1) };
let b = async { Err::<i32, i32>(2) };

assert_eq!(future::try_zip(a, b).await, Err(2));
# })
```

```rust
fn try_zip<T1, T2, E, F1, F2>(future1: F1, future2: F2) -> TryZip<F1, T1, F2, T2>
```



## futures_lite::future::yield_now

*Function*

Wakes the current task and returns [`Poll::Pending`] once.

This function is useful when we want to cooperatively give time to the task scheduler. It is
generally a good idea to yield inside loops because that way we make sure long-running tasks
don't prevent other tasks from running.

# Examples

```
use futures_lite::future;

# spin_on::spin_on(async {
future::yield_now().await;
# })
```

```rust
fn yield_now() -> YieldNow
```



## futures_lite::future::zip

*Function*

Joins two futures, waiting for both to complete.

# Examples

```
use futures_lite::future;

# spin_on::spin_on(async {
let a = async { 1 };
let b = async { 2 };

assert_eq!(future::zip(a, b).await, (1, 2));
# })
```

```rust
fn zip<F1, F2>(future1: F1, future2: F2) -> Zip<F1, F2>
```



