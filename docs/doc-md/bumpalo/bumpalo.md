**bumpalo**

# Module: bumpalo

## Contents

**Structs**

- [`Bump`](#bump) -  An arena to bump allocate into.
- [`ChunkIter`](#chunkiter) - An iterator over each chunk of allocated memory that
- [`ChunkRawIter`](#chunkrawiter) - An iterator over raw pointers to chunks of allocated memory that this

**Enums**

- [`AllocOrInitError`](#allocoriniterror) - An error returned from [`Bump::try_alloc_try_with`].

---

## bumpalo::AllocOrInitError

*Enum*

An error returned from [`Bump::try_alloc_try_with`].

**Generic Parameters:**
- E

**Variants:**
- `Alloc(AllocErr)` - Indicates that the initial allocation failed.
- `Init(E)` - Indicates that the initializer failed with the contained error after

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(e: AllocErr) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bumpalo::Bump

*Struct*

 An arena to bump allocate into.

 ## No `Drop`s

 Objects that are bump-allocated will never have their [`Drop`] implementation
 called &mdash; unless you do it manually yourself. This makes it relatively
 easy to leak memory or other resources.

 If you have a type which internally manages

 * an allocation from the global heap (e.g. [`Vec<T>`]),
 * open file descriptors (e.g. [`std::fs::File`]), or
 * any other resource that must be cleaned up (e.g. an `mmap`)

 and relies on its `Drop` implementation to clean up the internal resource,
 then if you allocate that type with a `Bump`, you need to find a new way to
 clean up after it yourself.

 Potential solutions are:

 * Using [`bumpalo::boxed::Box::new_in`] instead of [`Bump::alloc`], that
   will drop wrapped values similarly to [`std::boxed::Box`]. Note that this
   requires enabling the `"boxed"` Cargo feature for this crate. **This is
   often the easiest solution.**

 * Calling [`drop_in_place`][drop_in_place] or using
   [`std::mem::ManuallyDrop`][manuallydrop] to manually drop these types.

 * Using [`bumpalo::collections::Vec`] instead of [`std::vec::Vec`].

 * Avoiding allocating these problematic types within a `Bump`.

 Note that not calling `Drop` is memory safe! Destructors are never
 guaranteed to run in Rust, you can't rely on them for enforcing memory
 safety.

 [`Drop`]: https://doc.rust-lang.org/std/ops/trait.Drop.html
 [`Vec<T>`]: https://doc.rust-lang.org/std/vec/struct.Vec.html
 [`std::fs::File`]: https://doc.rust-lang.org/std/fs/struct.File.html
 [drop_in_place]: https://doc.rust-lang.org/std/ptr/fn.drop_in_place.html
 [manuallydrop]: https://doc.rust-lang.org/std/mem/struct.ManuallyDrop.html
 [`bumpalo::collections::Vec`]: collections/vec/struct.Vec.html
 [`std::vec::Vec`]: https://doc.rust-lang.org/std/vec/struct.Vec.html
 [`bumpalo::boxed::Box::new_in`]: boxed/struct.Box.html#method.new_in
 [`std::boxed::Box`]: https://doc.rust-lang.org/std/boxed/struct.Box.html

 ## Example

 ```
 use bumpalo::Bump;

 // Create a new bump arena.
 let bump = Bump::new();

 // Allocate values into the arena.
 let forty_two = bump.alloc(42);
 assert_eq!(*forty_two, 42);

 // Mutable references are returned from allocation.
 let mut s = bump.alloc("bumpalo");
 *s = "the bump allocator; and also is a buffalo";
 ```

 ## Allocation Methods Come in Many Flavors

 There are various allocation methods on `Bump`, the simplest being
 [`alloc`][Bump::alloc]. The others exist to satisfy some combination of
 fallible allocation and initialization. The allocation methods are
 summarized in the following table:

 <table>
   <thead>
     <tr>
       <th></th>
       <th>Infallible Allocation</th>
       <th>Fallible Allocation</th>
     </tr>
   </thead>
     <tr>
       <th>By Value</th>
       <td><a href="#method.alloc"><code>alloc</code></a></td>
       <td><a href="#method.try_alloc"><code>try_alloc</code></a></td>
     </tr>
     <tr>
       <th>Infallible Initializer Function</th>
       <td><a href="#method.alloc_with"><code>alloc_with</code></a></td>
       <td><a href="#method.try_alloc_with"><code>try_alloc_with</code></a></td>
     </tr>
     <tr>
       <th>Fallible Initializer Function</th>
       <td><a href="#method.alloc_try_with"><code>alloc_try_with</code></a></td>
       <td><a href="#method.try_alloc_try_with"><code>try_alloc_try_with</code></a></td>
     </tr>
   <tbody>
   </tbody>
 </table>

 ### Fallible Allocation: The `try_alloc_` Method Prefix

 These allocation methods let you recover from out-of-memory (OOM)
 scenarios, rather than raising a panic on OOM.

 ```
 use bumpalo::Bump;

 let bump = Bump::new();

 match bump.try_alloc(MyStruct {
     // ...
 }) {
     Ok(my_struct) => {
         // Allocation succeeded.
     }
     Err(e) => {
         // Out of memory.
     }
 }

 struct MyStruct {
     // ...
 }
 ```

 ### Initializer Functions: The `_with` Method Suffix

 Calling one of the generic `…alloc(x)` methods is essentially equivalent to
 the matching [`…alloc_with(|| x)`](?search=alloc_with). However if you use
 `…alloc_with`, then the closure will not be invoked until after allocating
 space for storing `x` on the heap.

 This can be useful in certain edge-cases related to compiler optimizations.
 When evaluating for example `bump.alloc(x)`, semantically `x` is first put
 on the stack and then moved onto the heap. In some cases, the compiler is
 able to optimize this into constructing `x` directly on the heap, however
 in many cases it does not.

 The `…alloc_with` functions try to help the compiler be smarter. In most
 cases doing for example `bump.try_alloc_with(|| x)` on release mode will be
 enough to help the compiler realize that this optimization is valid and
 to construct `x` directly onto the heap.

 #### Warning

 These functions critically depend on compiler optimizations to achieve their
 desired effect. This means that it is not an effective tool when compiling
 without optimizations on.

 Even when optimizations are on, these functions do not **guarantee** that
 the value is constructed on the heap. To the best of our knowledge no such
 guarantee can be made in stable Rust as of 1.54.

 ### Fallible Initialization: The `_try_with` Method Suffix

 The generic [`…alloc_try_with(|| x)`](?search=_try_with) methods behave
 like the purely `_with` suffixed methods explained above. However, they
 allow for fallible initialization by accepting a closure that returns a
 [`Result`] and will attempt to undo the initial allocation if this closure
 returns [`Err`].

 #### Warning

 If the inner closure returns [`Ok`], space for the entire [`Result`] remains
 allocated inside `self`. This can be a problem especially if the [`Err`]
 variant is larger, but even otherwise there may be overhead for the
 [`Result`]'s discriminant.

 <p><details><summary>Undoing the allocation in the <code>Err</code> case
 always fails if <code>f</code> successfully made any additional allocations
 in <code>self</code>.</summary>

 For example, the following will always leak also space for the [`Result`]
 into this `Bump`, even though the inner reference isn't kept and the [`Err`]
 payload is returned semantically by value:

 ```rust
 let bump = bumpalo::Bump::new();

 let r: Result<&mut [u8; 1000], ()> = bump.alloc_try_with(|| {
     let _ = bump.alloc(0_u8);
     Err(())
 });

 assert!(r.is_err());
 ```

</details></p>

 Since [`Err`] payloads are first placed on the heap and then moved to the
 stack, `bump.…alloc_try_with(|| x)?` is likely to execute more slowly than
 the matching `bump.…alloc(x?)` in case of initialization failure. If this
 happens frequently, using the plain un-suffixed method may perform better.

 [`Result`]: https://doc.rust-lang.org/std/result/enum.Result.html
 [`Ok`]: https://doc.rust-lang.org/std/result/enum.Result.html#variant.Ok
 [`Err`]: https://doc.rust-lang.org/std/result/enum.Result.html#variant.Err

 ### `Bump` Allocation Limits

 `bumpalo` supports setting a limit on the maximum bytes of memory that can
 be allocated for use in a particular `Bump` arena. This limit can be set and removed with
 [`set_allocation_limit`][Bump::set_allocation_limit].
 The allocation limit is only enforced when allocating new backing chunks for
 a `Bump`. Updating the allocation limit will not affect existing allocations
 or any future allocations within the `Bump`'s current chunk.

 #### Example

 ```
 let bump = bumpalo::Bump::new();

 assert_eq!(bump.allocation_limit(), None);
 bump.set_allocation_limit(Some(0));

 assert!(bump.try_alloc(5).is_err());

 bump.set_allocation_limit(Some(6));

 assert_eq!(bump.allocation_limit(), Some(6));

 bump.set_allocation_limit(None);

 assert_eq!(bump.allocation_limit(), None);
 ```

 #### Warning

 Because of backwards compatibility, allocations that fail
 due to allocation limits will not present differently than
 errors due to resource exhaustion.

**Generic Parameters:**
- const MIN_ALIGN

**Methods:**

- `fn with_min_align() -> Self` - Create a new `Bump` that enforces a minimum alignment.
- `fn with_min_align_and_capacity(capacity: usize) -> Self` - Create a new `Bump` that enforces a minimum alignment and starts with
- `fn try_with_min_align_and_capacity(capacity: usize) -> Result<Self, AllocErr>` - Create a new `Bump` that enforces a minimum alignment and starts with
- `fn min_align(self: &Self) -> usize` - Get this bump arena's minimum alignment.
- `fn allocation_limit(self: &Self) -> Option<usize>` - The allocation limit for this arena in bytes.
- `fn set_allocation_limit(self: &Self, limit: Option<usize>)` - Set the allocation limit in bytes for this arena.
- `fn reset(self: & mut Self)` - Reset this bump allocator.
- `fn alloc<T>(self: &Self, val: T) -> & mut T` - Allocate an object in this `Bump` and return an exclusive reference to
- `fn try_alloc<T>(self: &Self, val: T) -> Result<& mut T, AllocErr>` - Try to allocate an object in this `Bump` and return an exclusive
- `fn alloc_with<F, T>(self: &Self, f: F) -> & mut T` - Pre-allocate space for an object in this `Bump`, initializes it using
- `fn try_alloc_with<F, T>(self: &Self, f: F) -> Result<& mut T, AllocErr>` - Tries to pre-allocate space for an object in this `Bump`, initializes
- `fn alloc_try_with<F, T, E>(self: &Self, f: F) -> Result<& mut T, E>` - Pre-allocates space for a [`Result`] in this `Bump`, initializes it using
- `fn try_alloc_try_with<F, T, E>(self: &Self, f: F) -> Result<& mut T, AllocOrInitError<E>>` - Tries to pre-allocates space for a [`Result`] in this `Bump`,
- `fn alloc_slice_copy<T>(self: &Self, src: &[T]) -> & mut [T]` - `Copy` a slice into this `Bump` and return an exclusive reference to
- `fn try_alloc_slice_copy<T>(self: &Self, src: &[T]) -> Result<& mut [T], AllocErr>` - Like `alloc_slice_copy`, but does not panic in case of allocation failure.
- `fn alloc_slice_clone<T>(self: &Self, src: &[T]) -> & mut [T]` - `Clone` a slice into this `Bump` and return an exclusive reference to
- `fn try_alloc_slice_clone<T>(self: &Self, src: &[T]) -> Result<& mut [T], AllocErr>` - Like `alloc_slice_clone` but does not panic on failure.
- `fn alloc_str(self: &Self, src: &str) -> & mut str` - `Copy` a string slice into this `Bump` and return an exclusive reference to it.
- `fn try_alloc_str(self: &Self, src: &str) -> Result<& mut str, AllocErr>` - Same as `alloc_str` but does not panic on failure.
- `fn alloc_slice_fill_with<T, F>(self: &Self, len: usize, f: F) -> & mut [T]` - Allocates a new slice of size `len` into this `Bump` and returns an
- `fn alloc_slice_try_fill_with<T, F, E>(self: &Self, len: usize, f: F) -> Result<& mut [T], E>` - Allocates a new slice of size `len` into this `Bump` and returns an
- `fn try_alloc_slice_fill_with<T, F>(self: &Self, len: usize, f: F) -> Result<& mut [T], AllocErr>` - Allocates a new slice of size `len` into this `Bump` and returns an
- `fn alloc_slice_fill_copy<T>(self: &Self, len: usize, value: T) -> & mut [T]` - Allocates a new slice of size `len` into this `Bump` and returns an
- `fn try_alloc_slice_fill_copy<T>(self: &Self, len: usize, value: T) -> Result<& mut [T], AllocErr>` - Same as `alloc_slice_fill_copy` but does not panic on failure.
- `fn alloc_slice_fill_clone<T>(self: &Self, len: usize, value: &T) -> & mut [T]` - Allocates a new slice of size `len` slice into this `Bump` and return an
- `fn try_alloc_slice_fill_clone<T>(self: &Self, len: usize, value: &T) -> Result<& mut [T], AllocErr>` - Like `alloc_slice_fill_clone` but does not panic on failure.
- `fn alloc_slice_fill_iter<T, I>(self: &Self, iter: I) -> & mut [T]` - Allocates a new slice of size `len` slice into this `Bump` and return an
- `fn alloc_slice_try_fill_iter<T, I, E>(self: &Self, iter: I) -> Result<& mut [T], E>` - Allocates a new slice of size `len` slice into this `Bump` and return an
- `fn try_alloc_slice_fill_iter<T, I>(self: &Self, iter: I) -> Result<& mut [T], AllocErr>` - Allocates a new slice of size `iter.len()` slice into this `Bump` and return an
- `fn alloc_slice_fill_default<T>(self: &Self, len: usize) -> & mut [T]` - Allocates a new slice of size `len` slice into this `Bump` and return an
- `fn try_alloc_slice_fill_default<T>(self: &Self, len: usize) -> Result<& mut [T], AllocErr>` - Like `alloc_slice_fill_default` but does not panic on failure.
- `fn alloc_layout(self: &Self, layout: Layout) -> NonNull<u8>` - Allocate space for an object with the given `Layout`.
- `fn try_alloc_layout(self: &Self, layout: Layout) -> Result<NonNull<u8>, AllocErr>` - Attempts to allocate space for an object with the given `Layout` or else returns
- `fn chunk_capacity(self: &Self) -> usize` - Gets the remaining capacity in the current chunk (in bytes).
- `fn iter_allocated_chunks(self: & mut Self) -> ChunkIter<MIN_ALIGN>` - Returns an iterator over each chunk of allocated memory that
- `fn iter_allocated_chunks_raw(self: &Self) -> ChunkRawIter<MIN_ALIGN>` - Returns an iterator over raw pointers to chunks of allocated memory that
- `fn allocated_bytes(self: &Self) -> usize` - Calculates the number of bytes currently allocated across all chunks in
- `fn allocated_bytes_including_metadata(self: &Self) -> usize` - Calculates the number of bytes requested from the Rust allocator for this `Bump`.
- `fn new() -> Self` - Construct a new arena to bump allocate into.
- `fn try_new() -> Result<Self, AllocErr>` - Attempt to construct a new arena to bump allocate into.
- `fn with_capacity(capacity: usize) -> Self` - Construct a new arena with the specified byte capacity to bump allocate
- `fn try_with_capacity(capacity: usize) -> Result<Self, AllocErr>` - Attempt to construct a new arena with the specified byte capacity to

**Traits:** Send

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bumpalo::ChunkIter

*Struct*

An iterator over each chunk of allocated memory that
an arena has bump allocated into.

The chunks are returned ordered by allocation time, with the most recently
allocated chunk being returned first.

The values inside each chunk are also ordered by allocation time, with the most
recent allocation being earlier in the slice.

This struct is created by the [`iter_allocated_chunks`] method on
[`Bump`]. See that function for a safety description regarding reading from the returned items.

[`Bump`]: struct.Bump.html
[`iter_allocated_chunks`]: struct.Bump.html#method.iter_allocated_chunks

**Generic Parameters:**
- 'a
- const MIN_ALIGN

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bumpalo::ChunkRawIter

*Struct*

An iterator over raw pointers to chunks of allocated memory that this
arena has bump allocated into.

See [`ChunkIter`] for details regarding the returned chunks.

This struct is created by the [`iter_allocated_chunks_raw`] method on
[`Bump`]. See that function for a safety description regarding reading from
the returned items.

[`Bump`]: struct.Bump.html
[`iter_allocated_chunks_raw`]: struct.Bump.html#method.iter_allocated_chunks_raw

**Generic Parameters:**
- 'a
- const MIN_ALIGN

**Traits:** FusedIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<(*mut u8, usize)>`



