**event_listener_strategy**

# Module: event_listener_strategy

## Contents

**Macros**

- [`easy_wrapper`](#easy_wrapper) - A wrapper around an [`EventListenerFuture`] that can be easily exported for use.

**Structs**

- [`Blocking`](#blocking) - A strategy that blocks the current thread until the event is signalled.
- [`FutureWrapper`](#futurewrapper) - A wrapper around an [`EventListenerFuture`] that implements [`Future`].
- [`NonBlocking`](#nonblocking) - A strategy that uses polling to efficiently wait for an event.

**Traits**

- [`EventListenerFuture`](#eventlistenerfuture) - A future that runs using the [`event-listener`] crate.
- [`Strategy`](#strategy) - A strategy for polling an [`EventListenerFuture`] or an [`EventListener`].

---

## event_listener_strategy::Blocking

*Struct*

A strategy that blocks the current thread until the event is signalled.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Strategy**
  - `fn wait(self: & mut Self, evl: EventListener) -> <Self as >::Future`
  - `fn poll<T, L>(self: & mut Self, event_listener: & mut Option<L>, _context: & mut <Self as >::Context) -> Poll<T>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## event_listener_strategy::EventListenerFuture

*Trait*

A future that runs using the [`event-listener`] crate.

This is similar to the [`Future`] trait from libstd, with one notable difference: it takes
a strategy that tells it whether to operate in a blocking or non-blocking context. The
`poll_with_strategy` method is the equivalent of the `poll` method in this regard; it uses
the [`Strategy`] trait to determine how to poll the future.

From here, there are two additional things one can do with this trait:

- The `wait` method, which uses the [`Blocking`] strategy to poll the future until it is
  ready, blocking the current thread until it is.
- The [`FutureWrapper`] type, which implements [`Future`] and uses the [`NonBlocking`]
  strategy to poll the future.

**Methods:**

- `Output`: The type of value produced on completion.
- `poll_with_strategy`: Poll the future using the provided strategy.
- `wait`: Wait for the future to complete, blocking the current thread.



## event_listener_strategy::FutureWrapper

*Struct*

A wrapper around an [`EventListenerFuture`] that implements [`Future`].

[`Future`]: core::future::Future

**Generic Parameters:**
- F

**Methods:**

- `fn get_ref(self: &Self) -> &F` - Get a reference to the inner future.
- `fn get_mut(self: & mut Self) -> & mut F` - Get a mutable reference to the inner future.
- `fn get_pin_mut(self: Pin<& mut Self>) -> Pin<& mut F>` - Get a pinned mutable reference to the inner future.
- `fn get_pin_ref(self: Pin<&Self>) -> Pin<&F>` - Get a pinned reference to the inner future.
- `fn new(inner: F) -> Self` - Create a new `FutureWrapper` from the provided future.
- `fn into_inner(self: Self) -> F` - Consume the `FutureWrapper`, returning the inner future.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Future**
  - `fn poll(self: Pin<& mut Self>, context: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(inner: F) -> Self`



## event_listener_strategy::NonBlocking

*Struct*

A strategy that uses polling to efficiently wait for an event.

**Generic Parameters:**
- 'a

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Strategy**
  - `fn wait(self: & mut Self, evl: EventListener) -> <Self as >::Future`
  - `fn poll<T, L>(self: & mut Self, event_listener: & mut Option<L>, context: & mut <Self as >::Context) -> Poll<T>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## event_listener_strategy::Strategy

*Trait*

A strategy for polling an [`EventListenerFuture`] or an [`EventListener`].

This trait is used by the [`EventListenerFuture::poll_with_strategy`] method to determine
how to poll the future. It can also be used standalone, by calling the [`Strategy::wait`]
method.

[`EventListenerFuture::poll_with_strategy`]: EventListenerFuture::poll_with_strategy
[`EventListener`]: event_listener::EventListener

# Examples

```
use event_listener_strategy::{
   event_listener::{Event, EventListener},
   EventListenerFuture, Strategy, Blocking, NonBlocking
};
use std::pin::Pin;

async fn wait_on<'a, S: Strategy<'a>>(evl: EventListener, strategy: &mut S) {
    strategy.wait(evl).await;
}

# futures_lite::future::block_on(async {
// Block on the future.
let ev = Event::new();
let listener = ev.listen();
ev.notify(1);

wait_on(listener, &mut Blocking::default()).await;

// Poll the future.
let listener = ev.listen();
ev.notify(1);

wait_on(listener, &mut NonBlocking::default()).await;
# });
```

**Methods:**

- `Context`: The context needed to poll the future.
- `Future`: The future returned by the [`Strategy::wait`] method.
- `poll`: Poll the event listener until it is ready.
- `wait`: Wait for the event listener to become ready.



## event_listener_strategy::easy_wrapper

*Declarative Macro*

A wrapper around an [`EventListenerFuture`] that can be easily exported for use.

This type implements [`Future`], has a `_new()` constructor, and a `wait()` method
that uses the [`Blocking`] strategy to poll the future until it is ready.

# Examples

```
mod my_future {
    use event_listener_strategy::{easy_wrapper, EventListenerFuture, Strategy};
    use std::pin::Pin;
    use std::task::Poll;

    struct MyFuture;

    impl EventListenerFuture for MyFuture {
        type Output = ();

        fn poll_with_strategy<'a, S: Strategy<'a>>(
            self: Pin<&mut Self>,
            strategy: &mut S,
            context: &mut S::Context,
        ) -> Poll<Self::Output> {
            /* ... */
#           Poll::Ready(())
        }
    }

    easy_wrapper! {
        /// A future that does something.
        pub struct MyFutureWrapper(MyFuture => ());
        /// Wait for it.
        pub wait();
    }

    impl MyFutureWrapper {
        /// Create a new instance of the future.
        pub fn new() -> Self {
            Self::_new(MyFuture)
        }
    }
}

use my_future::MyFutureWrapper;

// Use the future in a blocking context.
let future = MyFutureWrapper::new();
future.wait();

// Use the future in a non-blocking context.
futures_lite::future::block_on(async {
    let future = MyFutureWrapper::new();
    future.await;
});
```

```rust
macro_rules! easy_wrapper {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident

        $(<
            $( $lifetime:lifetime $(: $lifetime_bound:lifetime)? ),* $(,)?
            $( $generics:ident
                $(: $generics_bound:path)?
                $(: ?$generics_unsized_bound:path)?
                $(: $generics_lifetime_bound:lifetime)?
                $(= $generics_default:ty)?
            ),* $(,)?
        >)?

        ($inner:ty => $output:ty)

        $(where
            $( $where_clause_ty:ty
                $(: $where_clause_bound:path)?
                $(: ?$where_clause_unsized_bound:path)?
                $(: $where_clause_lifetime_bound:lifetime)?
            ),* $(,)?
        )?

        ;

        $(#[$wait_meta:meta])*
        $wait_vis: vis wait();
    ) => { ... };
}
```



