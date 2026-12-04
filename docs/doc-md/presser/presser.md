**presser**

# Module: presser

## Contents

**Structs**

- [`BorrowedRawAllocation`](#borrowedrawallocation) - Represents the unique borrow of a contiguous piece of a single allocation with some layout that is used as a
- [`CopyRecord`](#copyrecord) - Record of the results of a copy operation
- [`RawAllocation`](#rawallocation) - Represents a contiguous piece of a single allocation with some layout.

**Enums**

- [`CopyError`](#copyerror) - An error that may occur during a copy operation.

**Functions**

- [`clone_into_maybe_uninit_slice`](#clone_into_maybe_uninit_slice) - Clones the elements from `src` to `dst`, returning a mutable reference to the now initialized contents of `dst`.
- [`copy_from_iter_to_offset_with_align_packed`](#copy_from_iter_to_offset_with_align_packed) - Like [`copy_from_iter_to_offset_with_align`] except that
- [`copy_from_slice_to_offset`](#copy_from_slice_to_offset) - Copies from `slice` into the memory represented by `dst` starting at a minimum location
- [`copy_from_slice_to_offset_with_align`](#copy_from_slice_to_offset_with_align) - Copies from `slice` into the memory represented by `dst` starting at a minimum location
- [`copy_into_maybe_uninit_slice`](#copy_into_maybe_uninit_slice) - Copies the elements from `src` to `dst`, returning a mutable reference to the now initialized contents of `dst`.
- [`copy_to_offset`](#copy_to_offset) - Copies `src` into the memory represented by `dst` starting at a minimum location
- [`copy_to_offset_with_align`](#copy_to_offset_with_align) - Copies `src` into the memory represented by `dst` starting at a minimum location

**Traits**

- [`Slab`](#slab) - Represents a contiguous piece of a single allocation with some layout that is used as a

---

## presser::BorrowedRawAllocation

*Struct*

Represents the unique borrow of a contiguous piece of a single allocation with some layout that is used as a
data copying destination. May be wholly or partially uninitialized.

This type can only be obtained through the [`borrow_as_slab`][`RawAllocation::borrow_as_slab`] method on [`RawAllocation`].

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Slab**
  - `fn base_ptr(self: &Self) -> *const u8`
  - `fn base_ptr_mut(self: & mut Self) -> *mut u8`
  - `fn size(self: &Self) -> usize`



## presser::CopyError

*Enum*

An error that may occur during a copy operation.

**Variants:**
- `OutOfMemory` - Copy would exceed the end of the allocation
- `OffsetOutOfBounds` - Requested to copy to an offset outside the bounds of the allocation
- `InvalidLayout` - Computed invalid layout for copy operation, probably caused by incredibly large size, offset, or min-alignment parameters

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(_err: LayoutError) -> Self`



## presser::CopyRecord

*Struct*

Record of the results of a copy operation

**Fields:**
- `copy_start_offset: usize` - The offset from the start of the allocation, in bytes, at which the
- `copy_end_offset: usize` - The offset from the start of the allocation, in bytes, at which the
- `copy_end_offset_padded: usize` - The offset from the start of the allocation, in bytes, at which the

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## presser::RawAllocation

*Struct*

Represents a contiguous piece of a single allocation with some layout.
May be wholly or partially uninitialized.

This exists as a convenient way to get access to a type implementing [`Slab`]
when dealing with your own raw allocations/buffers if you don't want to or
cannot implement [`Slab`] for another native type.

**Fields:**
- `base_ptr: core::ptr::NonNull<u8>` - A pointer to the base address of the allocation
- `size: usize` - The size of the allocation in bytes

**Methods:**

- `fn from_raw_parts(base_ptr: NonNull<u8>, size: usize) -> Self` - Create a new [`RawAllocation`] from a pointer and size.
- `fn borrow_as_slab<'a>(self: &'a  mut Self) -> BorrowedRawAllocation<'a>` - Asserts that we are uniquely borrowing the memory range represented by `self` for



## presser::Slab

*Trait*

Represents a contiguous piece of a single allocation with some layout that is used as a
data copying destination. May be wholly or partially uninitialized.

This trait is *basically* equivalent to implementing `Deref`/`DerefMut` with
`Target = [MaybeUninit<u8>]` in terms of safety requirements. It is a separate
trait for the extra flexibility having a trait we own provides: namely, the ability
to implement it on foreign types.

# Safety

Implementors of this trait must ensure these guarantees:

- The memory range represented by `base_ptr` and `size` **may** be wholly or partially uninitialized
- `base_ptr` **must** point to a valid, single allocation of at least `size` bytes.
- `size` **must not** be greater than `isize::MAX`

Assume the lifetime of a shared borrow of self is named `'a`:

- `base_ptr` **must** be [valid][`core::ptr#safety`] for `'a`
- `base_ptr` **must *not*** be mutably aliased for `'a`
    - It is necessary but not sufficient for this requirement that
**no outside *mutable* references** may exist to its data, even if they are unused by user code.

Assume the lifetime of a mutable borrow of self is named `'a`:

- `base_ptr_mut` **must** be [valid][`core::ptr#safety`] for `'a`
- `base_ptr_mut` **must *not*** be aliased at all for `'a`
    - It is necessary but not sufficient for this requirement that
**no outside references** may exist to its data, even if they are unused by user code.

Also see the [crate-level safety documentation][`crate#safety`].

**Methods:**

- `base_ptr`: Get a pointer to the beginning of the allocation represented by `self`.
- `base_ptr_mut`: Get a pointer to the beginning of the allocation represented by `self`.
- `size`: Get the size of the allocation represented by `self`.
- `as_maybe_uninit_bytes`: Interpret a portion of `self` as a slice of [`MaybeUninit<u8>`]. This is likely not
- `as_maybe_uninit_bytes_mut`: Interpret a portion of `self` as a mutable slice of [`MaybeUninit<u8>`].
- `assume_initialized_as_bytes`: Interpret `self` as a byte slice. This assumes that **all bytes**
- `assume_initialized_as_bytes_mut`: Interpret `self` as a mutable byte slice. This assumes that **all bytes**
- `assume_range_initialized_as_bytes`: Interpret a range of `self` as a byte slice. This assumes that **all bytes**
- `assume_range_initialized_as_bytes_mut`: Interpret a range of `self` as a mutable byte slice. This assumes that **all bytes**



## presser::clone_into_maybe_uninit_slice

*Function*

Clones the elements from `src` to `dst`, returning a mutable reference to the now initialized contents of `dst`.
Any already initialized elements will not be dropped.

If `T` implements `Copy`, use [`copy_into_maybe_uninit_slice`]

This is similar to [`slice::clone_from_slice`] but does not drop existing elements. This is identical to the implementation of
the method `write_to_slice_cloned` on [`MaybeUninit`], but that API is as yet unstable.

# Panics

This function will panic if the two slices have different lengths, or if the implementation of `Clone` panics.

If there is a panic, the already cloned elements will be dropped.

```rust
fn clone_into_maybe_uninit_slice<'a, T>(src: &[T], dst: &'a  mut [core::mem::MaybeUninit<T>]) -> &'a  mut [T]
```



## presser::copy_from_iter_to_offset_with_align_packed

*Function*

Like [`copy_from_iter_to_offset_with_align`] except that
alignment between elements yielded by the iterator will ignore `min_alignment`
and rather only be aligned to the alignment of `T`.

Because of this, only one [`CopyRecord`] is returned specifying the record of the
entire block of copied data. If the `src` iterator is empty, returns `None`.

```rust
fn copy_from_iter_to_offset_with_align_packed<T, Iter, S>(src: Iter, dst: & mut S, start_offset: usize, min_alignment: usize) -> Result<Option<CopyRecord>, CopyError>
```



## presser::copy_from_slice_to_offset

*Function*

Copies from `slice` into the memory represented by `dst` starting at a minimum location
of `start_offset` bytes past the start of `self`.

- `start_offset` is the offset into the allocation represented by `dst`,
in bytes, before which any copied data will *certainly not* be placed. However,
the actual beginning of the copied data may not be exactly at `start_offset` if
padding bytes are needed to satisfy alignment requirements. The actual beginning
of the copied bytes is contained in the returned [`CopyRecord`].

# Safety

This function is safe on its own, however it is very possible to do unsafe
things if you read the copied data in the wrong way. See the
[crate-level Safety documentation][`crate#safety`] for more.

```rust
fn copy_from_slice_to_offset<T, S>(src: &[T], dst: & mut S, start_offset: usize) -> Result<CopyRecord, CopyError>
```



## presser::copy_from_slice_to_offset_with_align

*Function*

Copies from `slice` into the memory represented by `dst` starting at a minimum location
of `start_offset` bytes past the start of `dst`.

- `start_offset` is the offset into the allocation represented by `dst`,
in bytes, before which any copied data will *certainly not* be placed. However,
the actual beginning of the copied data may not be exactly at `start_offset` if
padding bytes are needed to satisfy alignment requirements. The actual beginning
of the copied bytes is contained in the returned [`CopyRecord`].
- `min_alignment` is the minimum alignment to which the copy will be aligned. The
copy may not actually be aligned to `min_alignment` depending on the alignment requirements
of `T` and the underlying allocation.
    - The whole data of the slice will be copied directly, so, alignment between elements
ignores `min_alignment`.

# Safety

This function is safe on its own, however it is very possible to do unsafe
things if you read the copied data in the wrong way. See the
[crate-level Safety documentation][`crate#safety`] for more.

```rust
fn copy_from_slice_to_offset_with_align<T, S>(src: &[T], dst: & mut S, start_offset: usize, min_alignment: usize) -> Result<CopyRecord, CopyError>
```



## presser::copy_into_maybe_uninit_slice

*Function*

Copies the elements from `src` to `dst`, returning a mutable reference to the now initialized contents of `dst`.

If `T` does not implement `Copy`, use [`clone_into_maybe_uninit_slice`]

This is similar to [`slice::copy_from_slice`]. This is identical to the implementation of the method
`write_to_slice` on [`MaybeUninit`], but that API is as yet unstable.

# Panics

This function will panic if the two slices have different lengths.

```rust
fn copy_into_maybe_uninit_slice<'a, T>(src: &[T], dst: &'a  mut [core::mem::MaybeUninit<T>]) -> &'a  mut [T]
```



## presser::copy_to_offset

*Function*

Copies `src` into the memory represented by `dst` starting at a minimum location
of `start_offset` bytes past the start of `dst`.

- `start_offset` is the offset into the allocation represented by `dst`,
in bytes, before which any copied data will *certainly not* be placed. However,
the actual beginning of the copied data may not be exactly at `start_offset` if
padding bytes are needed to satisfy alignment requirements. The actual beginning
of the copied bytes is contained in the returned [`CopyRecord`].

# Safety

This function is safe on its own, however it is very possible to do unsafe
things if you read the copied data in the wrong way. See the
[crate-level Safety documentation][`crate#safety`] for more.

```rust
fn copy_to_offset<T, S>(src: &T, dst: & mut S, start_offset: usize) -> Result<CopyRecord, CopyError>
```



## presser::copy_to_offset_with_align

*Function*

Copies `src` into the memory represented by `dst` starting at a minimum location
of `start_offset` bytes past the start of `dst` and with minimum alignment
`min_alignment`.

- `start_offset` is the offset into the allocation represented by `dst`,
in bytes, before which any copied data will *certainly not* be placed. However,
the actual beginning of the copied data may not be exactly at `start_offset` if
padding bytes are needed to satisfy alignment requirements. The actual beginning
of the copied bytes is contained in the returned [`CopyRecord`].
- `min_alignment` is the minimum alignment to which the copy will be aligned. The
copy may not actually be aligned to `min_alignment` depending on the alignment requirements
of `T`.

# Safety

This function is safe on its own, however it is very possible to do unsafe
things if you read the copied data in the wrong way. See the
[crate-level Safety documentation][`crate#safety`] for more.

```rust
fn copy_to_offset_with_align<T, S>(src: &T, dst: & mut S, start_offset: usize, min_alignment: usize) -> Result<CopyRecord, CopyError>
```



