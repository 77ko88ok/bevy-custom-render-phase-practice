**futures_lite**

# Module: futures_lite

## Contents

**Modules**

- [`future`](#future) - Combinators for the [`Future`] trait.
- [`io`](#io) - Tools and combinators for I/O.
- [`prelude`](#prelude) - Traits [`Future`], [`Stream`], [`AsyncRead`], [`AsyncWrite`], [`AsyncBufRead`],
- [`stream`](#stream) - Combinators for the [`Stream`] trait.

**Macros**

- [`pin`](#pin) - Pins a variable of type `T` on the stack and rebinds it as `Pin<&mut T>`.
- [`ready`](#ready) - Unwraps `Poll<T>` or returns [`Pending`][`core::task::Poll::Pending`].

---

## Module: future

Combinators for the [`Future`] trait.

# Examples

```
use futures_lite::future;

# spin_on::spin_on(async {
for step in 0..3 {
    println!("step {}", step);

    // Give other tasks a chance to run.
    future::yield_now().await;
}
# });
```



## Module: io

Tools and combinators for I/O.

# Examples

```
use futures_lite::io::{self, AsyncReadExt};

# spin_on::spin_on(async {
let input: &[u8] = b"hello";
let mut reader = io::BufReader::new(input);

let mut contents = String::new();
reader.read_to_string(&mut contents).await?;
# std::io::Result::Ok(()) });
```



## futures_lite::pin

*Declarative Macro*

Pins a variable of type `T` on the stack and rebinds it as `Pin<&mut T>`.

```
use futures_lite::{future, pin};
use std::fmt::Debug;
use std::future::Future;
use std::pin::Pin;
use std::time::Instant;

// Inspects each invocation of `Future::poll()`.
async fn inspect<T: Debug>(f: impl Future<Output = T>) -> T {
    pin!(f);
    future::poll_fn(|cx| dbg!(f.as_mut().poll(cx))).await
}

# spin_on::spin_on(async {
let f = async { 1 + 2 };
inspect(f).await;
# })
```

```rust
macro_rules! pin {
    ($($x:ident),* $(,)?) => { ... };
}
```



## Module: prelude

Traits [`Future`], [`Stream`], [`AsyncRead`], [`AsyncWrite`], [`AsyncBufRead`],
[`AsyncSeek`], and their extensions.

# Examples

```
use futures_lite::prelude::*;
```



## futures_lite::ready

*Declarative Macro*

Unwraps `Poll<T>` or returns [`Pending`][`core::task::Poll::Pending`].

# Examples

```
use futures_lite::{future, prelude::*, ready};
use std::pin::Pin;
use std::task::{Context, Poll};

fn do_poll(cx: &mut Context<'_>) -> Poll<()> {
    let mut fut = future::ready(42);
    let fut = Pin::new(&mut fut);

    let num = ready!(fut.poll(cx));
    # drop(num);
    // ... use num

    Poll::Ready(())
}
```

The `ready!` call expands to:

```
# use futures_lite::{future, prelude::*, ready};
# use std::pin::Pin;
# use std::task::{Context, Poll};
#
# fn do_poll(cx: &mut Context<'_>) -> Poll<()> {
    # let mut fut = future::ready(42);
    # let fut = Pin::new(&mut fut);
    #
let num = match fut.poll(cx) {
    Poll::Ready(t) => t,
    Poll::Pending => return Poll::Pending,
};
    # drop(num);
    # // ... use num
    #
    # Poll::Ready(())
# }
```

```rust
macro_rules! ready {
    ($e:expr $(,)?) => { ... };
}
```



## Module: stream

Combinators for the [`Stream`] trait.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut s = stream::iter(vec![1, 2, 3]);

assert_eq!(s.next().await, Some(1));
assert_eq!(s.next().await, Some(2));
assert_eq!(s.next().await, Some(3));
assert_eq!(s.next().await, None);
# });
```



