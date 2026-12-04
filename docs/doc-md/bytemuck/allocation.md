**bytemuck > allocation**

# Module: allocation

## Contents

**Structs**

- [`BoxBytes`](#boxbytes) - As `Box<[u8]>`, but remembers the original alignment.

**Functions**

- [`box_bytes_of`](#box_bytes_of) - Re-interprets `Box<T>` as `BoxBytes`.
- [`cast_arc`](#cast_arc) - As [`try_cast_arc`], but unwraps for you.
- [`cast_box`](#cast_box) - As [`try_cast_box`], but unwraps for you.
- [`cast_rc`](#cast_rc) - As [`try_cast_rc`], but unwraps for you.
- [`cast_slice_arc`](#cast_slice_arc) - As [`try_cast_slice_arc`], but unwraps for you.
- [`cast_slice_box`](#cast_slice_box) - As [`try_cast_slice_box`], but unwraps for you.
- [`cast_slice_rc`](#cast_slice_rc) - As [`try_cast_slice_rc`], but unwraps for you.
- [`cast_vec`](#cast_vec) - As [`try_cast_vec`], but unwraps for you.
- [`from_box_bytes`](#from_box_bytes) - Re-interprets `BoxBytes` as `Box<T>`.
- [`pod_collect_to_vec`](#pod_collect_to_vec) - This "collects" a slice of pod data into a vec of a different pod type.
- [`try_cast_arc`](#try_cast_arc) - Attempts to cast the content type of a [`Arc`].
- [`try_cast_box`](#try_cast_box) - Attempts to cast the content type of a [`Box`].
- [`try_cast_rc`](#try_cast_rc) - Attempts to cast the content type of a [`Rc`].
- [`try_cast_slice_arc`](#try_cast_slice_arc) - Attempts to cast the content type of a `Arc<[T]>`.
- [`try_cast_slice_box`](#try_cast_slice_box) - Attempts to cast the content type of a `Box<[T]>`.
- [`try_cast_slice_rc`](#try_cast_slice_rc) - Attempts to cast the content type of a `Rc<[T]>`.
- [`try_cast_vec`](#try_cast_vec) - Attempts to cast the content type of a [`Vec`].
- [`try_from_box_bytes`](#try_from_box_bytes) - Re-interprets `BoxBytes` as `Box<T>`.
- [`try_zeroed_box`](#try_zeroed_box) - Allocates a `Box<T>` with all of the contents being zeroed out.
- [`try_zeroed_slice_box`](#try_zeroed_slice_box) - Allocates a `Box<[T]>` with all contents being zeroed out.
- [`try_zeroed_vec`](#try_zeroed_vec) - Allocates a `Vec<T>` of length and capacity exactly equal to `length` and
- [`zeroed_box`](#zeroed_box) - As [`try_zeroed_box`], but unwraps for you.
- [`zeroed_slice_box`](#zeroed_slice_box) - As [`try_zeroed_slice_box`], but unwraps for you.
- [`zeroed_vec`](#zeroed_vec) - As [`try_zeroed_vec`] but unwraps for you

**Traits**

- [`TransparentWrapperAlloc`](#transparentwrapperalloc) - An extension trait for `TransparentWrapper` and alloc types.

---

## bytemuck::allocation::BoxBytes

*Struct*

As `Box<[u8]>`, but remembers the original alignment.

**Methods:**

- `fn from_raw_parts(ptr: NonNull<u8>, layout: Layout) -> Self` - Constructs a `BoxBytes` from its raw parts.
- `fn into_raw_parts(self: Self) -> (NonNull<u8>, Layout)` - Deconstructs a `BoxBytes` into its raw parts.
- `fn layout(self: &Self) -> Layout` - Returns the original layout.

**Traits:** Sync, Send

**Trait Implementations:**

- **From**
  - `fn from(value: Box<T>) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Drop**
  - `fn drop(self: & mut Self)`



## bytemuck::allocation::TransparentWrapperAlloc

*Trait*

An extension trait for `TransparentWrapper` and alloc types.

**Methods:**

- `wrap_vec`: Convert a vec of the inner type into a vec of the wrapper type.
- `wrap_box`: Convert a box to the inner type into a box to the wrapper
- `wrap_rc`: Convert an [`Rc`] to the inner type into an `Rc` to the wrapper type.
- `wrap_arc`: Convert an [`Arc`] to the inner type into an `Arc` to the wrapper type.
- `peel_vec`: Convert a vec of the wrapper type into a vec of the inner type.
- `peel_box`: Convert a box to the wrapper type into a box to the inner
- `peel_rc`: Convert an [`Rc`] to the wrapper type into an `Rc` to the inner type.
- `peel_arc`: Convert an [`Arc`] to the wrapper type into an `Arc` to the inner type.



## bytemuck::allocation::box_bytes_of

*Function*

Re-interprets `Box<T>` as `BoxBytes`.

`T` must be either [`Sized`] and [`NoUninit`],
[`[U]`](slice) where `U: NoUninit`, or [`str`].

```rust
fn box_bytes_of<T>(input: alloc::boxed::Box<T>) -> BoxBytes
```



## bytemuck::allocation::cast_arc

*Function*

As [`try_cast_arc`], but unwraps for you.

```rust
fn cast_arc<A, B>(input: alloc::sync::Arc<A>) -> alloc::sync::Arc<B>
```



## bytemuck::allocation::cast_box

*Function*

As [`try_cast_box`], but unwraps for you.

```rust
fn cast_box<A, B>(input: alloc::boxed::Box<A>) -> alloc::boxed::Box<B>
```



## bytemuck::allocation::cast_rc

*Function*

As [`try_cast_rc`], but unwraps for you.

```rust
fn cast_rc<A, B>(input: alloc::rc::Rc<A>) -> alloc::rc::Rc<B>
```



## bytemuck::allocation::cast_slice_arc

*Function*

As [`try_cast_slice_arc`], but unwraps for you.

```rust
fn cast_slice_arc<A, B>(input: alloc::sync::Arc<[A]>) -> alloc::sync::Arc<[B]>
```



## bytemuck::allocation::cast_slice_box

*Function*

As [`try_cast_slice_box`], but unwraps for you.

```rust
fn cast_slice_box<A, B>(input: alloc::boxed::Box<[A]>) -> alloc::boxed::Box<[B]>
```



## bytemuck::allocation::cast_slice_rc

*Function*

As [`try_cast_slice_rc`], but unwraps for you.

```rust
fn cast_slice_rc<A, B>(input: alloc::rc::Rc<[A]>) -> alloc::rc::Rc<[B]>
```



## bytemuck::allocation::cast_vec

*Function*

As [`try_cast_vec`], but unwraps for you.

```rust
fn cast_vec<A, B>(input: alloc::vec::Vec<A>) -> alloc::vec::Vec<B>
```



## bytemuck::allocation::from_box_bytes

*Function*

Re-interprets `BoxBytes` as `Box<T>`.

`T` must be either [`Sized`] + [`AnyBitPattern`], or
[`[U]`](slice) where `U: AnyBitPattern`.

## Panics

This is [`try_from_box_bytes`] but will panic on error and the input will be
dropped.

```rust
fn from_box_bytes<T>(input: BoxBytes) -> alloc::boxed::Box<T>
```



## bytemuck::allocation::pod_collect_to_vec

*Function*

This "collects" a slice of pod data into a vec of a different pod type.

Unlike with [`cast_slice`] and [`cast_slice_mut`], this will always work.

The output vec will be of a minimal size/capacity to hold the slice given.

```rust
# use bytemuck::*;
let halfwords: [u16; 4] = [5, 6, 7, 8];
let vec_of_words: Vec<u32> = pod_collect_to_vec(&halfwords);
if cfg!(target_endian = "little") {
  assert_eq!(&vec_of_words[..], &[0x0006_0005, 0x0008_0007][..])
} else {
  assert_eq!(&vec_of_words[..], &[0x0005_0006, 0x0007_0008][..])
}
```

```rust
fn pod_collect_to_vec<A, B>(src: &[A]) -> alloc::vec::Vec<B>
```



## bytemuck::allocation::try_cast_arc

*Function*

Attempts to cast the content type of a [`Arc`].

On failure you get back an error along with the starting `Arc`.

The bounds on this function are the same as [`cast_mut`], because a user
could call `Rc::get_unchecked_mut` on the output, which could be observable
in the input.

## Failure

* The start and end content type of the `Arc` must have the exact same
  alignment.
* The start and end size of the `Arc` must have the exact same size.

```rust
fn try_cast_arc<A, B>(input: alloc::sync::Arc<A>) -> Result<alloc::sync::Arc<B>, (PodCastError, alloc::sync::Arc<A>)>
```



## bytemuck::allocation::try_cast_box

*Function*

Attempts to cast the content type of a [`Box`].

On failure you get back an error along with the starting `Box`.

## Failure

* The start and end content type of the `Box` must have the exact same
  alignment.
* The start and end size of the `Box` must have the exact same size.

```rust
fn try_cast_box<A, B>(input: alloc::boxed::Box<A>) -> Result<alloc::boxed::Box<B>, (PodCastError, alloc::boxed::Box<A>)>
```



## bytemuck::allocation::try_cast_rc

*Function*

Attempts to cast the content type of a [`Rc`].

On failure you get back an error along with the starting `Rc`.

The bounds on this function are the same as [`cast_mut`], because a user
could call `Rc::get_unchecked_mut` on the output, which could be observable
in the input.

## Failure

* The start and end content type of the `Rc` must have the exact same
  alignment.
* The start and end size of the `Rc` must have the exact same size.

```rust
fn try_cast_rc<A, B>(input: alloc::rc::Rc<A>) -> Result<alloc::rc::Rc<B>, (PodCastError, alloc::rc::Rc<A>)>
```



## bytemuck::allocation::try_cast_slice_arc

*Function*

Attempts to cast the content type of a `Arc<[T]>`.

On failure you get back an error along with the starting `Arc<[T]>`.

The bounds on this function are the same as [`cast_mut`], because a user
could call `Rc::get_unchecked_mut` on the output, which could be observable
in the input.

## Failure

* The start and end content type of the `Arc<[T]>` must have the exact same
  alignment.
* The start and end content size in bytes of the `Arc<[T]>` must be the
  exact same.

```rust
fn try_cast_slice_arc<A, B>(input: alloc::sync::Arc<[A]>) -> Result<alloc::sync::Arc<[B]>, (PodCastError, alloc::sync::Arc<[A]>)>
```



## bytemuck::allocation::try_cast_slice_box

*Function*

Attempts to cast the content type of a `Box<[T]>`.

On failure you get back an error along with the starting `Box<[T]>`.

## Failure

* The start and end content type of the `Box<[T]>` must have the exact same
  alignment.
* The start and end content size in bytes of the `Box<[T]>` must be the
  exact same.

```rust
fn try_cast_slice_box<A, B>(input: alloc::boxed::Box<[A]>) -> Result<alloc::boxed::Box<[B]>, (PodCastError, alloc::boxed::Box<[A]>)>
```



## bytemuck::allocation::try_cast_slice_rc

*Function*

Attempts to cast the content type of a `Rc<[T]>`.

On failure you get back an error along with the starting `Rc<[T]>`.

The bounds on this function are the same as [`cast_mut`], because a user
could call `Rc::get_unchecked_mut` on the output, which could be observable
in the input.

## Failure

* The start and end content type of the `Rc<[T]>` must have the exact same
  alignment.
* The start and end content size in bytes of the `Rc<[T]>` must be the exact
  same.

```rust
fn try_cast_slice_rc<A, B>(input: alloc::rc::Rc<[A]>) -> Result<alloc::rc::Rc<[B]>, (PodCastError, alloc::rc::Rc<[A]>)>
```



## bytemuck::allocation::try_cast_vec

*Function*

Attempts to cast the content type of a [`Vec`].

On failure you get back an error along with the starting `Vec`.

## Failure

* The start and end content type of the `Vec` must have the exact same
  alignment.
* The start and end content size in bytes of the `Vec` must be the exact
  same.
* The start and end capacity in bytes of the `Vec` must be the exact same.

```rust
fn try_cast_vec<A, B>(input: alloc::vec::Vec<A>) -> Result<alloc::vec::Vec<B>, (PodCastError, alloc::vec::Vec<A>)>
```



## bytemuck::allocation::try_from_box_bytes

*Function*

Re-interprets `BoxBytes` as `Box<T>`.

`T` must be either [`Sized`] + [`AnyBitPattern`], or
[`[U]`](slice) where `U: AnyBitPattern`.

Returns `Err`:
* If the input isn't aligned for `T`.
* If `T: Sized` and the input's length isn't exactly the size of `T`.
* If `T = [U]` and the input's length isn't exactly a multiple of the size
  of `U`.

```rust
fn try_from_box_bytes<T>(input: BoxBytes) -> Result<alloc::boxed::Box<T>, (PodCastError, BoxBytes)>
```



## bytemuck::allocation::try_zeroed_box

*Function*

Allocates a `Box<T>` with all of the contents being zeroed out.

This uses the global allocator to create a zeroed allocation and _then_
turns it into a Box. In other words, it's 100% assured that the zeroed data
won't be put temporarily on the stack. You can make a box of any size
without fear of a stack overflow.

## Failure

This fails if the allocation fails.

```rust
fn try_zeroed_box<T>() -> Result<alloc::boxed::Box<T>, ()>
```



## bytemuck::allocation::try_zeroed_slice_box

*Function*

Allocates a `Box<[T]>` with all contents being zeroed out.

This uses the global allocator to create a zeroed allocation and _then_
turns it into a Box. In other words, it's 100% assured that the zeroed data
won't be put temporarily on the stack. You can make a box of any size
without fear of a stack overflow.

## Failure

This fails if the allocation fails, or if a layout cannot be calculated for
the allocation.

```rust
fn try_zeroed_slice_box<T>(length: usize) -> Result<alloc::boxed::Box<[T]>, ()>
```



## bytemuck::allocation::try_zeroed_vec

*Function*

Allocates a `Vec<T>` of length and capacity exactly equal to `length` and
all elements zeroed.

## Failure

This fails if the allocation fails, or if a layout cannot be calculated for
the allocation.

```rust
fn try_zeroed_vec<T>(length: usize) -> Result<alloc::vec::Vec<T>, ()>
```



## bytemuck::allocation::zeroed_box

*Function*

As [`try_zeroed_box`], but unwraps for you.

```rust
fn zeroed_box<T>() -> alloc::boxed::Box<T>
```



## bytemuck::allocation::zeroed_slice_box

*Function*

As [`try_zeroed_slice_box`], but unwraps for you.

```rust
fn zeroed_slice_box<T>(length: usize) -> alloc::boxed::Box<[T]>
```



## bytemuck::allocation::zeroed_vec

*Function*

As [`try_zeroed_vec`] but unwraps for you

```rust
fn zeroed_vec<T>(length: usize) -> alloc::vec::Vec<T>
```



