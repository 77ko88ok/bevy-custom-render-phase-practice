**futures_lite > stream**

# Module: stream

## Contents

**Structs**

- [`AllFuture`](#allfuture) - Future for the [`StreamExt::all()`] method.
- [`AnyFuture`](#anyfuture) - Future for the [`StreamExt::any()`] method.
- [`BlockOn`](#blockon) - Iterator for the [`block_on()`] function.
- [`Chain`](#chain) - Stream for the [`StreamExt::chain()`] method.
- [`Cloned`](#cloned) - Stream for the [`StreamExt::cloned()`] method.
- [`CollectFuture`](#collectfuture) - Future for the [`StreamExt::collect()`] method.
- [`Copied`](#copied) - Stream for the [`StreamExt::copied()`] method.
- [`CountFuture`](#countfuture) - Future for the [`StreamExt::count()`] method.
- [`Cycle`](#cycle) - Stream for the [`StreamExt::cycle()`] method.
- [`Drain`](#drain) - Stream for the [`StreamExt::drain()`] method.
- [`Empty`](#empty) - Stream for the [`empty()`] function.
- [`Enumerate`](#enumerate) - Stream for the [`StreamExt::enumerate()`] method.
- [`Filter`](#filter) - Stream for the [`StreamExt::filter()`] method.
- [`FilterMap`](#filtermap) - Stream for the [`StreamExt::filter_map()`] method.
- [`FindFuture`](#findfuture) - Future for the [`StreamExt::find()`] method.
- [`FindMapFuture`](#findmapfuture) - Future for the [`StreamExt::find_map()`] method.
- [`FlatMap`](#flatmap) - Stream for the [`StreamExt::flat_map()`] method.
- [`Flatten`](#flatten) - Stream for the [`StreamExt::flatten()`] method.
- [`FoldFuture`](#foldfuture) - Future for the [`StreamExt::fold()`] method.
- [`ForEachFuture`](#foreachfuture) - Future for the [`StreamExt::for_each()`] method.
- [`Fuse`](#fuse) - Stream for the [`StreamExt::fuse()`] method.
- [`Inspect`](#inspect) - Stream for the [`StreamExt::inspect()`] method.
- [`Iter`](#iter) - Stream for the [`iter()`] function.
- [`LastFuture`](#lastfuture) - Future for the [`StreamExt::last()`] method.
- [`Map`](#map) - Stream for the [`StreamExt::map()`] method.
- [`MapWhile`](#mapwhile) - Stream for the [`StreamExt::map_while()`] method.
- [`NextFuture`](#nextfuture) - Future for the [`StreamExt::next()`] method.
- [`NthFuture`](#nthfuture) - Future for the [`StreamExt::nth()`] method.
- [`Once`](#once) - Stream for the [`once()`] function.
- [`OnceFuture`](#oncefuture) - Stream for the [`once_future()`] function.
- [`Or`](#or) - Stream for the [`or()`] function and the [`StreamExt::or()`] method.
- [`PartitionFuture`](#partitionfuture) - Future for the [`StreamExt::partition()`] method.
- [`Pending`](#pending) - Stream for the [`pending()`] function.
- [`PollFn`](#pollfn) - Stream for the [`poll_fn()`] function.
- [`PositionFuture`](#positionfuture) - Future for the [`StreamExt::position()`] method.
- [`Race`](#race) - Stream for the [`race()`] function and the [`StreamExt::race()`] method.
- [`Repeat`](#repeat) - Stream for the [`repeat()`] function.
- [`RepeatWith`](#repeatwith) - Stream for the [`repeat_with()`] function.
- [`Scan`](#scan) - Stream for the [`StreamExt::scan()`] method.
- [`Skip`](#skip) - Stream for the [`StreamExt::skip()`] method.
- [`SkipWhile`](#skipwhile) - Stream for the [`StreamExt::skip_while()`] method.
- [`StepBy`](#stepby) - Stream for the [`StreamExt::step_by()`] method.
- [`StopAfterFuture`](#stopafterfuture) - Stream for the [`stop_after_future()`] function.
- [`Take`](#take) - Stream for the [`StreamExt::take()`] method.
- [`TakeWhile`](#takewhile) - Stream for the [`StreamExt::take_while()`] method.
- [`Then`](#then) - Stream for the [`StreamExt::then()`] method.
- [`TryCollectFuture`](#trycollectfuture) - Future for the [`StreamExt::try_collect()`] method.
- [`TryFoldFuture`](#tryfoldfuture) - Future for the [`StreamExt::try_fold()`] method.
- [`TryForEachFuture`](#tryforeachfuture) - Future for the [`StreamExt::try_for_each()`] method.
- [`TryNextFuture`](#trynextfuture) - Future for the [`StreamExt::try_next()`] method.
- [`TryUnfold`](#tryunfold) - Stream for the [`try_unfold()`] function.
- [`Unfold`](#unfold) - Stream for the [`unfold()`] function.
- [`UnzipFuture`](#unzipfuture) - Future for the [`StreamExt::unzip()`] method.
- [`Zip`](#zip) - Stream for the [`StreamExt::zip()`] method.

**Functions**

- [`block_on`](#block_on) - Converts a stream into a blocking iterator.
- [`empty`](#empty) - Creates an empty stream.
- [`iter`](#iter) - Creates a stream from an iterator.
- [`once`](#once) - Creates a stream that yields a single item.
- [`once_future`](#once_future) - Creates a stream that invokes the given future as its first item, and then
- [`or`](#or) - Merges two streams, preferring items from `stream1` whenever both streams are ready.
- [`pending`](#pending) - Creates a stream that is always pending.
- [`poll_fn`](#poll_fn) - Creates a stream from a function returning [`Poll`].
- [`race`](#race) - Merges two streams, with no preference for either stream when both are ready.
- [`race_with_seed`](#race_with_seed) - Races two streams, but with a user-provided seed for randomness.
- [`repeat`](#repeat) - Creates an infinite stream that yields the same item repeatedly.
- [`repeat_with`](#repeat_with) - Creates an infinite stream from a closure that generates items.
- [`stop_after_future`](#stop_after_future) - Take elements from this stream until the provided future resolves.
- [`try_unfold`](#try_unfold) - Creates a stream from a seed value and a fallible async closure operating on it.
- [`unfold`](#unfold) - Creates a stream from a seed value and an async closure operating on it.

**Traits**

- [`StreamExt`](#streamext) - Extension trait for [`Stream`].

**Type Aliases**

- [`Boxed`](#boxed) - Type alias for `Pin<Box<dyn Stream<Item = T> + Send + 'static>>`.
- [`BoxedLocal`](#boxedlocal) - Type alias for `Pin<Box<dyn Stream<Item = T> + 'static>>`.

---

## futures_lite::stream::AllFuture

*Struct*

Future for the [`StreamExt::all()`] method.

**Generic Parameters:**
- 'a
- S
- P

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::AnyFuture

*Struct*

Future for the [`StreamExt::any()`] method.

**Generic Parameters:**
- 'a
- S
- P

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::stream::BlockOn

*Struct*

Iterator for the [`block_on()`] function.

**Generic Parameters:**
- S

**Tuple Struct**: `()`

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn fold<B, F>(self: Self, init: B, f: F) -> B`
  - `fn for_each<F>(self: Self, f: F) -> <F as >::Output`
  - `fn all<F>(self: & mut Self, f: F) -> bool`
  - `fn any<F>(self: & mut Self, f: F) -> bool`
  - `fn find<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
  - `fn find_map<B, F>(self: & mut Self, f: F) -> Option<B>`
  - `fn position<P>(self: & mut Self, predicate: P) -> Option<usize>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Boxed

*Type Alias*: `core::pin::Pin<alloc::boxed::Box<dyn Stream>>`

Type alias for `Pin<Box<dyn Stream<Item = T> + Send + 'static>>`.

# Examples

```
use futures_lite::stream::{self, StreamExt};

// These two lines are equivalent:
let s1: stream::Boxed<i32> = stream::once(7).boxed();
let s2: stream::Boxed<i32> = Box::pin(stream::once(7));
```



## futures_lite::stream::BoxedLocal

*Type Alias*: `core::pin::Pin<alloc::boxed::Box<dyn Stream>>`

Type alias for `Pin<Box<dyn Stream<Item = T> + 'static>>`.

# Examples

```
use futures_lite::stream::{self, StreamExt};

// These two lines are equivalent:
let s1: stream::BoxedLocal<i32> = stream::once(7).boxed_local();
let s2: stream::BoxedLocal<i32> = Box::pin(stream::once(7));
```



## futures_lite::stream::Chain

*Struct*

Stream for the [`StreamExt::chain()`] method.

**Generic Parameters:**
- S
- U

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Cloned

*Struct*

Stream for the [`StreamExt::cloned()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::CollectFuture

*Struct*

Future for the [`StreamExt::collect()`] method.

**Generic Parameters:**
- S
- C

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<C>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Copied

*Struct*

Stream for the [`StreamExt::copied()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::CountFuture

*Struct*

Future for the [`StreamExt::count()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Cycle

*Struct*

Stream for the [`StreamExt::cycle()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::Drain

*Struct*

Stream for the [`StreamExt::drain()`] method.

**Generic Parameters:**
- 'a
- S

**Methods:**

- `fn get_ref(self: &Self) -> &S` - Get a reference to the underlying stream.
- `fn get_mut(self: & mut Self) -> & mut S` - Get a mutable reference to the underlying stream.
- `fn into_inner(self: Self) -> &'a  mut S` - Consume this stream and get the underlying stream.

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Empty

*Struct*

Stream for the [`empty()`] function.

**Generic Parameters:**
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, _: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## futures_lite::stream::Enumerate

*Struct*

Stream for the [`StreamExt::enumerate()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`



## futures_lite::stream::Filter

*Struct*

Stream for the [`StreamExt::filter()`] method.

**Generic Parameters:**
- S
- P

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::FilterMap

*Struct*

Stream for the [`StreamExt::filter_map()`] method.

**Generic Parameters:**
- S
- F

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::FindFuture

*Struct*

Future for the [`StreamExt::find()`] method.

**Generic Parameters:**
- 'a
- S
- P

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::FindMapFuture

*Struct*

Future for the [`StreamExt::find_map()`] method.

**Generic Parameters:**
- 'a
- S
- F

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::FlatMap

*Struct*

Stream for the [`StreamExt::flat_map()`] method.

**Generic Parameters:**
- S
- U
- F

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::Flatten

*Struct*

Stream for the [`StreamExt::flatten()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::FoldFuture

*Struct*

Future for the [`StreamExt::fold()`] method.

**Generic Parameters:**
- S
- F
- T

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::ForEachFuture

*Struct*

Future for the [`StreamExt::for_each()`] method.

**Generic Parameters:**
- S
- F

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Fuse

*Struct*

Stream for the [`StreamExt::fuse()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<S as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Inspect

*Struct*

Stream for the [`StreamExt::inspect()`] method.

**Generic Parameters:**
- S
- F

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::Iter

*Struct*

Stream for the [`iter()`] function.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, _cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::LastFuture

*Struct*

Future for the [`StreamExt::last()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::stream::Map

*Struct*

Stream for the [`StreamExt::map()`] method.

**Generic Parameters:**
- S
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::MapWhile

*Struct*

Stream for the [`StreamExt::map_while()`] method.

**Generic Parameters:**
- S
- P

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`



## futures_lite::stream::NextFuture

*Struct*

Future for the [`StreamExt::next()`] method.

**Generic Parameters:**
- 'a
- S

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::stream::NthFuture

*Struct*

Future for the [`StreamExt::nth()`] method.

**Generic Parameters:**
- 'a
- S

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Once

*Struct*

Stream for the [`once()`] function.

**Generic Parameters:**
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, _: & mut Context) -> Poll<Option<T>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::OnceFuture

*Struct*

Stream for the [`once_future()`] function.

**Generic Parameters:**
- F

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Or

*Struct*

Stream for the [`or()`] function and the [`StreamExt::or()`] method.

**Generic Parameters:**
- S1
- S2

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::PartitionFuture

*Struct*

Future for the [`StreamExt::partition()`] method.

**Generic Parameters:**
- S
- P
- B

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Pending

*Struct*

Stream for the [`pending()`] function.

**Generic Parameters:**
- T

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, _: & mut Context) -> Poll<Option<T>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::PollFn

*Struct*

Stream for the [`poll_fn()`] function.

**Generic Parameters:**
- F

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<T>>`



## futures_lite::stream::PositionFuture

*Struct*

Future for the [`StreamExt::position()`] method.

**Generic Parameters:**
- 'a
- S
- P

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Race

*Struct*

Stream for the [`race()`] function and the [`StreamExt::race()`] method.

**Generic Parameters:**
- S1
- S2

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::Repeat

*Struct*

Stream for the [`repeat()`] function.

**Generic Parameters:**
- T

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, _: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::RepeatWith

*Struct*

Stream for the [`repeat_with()`] function.

**Generic Parameters:**
- F

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, _: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Scan

*Struct*

Stream for the [`StreamExt::scan()`] method.

**Generic Parameters:**
- S
- St
- F

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<B>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Skip

*Struct*

Stream for the [`StreamExt::skip()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`



## futures_lite::stream::SkipWhile

*Struct*

Stream for the [`StreamExt::skip_while()`] method.

**Generic Parameters:**
- S
- P

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::StepBy

*Struct*

Stream for the [`StreamExt::step_by()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::StopAfterFuture

*Struct*

Stream for the [`stop_after_future()`] function.

**Generic Parameters:**
- S
- Fut

**Methods:**

- `fn take_future(self: & mut Self) -> Option<Fut>` - Extract the stopping future out of the combinator.
- `fn take_result(self: & mut Self) -> Option<<Fut as >::Output>` - Once the stopping future is resolved, this method can be used
- `fn is_stopped(self: &Self) -> bool` - Whether the stream was stopped yet by the stopping future

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<St as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::StreamExt

*Trait*

Extension trait for [`Stream`].

**Methods:**

- `poll_next`: A convenience for calling [`Stream::poll_next()`] on `!`[`Unpin`] types.
- `next`: Retrieves the next item in the stream.
- `try_next`: Retrieves the next item in the stream.
- `count`: Counts the number of items in the stream.
- `map`: Maps items of the stream to new values using a closure.
- `flat_map`: Maps items to streams and then concatenates them.
- `flatten`: Concatenates inner streams.
- `then`: Maps items of the stream to new values using an async closure.
- `filter`: Keeps items of the stream for which `predicate` returns `true`.
- `filter_map`: Filters and maps items of the stream using a closure.
- `take`: Takes only the first `n` items of the stream.
- `take_while`: Takes items while `predicate` returns `true`.
- `map_while`: Maps items while `predicate` returns [`Some`].
- `skip`: Skips the first `n` items of the stream.
- `skip_while`: Skips items while `predicate` returns `true`.
- `step_by`: Yields every `step`th item.
- `chain`: Appends another stream to the end of this one.
- `cloned`: Clones all items.
- `copied`: Copies all items.
- `collect`: Collects all items in the stream into a collection.
- `try_collect`: Collects all items in the fallible stream into a collection.
- `partition`: Partitions items into those for which `predicate` is `true` and those for which it is
- `fold`: Accumulates a computation over the stream.
- `try_fold`: Accumulates a fallible computation over the stream.
- `scan`: Maps items of the stream to new values using a state value and a closure.
- `fuse`: Fuses the stream so that it stops yielding items after the first [`None`].
- `cycle`: Repeats the stream from beginning to end, forever.
- `enumerate`: Enumerates items, mapping them to `(index, item)`.
- `inspect`: Calls a closure on each item and passes it on.
- `nth`: Gets the `n`th item of the stream.
- `last`: Returns the last item in the stream.
- `find`: Finds the first item of the stream for which `predicate` returns `true`.
- `find_map`: Applies a closure to items in the stream and returns the first [`Some`] result.
- `position`: Finds the index of the first item of the stream for which `predicate` returns `true`.
- `all`: Tests if `predicate` returns `true` for all items in the stream.
- `any`: Tests if `predicate` returns `true` for any item in the stream.
- `for_each`: Calls a closure on each item of the stream.
- `try_for_each`: Calls a fallible closure on each item of the stream, stopping on first error.
- `zip`: Zips up two streams into a single stream of pairs.
- `unzip`: Collects a stream of pairs into a pair of collections.
- `or`: Merges with `other` stream, preferring items from `self` whenever both streams are ready.
- `race`: Merges with `other` stream, with no preference for either stream when both are ready.
- `drain`: Yields all immediately available values from a stream.
- `boxed`: Boxes the stream and changes its type to `dyn Stream + Send + 'a`.
- `boxed_local`: Boxes the stream and changes its type to `dyn Stream + 'a`.



## futures_lite::stream::Take

*Struct*

Stream for the [`StreamExt::take()`] method.

**Generic Parameters:**
- S

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<S as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::TakeWhile

*Struct*

Stream for the [`StreamExt::take_while()`] method.

**Generic Parameters:**
- S
- P

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Then

*Struct*

Stream for the [`StreamExt::then()`] method.

**Generic Parameters:**
- S
- F
- Fut

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::TryCollectFuture

*Struct*

Future for the [`StreamExt::try_collect()`] method.

**Generic Parameters:**
- S
- C

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::TryFoldFuture

*Struct*

Future for the [`StreamExt::try_fold()`] method.

**Generic Parameters:**
- 'a
- S
- F
- B

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::stream::TryForEachFuture

*Struct*

Future for the [`StreamExt::try_for_each()`] method.

**Generic Parameters:**
- 'a
- S
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



## futures_lite::stream::TryNextFuture

*Struct*

Future for the [`StreamExt::try_next()`] method.

**Generic Parameters:**
- 'a
- S

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::TryUnfold

*Struct*

Stream for the [`try_unfold()`] function.

**Generic Parameters:**
- T
- F
- Fut

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## futures_lite::stream::Unfold

*Struct*

Stream for the [`unfold()`] function.

**Generic Parameters:**
- T
- F
- Fut

**Trait Implementations:**

- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## futures_lite::stream::UnzipFuture

*Struct*

Future for the [`StreamExt::unzip()`] method.

**Generic Parameters:**
- S
- FromA
- FromB

**Trait Implementations:**

- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## futures_lite::stream::Zip

*Struct*

Stream for the [`StreamExt::zip()`] method.

**Generic Parameters:**
- A
- B

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Stream**
  - `fn poll_next(self: Pin<& mut Self>, cx: & mut Context) -> Poll<Option<<Self as >::Item>>`



## futures_lite::stream::block_on

*Function*

Converts a stream into a blocking iterator.

# Examples

```
use futures_lite::{pin, stream};

let stream = stream::once(7);
pin!(stream);

let mut iter = stream::block_on(stream);
assert_eq!(iter.next(), Some(7));
assert_eq!(iter.next(), None);
```

```rust
fn block_on<S>(stream: S) -> BlockOn<S>
```



## futures_lite::stream::empty

*Function*

Creates an empty stream.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut s = stream::empty::<i32>();
assert_eq!(s.next().await, None);
# })
```

```rust
fn empty<T>() -> Empty<T>
```



## futures_lite::stream::iter

*Function*

Creates a stream from an iterator.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut s = stream::iter(vec![1, 2]);

assert_eq!(s.next().await, Some(1));
assert_eq!(s.next().await, Some(2));
assert_eq!(s.next().await, None);
# })
```

```rust
fn iter<I>(iter: I) -> Iter<<I as >::IntoIter>
```



## futures_lite::stream::once

*Function*

Creates a stream that yields a single item.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut s = stream::once(7);

assert_eq!(s.next().await, Some(7));
assert_eq!(s.next().await, None);
# })
```

```rust
fn once<T>(t: T) -> Once<T>
```



## futures_lite::stream::once_future

*Function*

Creates a stream that invokes the given future as its first item, and then
produces no more items.

# Example

```
use futures_lite::{stream, prelude::*};

# spin_on::spin_on(async {
let mut stream = Box::pin(stream::once_future(async { 1 }));
assert_eq!(stream.next().await, Some(1));
assert_eq!(stream.next().await, None);
# });
```

```rust
fn once_future<F>(future: F) -> OnceFuture<F>
```



## futures_lite::stream::or

*Function*

Merges two streams, preferring items from `stream1` whenever both streams are ready.

# Examples

```
use futures_lite::stream::{self, once, pending, StreamExt};

# spin_on::spin_on(async {
assert_eq!(stream::or(once(1), pending()).next().await, Some(1));
assert_eq!(stream::or(pending(), once(2)).next().await, Some(2));

// The first stream wins.
assert_eq!(stream::or(once(1), once(2)).next().await, Some(1));
# })
```

```rust
fn or<T, S1, S2>(stream1: S1, stream2: S2) -> Or<S1, S2>
```



## futures_lite::stream::pending

*Function*

Creates a stream that is always pending.

# Examples

```no_run
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut s = stream::pending::<i32>();
s.next().await;
unreachable!();
# })
```

```rust
fn pending<T>() -> Pending<T>
```



## futures_lite::stream::poll_fn

*Function*

Creates a stream from a function returning [`Poll`].

# Examples

```
use futures_lite::stream::{self, StreamExt};
use std::task::{Context, Poll};

# spin_on::spin_on(async {
fn f(_: &mut Context<'_>) -> Poll<Option<i32>> {
    Poll::Ready(Some(7))
}

assert_eq!(stream::poll_fn(f).next().await, Some(7));
# })
```

```rust
fn poll_fn<T, F>(f: F) -> PollFn<F>
```



## futures_lite::stream::race

*Function*

Merges two streams, with no preference for either stream when both are ready.

# Examples

```
use futures_lite::stream::{self, once, pending, StreamExt};

# spin_on::spin_on(async {
assert_eq!(stream::race(once(1), pending()).next().await, Some(1));
assert_eq!(stream::race(pending(), once(2)).next().await, Some(2));

// One of the two stream is randomly chosen as the winner.
let res = stream::race(once(1), once(2)).next().await;
# })
```

```rust
fn race<T, S1, S2>(stream1: S1, stream2: S2) -> Race<S1, S2>
```



## futures_lite::stream::race_with_seed

*Function*

Races two streams, but with a user-provided seed for randomness.

# Examples

```
use futures_lite::stream::{self, once, pending, StreamExt};

// A fixed seed is used for reproducibility.
const SEED: u64 = 123;

# spin_on::spin_on(async {
assert_eq!(stream::race_with_seed(once(1), pending(), SEED).next().await, Some(1));
assert_eq!(stream::race_with_seed(pending(), once(2), SEED).next().await, Some(2));

// One of the two stream is randomly chosen as the winner.
let res = stream::race_with_seed(once(1), once(2), SEED).next().await;
# })
```

```rust
fn race_with_seed<T, S1, S2>(stream1: S1, stream2: S2, seed: u64) -> Race<S1, S2>
```



## futures_lite::stream::repeat

*Function*

Creates an infinite stream that yields the same item repeatedly.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut s = stream::repeat(7);

assert_eq!(s.next().await, Some(7));
assert_eq!(s.next().await, Some(7));
# })
```

```rust
fn repeat<T>(item: T) -> Repeat<T>
```



## futures_lite::stream::repeat_with

*Function*

Creates an infinite stream from a closure that generates items.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut s = stream::repeat_with(|| 7);

assert_eq!(s.next().await, Some(7));
assert_eq!(s.next().await, Some(7));
# })
```

```rust
fn repeat_with<T, F>(repeater: F) -> RepeatWith<F>
```



## futures_lite::stream::stop_after_future

*Function*

Take elements from this stream until the provided future resolves.

This function will take elements from the stream until the provided
stopping future `fut` resolves. Once the `fut` future becomes ready,
this stream combinator will always return that the stream is done.

The stopping future may return any type. Once the stream is stopped
the result of the stopping future may be accessed with `StopAfterFuture::take_result()`.
The stream may also be resumed with `StopAfterFuture::take_future()`.
See the documentation of [`StopAfterFuture`] for more information.

```
use futures_lite::stream::{self, StreamExt, stop_after_future};
use futures_lite::future;
use std::task::Poll;

let stream = stream::iter(1..=10);

# spin_on::spin_on(async {
let mut i = 0;
let stop_fut = future::poll_fn(|_cx| {
    i += 1;
    if i <= 5 {
        Poll::Pending
    } else {
        Poll::Ready(())
    }
});

let stream = stop_after_future(stream, stop_fut);

assert_eq!(vec![1, 2, 3, 4, 5], stream.collect::<Vec<_>>().await);
# });

```rust
fn stop_after_future<S, F>(stream: S, future: F) -> StopAfterFuture<S, F>
```



## futures_lite::stream::try_unfold

*Function*

Creates a stream from a seed value and a fallible async closure operating on it.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let s = stream::try_unfold(0, |mut n| async move {
    if n < 2 {
        let m = n + 1;
        Ok(Some((n, m)))
    } else {
        std::io::Result::Ok(None)
    }
});

let v: Vec<i32> = s.try_collect().await?;
assert_eq!(v, [0, 1]);
# std::io::Result::Ok(()) });
```

```rust
fn try_unfold<T, E, F, Fut, Item>(init: T, f: F) -> TryUnfold<T, F, Fut>
```



## futures_lite::stream::unfold

*Function*

Creates a stream from a seed value and an async closure operating on it.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let s = stream::unfold(0, |mut n| async move {
    if n < 2 {
        let m = n + 1;
        Some((n, m))
    } else {
        None
    }
});

let v: Vec<i32> = s.collect().await;
assert_eq!(v, [0, 1]);
# })
```

```rust
fn unfold<T, F, Fut, Item>(seed: T, f: F) -> Unfold<T, F, Fut>
```



