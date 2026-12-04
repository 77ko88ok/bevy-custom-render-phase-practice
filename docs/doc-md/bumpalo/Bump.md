**bumpalo > Bump**

# Module: Bump

## Contents

**Functions**

- [`alloc`](#alloc) - Allocate an object in this `Bump` and return an exclusive reference to
- [`allocated_bytes`](#allocated_bytes) - Calculates the number of bytes currently allocated across all chunks in
- [`iter_allocated_chunks`](#iter_allocated_chunks) - Returns an iterator over each chunk of allocated memory that
- [`set_allocation_limit`](#set_allocation_limit) - Set the allocation limit in bytes for this arena.
- [`try_alloc_try_with`](#try_alloc_try_with) - Tries to pre-allocates space for a [`Result`] in this `Bump`,

---

## bumpalo::Bump::alloc

*Function*

Allocate an object in this `Bump` and return an exclusive reference to
it.

## Panics

Panics if reserving space for `T` fails.

## Example

```
let bump = bumpalo::Bump::new();
let x = bump.alloc("hello");
assert_eq!(*x, "hello");
```

```rust
fn alloc<T>(self: &Self, val: T) -> & mut T
```



## bumpalo::Bump::allocated_bytes

*Function*

Calculates the number of bytes currently allocated across all chunks in
this bump arena.

If you allocate types of different alignments or types with
larger-than-typical alignment in the same arena, some padding
bytes might get allocated in the bump arena. Note that those padding
bytes will add to this method's resulting sum, so you cannot rely
on it only counting the sum of the sizes of the things
you've allocated in the arena.

The allocated bytes do not include the size of bumpalo's metadata,
so the amount of memory requested from the Rust allocator is higher
than the returned value.

## Example

```
let bump = bumpalo::Bump::new();
let _x = bump.alloc_slice_fill_default::<u32>(5);
let bytes = bump.allocated_bytes();
assert!(bytes >= core::mem::size_of::<u32>() * 5);
```

```rust
fn allocated_bytes(self: &Self) -> usize
```



## bumpalo::Bump::iter_allocated_chunks

*Function*

Returns an iterator over each chunk of allocated memory that
this arena has bump allocated into.

The chunks are returned ordered by allocation time, with the most
recently allocated chunk being returned first, and the least recently
allocated chunk being returned last.

The values inside each chunk are also ordered by allocation time, with
the most recent allocation being earlier in the slice, and the least
recent allocation being towards the end of the slice.

## Safety

Because this method takes `&mut self`, we know that the bump arena
reference is unique and therefore there aren't any active references to
any of the objects we've allocated in it either. This potential aliasing
of exclusive references is one common footgun for unsafe code that we
don't need to worry about here.

However, there could be regions of uninitialized memory used as padding
between allocations, which is why this iterator has items of type
`[MaybeUninit<u8>]`, instead of simply `[u8]`.

The only way to guarantee that there is no padding between allocations
or within allocated objects is if all of these properties hold:

1. Every object allocated in this arena has the same alignment,
   and that alignment is at most 16.
2. Every object's size is a multiple of its alignment.
3. None of the objects allocated in this arena contain any internal
   padding.

If you want to use this `iter_allocated_chunks` method, it is *your*
responsibility to ensure that these properties hold before calling
`MaybeUninit::assume_init` or otherwise reading the returned values.

Finally, you must also ensure that any values allocated into the bump
arena have not had their `Drop` implementations called on them,
e.g. after dropping a [`bumpalo::boxed::Box<T>`][crate::boxed::Box].

## Example

```
let mut bump = bumpalo::Bump::new();

// Allocate a bunch of `i32`s in this bump arena, potentially causing
// additional memory chunks to be reserved.
for i in 0..10000 {
    bump.alloc(i);
}

// Iterate over each chunk we've bump allocated into. This is safe
// because we have only allocated `i32`s in this arena, which fulfills
// the above requirements.
for ch in bump.iter_allocated_chunks() {
    println!("Used a chunk that is {} bytes long", ch.len());
    println!("The first byte is {:?}", unsafe {
        ch[0].assume_init()
    });
}

// Within a chunk, allocations are ordered from most recent to least
// recent. If we allocated 'a', then 'b', then 'c', when we iterate
// through the chunk's data, we get them in the order 'c', then 'b',
// then 'a'.

bump.reset();
bump.alloc(b'a');
bump.alloc(b'b');
bump.alloc(b'c');

assert_eq!(bump.iter_allocated_chunks().count(), 1);
let chunk = bump.iter_allocated_chunks().nth(0).unwrap();
assert_eq!(chunk.len(), 3);

// Safe because we've only allocated `u8`s in this arena, which
// fulfills the above requirements.
unsafe {
    assert_eq!(chunk[0].assume_init(), b'c');
    assert_eq!(chunk[1].assume_init(), b'b');
    assert_eq!(chunk[2].assume_init(), b'a');
}
```

```rust
fn iter_allocated_chunks(self: & mut Self) -> ChunkIter<MIN_ALIGN>
```



## bumpalo::Bump::set_allocation_limit

*Function*

Set the allocation limit in bytes for this arena.

The allocation limit is only enforced when allocating new backing chunks for
a `Bump`. Updating the allocation limit will not affect existing allocations
or any future allocations within the `Bump`'s current chunk.

## Example

```
let bump = bumpalo::Bump::with_capacity(0);

bump.set_allocation_limit(Some(0));

assert!(bump.try_alloc(5).is_err());
```

```rust
fn set_allocation_limit(self: &Self, limit: Option<usize>)
```



## bumpalo::Bump::try_alloc_try_with

*Function*

Tries to pre-allocates space for a [`Result`] in this `Bump`,
initializes it using the closure, then returns an exclusive reference
to its `T` if all [`Ok`].

Iff the allocation fails, the closure is not run.

Iff the closure returns [`Err`], an allocator rewind is *attempted* and
the `E` instance is moved out of the allocator to be consumed or dropped
as normal.

See [The `_with` Method Suffix](#initializer-functions-the-_with-method-suffix) for a
discussion on the differences between the `_with` suffixed methods and
those methods without it, their performance characteristics, and when
you might or might not choose a `_with` suffixed method.

For caveats specific to fallible initialization, see
[The `_try_with` Method Suffix](#fallible-initialization-the-_try_with-method-suffix).

[`Result`]: https://doc.rust-lang.org/std/result/enum.Result.html
[`Ok`]: https://doc.rust-lang.org/std/result/enum.Result.html#variant.Ok
[`Err`]: https://doc.rust-lang.org/std/result/enum.Result.html#variant.Err

## Errors

Errors with the [`Alloc`](`AllocOrInitError::Alloc`) variant iff
reserving space for `Result<T, E>` fails.

Iff the allocation succeeds but `f` fails, that error is forwarded by
value inside the [`Init`](`AllocOrInitError::Init`) variant.

## Example

```
let bump = bumpalo::Bump::new();
let x = bump.try_alloc_try_with(|| Ok("hello"))?;
assert_eq!(*x, "hello");
# Result::<_, bumpalo::AllocOrInitError<()>>::Ok(())
```

```rust
fn try_alloc_try_with<F, T, E>(self: &Self, f: F) -> Result<& mut T, AllocOrInitError<E>>
```



