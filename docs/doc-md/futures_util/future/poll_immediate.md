**futures_util > future > poll_immediate**

# Module: future::poll_immediate

## Contents

**Structs**

- [`PollImmediate`](#pollimmediate) - Future for the [`poll_immediate`](poll_immediate()) function.

**Functions**

- [`poll_immediate`](#poll_immediate) - Creates a future that is immediately ready with an Option of a value.

---

## futures_util::future::poll_immediate::PollImmediate

*Struct*

Future for the [`poll_immediate`](poll_immediate()) function.

It will never return [Poll::Pending].

**Generic Parameters:**
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FusedFuture**
  - `fn is_terminated(self: &Self) -> bool`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<T>>`



## futures_util::future::poll_immediate::poll_immediate

*Function*

Creates a future that is immediately ready with an Option of a value.
Specifically this means that [poll](core::future::Future::poll()) always
returns [Poll::Ready].

# Caution

When consuming the future by this function, note the following:

- This function does not guarantee that the future will run to completion, so it is generally incompatible with passing the non-cancellation-safe future by value.
- Even if the future is cancellation-safe, creating and dropping new futures frequently may lead to performance problems.

# Examples

```
# futures::executor::block_on(async {
use futures::future;

let r = future::poll_immediate(async { 1_u32 });
assert_eq!(r.await, Some(1));

let p = future::poll_immediate(future::pending::<i32>());
assert_eq!(p.await, None);
# });
```

### Reusing a future

```
# futures::executor::block_on(async {
use core::pin::pin;

use futures::future;

let f = async {futures::pending!(); 42_u8};
let mut f = pin!(f);
assert_eq!(None, future::poll_immediate(&mut f).await);
assert_eq!(42, f.await);
# });
```

```rust
fn poll_immediate<F>(f: F) -> PollImmediate<F>
```



