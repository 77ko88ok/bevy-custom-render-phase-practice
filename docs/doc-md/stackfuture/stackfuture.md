**stackfuture**

# Module: stackfuture

## Contents

**Structs**

- [`IntoStackFutureError`](#intostackfutureerror) - Captures information about why a future could not be converted into a [`StackFuture`]
- [`StackFuture`](#stackfuture) - A wrapper that stores a future in space allocated by the container

---

## stackfuture::IntoStackFutureError

*Struct*

Captures information about why a future could not be converted into a [`StackFuture`]

It also contains the original future so that callers can still run the future in error
recovery paths, such as by boxing the future instead of wrapping it in [`StackFuture`].

**Generic Parameters:**
- F

**Methods:**

- `fn insufficient_space(self: &Self) -> bool` - Returns true if the target [`StackFuture`] was too small to hold the given future.
- `fn alignment_too_small(self: &Self) -> bool` - Returns true if the target [`StackFuture`]'s alignment was too small to accommodate the given future.
- `fn required_alignment(self: &Self) -> usize` - Returns the alignment of the wrapped future.
- `fn required_space(self: &Self) -> usize` - Returns the size of the wrapped future.
- `fn available_alignment(self: &Self) -> usize` - Returns the alignment of the target [`StackFuture`], which is also the maximum alignment
- `fn available_space(self: &Self) -> usize` - Returns the amount of space that was available in the target [`StackFuture`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## stackfuture::StackFuture

*Struct*

A wrapper that stores a future in space allocated by the container

Often this space comes from the calling function's stack, but it could just
as well come from some other allocation.

A `StackFuture` can be used to emulate async functions in dyn Trait objects.
For example:

```
# use stackfuture::*;
trait PseudoAsyncTrait {
    fn do_something(&self) -> StackFuture<'_, (), { 512 }>;
}

impl PseudoAsyncTrait for i32 {
    fn do_something(&self) -> StackFuture<'_, (), { 512 }> {
        StackFuture::from(async {
            // function body goes here
        })
    }
}

async fn use_dyn_async_trait(x: &dyn PseudoAsyncTrait) {
    x.do_something().await;
}

async fn call_with_dyn_async_trait() {
    use_dyn_async_trait(&42).await;
}
```

This example defines `PseudoAsyncTrait` with a single method `do_something`.
The `do_something` method can be called as if it were declared as
`async fn do_something(&self)`. To implement `do_something`, the easiest thing
to do is to wrap the body of the function in `StackFuture::from(async { ... })`,
which creates an anonymous future for the body and stores it in a `StackFuture`.

Because `StackFuture` does not know the size of the future it wraps, the maximum
size of the future must be specified in the `STACK_SIZE` parameter. In the example
here, we've used a stack size of 512, which is probably much larger than necessary
but would accommodate many futures besides the simple one we've shown here.

`StackFuture` ensures when wrapping a future that enough space is available, and
it also respects any alignment requirements for the wrapped future. Note that the
wrapped future's alignment must be less than or equal to that of the overall
`StackFuture` struct.

**Generic Parameters:**
- 'a
- T
- const STACK_SIZE

**Methods:**

- `fn from<F>(future: F) -> Self` - Creates a `StackFuture` from an existing future
- `fn try_from<F>(future: F) -> Result<Self, IntoStackFutureError<F>>` - Attempts to create a `StackFuture` from an existing future
- `fn has_space_for<F>() -> bool` - Determines whether this `StackFuture` can hold a value of type `F`
- `fn has_space_for_val<F>(_: &F) -> bool` - Determines whether this `StackFuture` can hold the referenced value
- `fn has_alignment_for<F>() -> bool` - Determines whether this `StackFuture`'s alignment is compatible with the
- `fn has_alignment_for_val<F>(_: &F) -> bool` - Determines whether this `StackFuture`'s alignment is compatible with the

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut Context) -> Poll<<Self as >::Output>`



