**allocator_api2 > stable > boxed > Box**

# Module: stable::boxed::Box

## Contents

**Functions**

- [`assume_init`](#assume_init) - Converts to `Box<T, A>`.
- [`downcast`](#downcast) - Attempt to downcast the box to a concrete type.
- [`from_raw`](#from_raw) - Constructs a box from a raw pointer.
- [`from_raw_in`](#from_raw_in) - Constructs a box from a raw pointer in the given allocator.
- [`into_pin`](#into_pin) - Converts a `Box<T>` into a `Pin<Box<T>>`. If `T` does not implement [`Unpin`], then
- [`into_raw`](#into_raw) - Consumes the `Box`, returning a wrapped raw pointer.
- [`into_raw_with_allocator`](#into_raw_with_allocator) - Consumes the `Box`, returning a wrapped raw pointer and the allocator.
- [`new`](#new) - Allocates memory on the heap and then places `x` into it.
- [`new_in`](#new_in) - Allocates memory in the given allocator then places `x` into it.
- [`pin`](#pin) - Constructs a new `Pin<Box<T>>`. If `T` does not implement [`Unpin`], then

---

## allocator_api2::stable::boxed::Box::assume_init

*Function*

Converts to `Box<T, A>`.

# Safety

As with [`MaybeUninit::assume_init`],
it is up to the caller to guarantee that the value
really is in an initialized state.
Calling this when the content is not yet fully initialized
causes immediate undefined behavior.

[`MaybeUninit::assume_init`]: mem::MaybeUninit::assume_init

# Examples

```
#![feature(new_uninit)]

let mut five = Box::<u32>::new_uninit();

let five: Box<u32> = unsafe {
    // Deferred initialization:
    five.as_mut_ptr().write(5);

    five.assume_init()
};

assert_eq!(*five, 5)
```

```rust
fn assume_init(self: Self) -> Box<T, A>
```



## allocator_api2::stable::boxed::Box::downcast

*Function*

Attempt to downcast the box to a concrete type.

# Examples

```
use std::any::Any;

fn print_if_string(value: Box<dyn Any>) {
    if let Ok(string) = value.downcast::<String>() {
        println!("String ({}): {}", string.len(), string);
    }
}

let my_string = "Hello World".to_string();
print_if_string(Box::new(my_string));
print_if_string(Box::new(0i8));
```

```rust
fn downcast<T>(self: Self) -> Result<Box<T, A>, Self>
```



## allocator_api2::stable::boxed::Box::from_raw

*Function*

Constructs a box from a raw pointer.

After calling this function, the raw pointer is owned by the
resulting `Box`. Specifically, the `Box` destructor will call
the destructor of `T` and free the allocated memory. For this
to be safe, the memory must have been allocated in accordance
with the [memory layout] used by `Box` .

# Safety

This function is unsafe because improper use may lead to
memory problems. For example, a double-free may occur if the
function is called twice on the same raw pointer.

The safety conditions are described in the [memory layout] section.

# Examples

Recreate a `Box` which was previously converted to a raw pointer
using [`Box::into_raw`]:
```
let x = Box::new(5);
let ptr = Box::into_raw(x);
let x = unsafe { Box::from_raw(ptr) };
```
Manually create a `Box` from scratch by using the global allocator:
```
use std::alloc::{alloc, Layout};

unsafe {
    let ptr = alloc(Layout::new::<i32>()) as *mut i32;
    // In general .write is required to avoid attempting to destruct
    // the (uninitialized) previous contents of `ptr`, though for this
    // simple example `*ptr = 5` would have worked as well.
    ptr.write(5);
    let x = Box::from_raw(ptr);
}
```

[memory layout]: self#memory-layout
[`Layout`]: crate::Layout

```rust
fn from_raw(raw: *mut T) -> Self
```



## allocator_api2::stable::boxed::Box::from_raw_in

*Function*

Constructs a box from a raw pointer in the given allocator.

After calling this function, the raw pointer is owned by the
resulting `Box`. Specifically, the `Box` destructor will call
the destructor of `T` and free the allocated memory. For this
to be safe, the memory must have been allocated in accordance
with the [memory layout] used by `Box` .

# Safety

This function is unsafe because improper use may lead to
memory problems. For example, a double-free may occur if the
function is called twice on the same raw pointer.


# Examples

Recreate a `Box` which was previously converted to a raw pointer
using [`Box::into_raw_with_allocator`]:
```
use std::alloc::System;
# use allocator_api2::boxed::Box;

let x = Box::new_in(5, System);
let (ptr, alloc) = Box::into_raw_with_allocator(x);
let x = unsafe { Box::from_raw_in(ptr, alloc) };
```
Manually create a `Box` from scratch by using the system allocator:
```
use allocator_api2::alloc::{Allocator, Layout, System};
# use allocator_api2::boxed::Box;

unsafe {
    let ptr = System.allocate(Layout::new::<i32>())?.as_ptr().cast::<i32>();
    // In general .write is required to avoid attempting to destruct
    // the (uninitialized) previous contents of `ptr`, though for this
    // simple example `*ptr = 5` would have worked as well.
    ptr.write(5);
    let x = Box::from_raw_in(ptr, System);
}
# Ok::<(), allocator_api2::alloc::AllocError>(())
```

[memory layout]: self#memory-layout
[`Layout`]: crate::Layout

```rust
fn from_raw_in(raw: *mut T, alloc: A) -> Self
```



## allocator_api2::stable::boxed::Box::into_pin

*Function*

Converts a `Box<T>` into a `Pin<Box<T>>`. If `T` does not implement [`Unpin`], then
`*boxed` will be pinned in memory and unable to be moved.

This conversion does not allocate on the heap and happens in place.

This is also available via [`From`].

Constructing and pinning a `Box` with <code>Box::into_pin([Box::new]\(x))</code>
can also be written more concisely using <code>[Box::pin]\(x)</code>.
This `into_pin` method is useful if you already have a `Box<T>`, or you are
constructing a (pinned) `Box` in a different way than with [`Box::new`].

# Notes

It's not recommended that crates add an impl like `From<Box<T>> for Pin<T>`,
as it'll introduce an ambiguity when calling `Pin::from`.
A demonstration of such a poor impl is shown below.

```compile_fail
# use std::pin::Pin;
struct Foo; // A type defined in this crate.
impl From<Box<()>> for Pin<Foo> {
    fn from(_: Box<()>) -> Pin<Foo> {
        Pin::new(Foo)
    }
}

let foo = Box::new(());
let bar = Pin::from(foo);
```

```rust
fn into_pin(boxed: Self) -> Pin<Self>
```



## allocator_api2::stable::boxed::Box::into_raw

*Function*

Consumes the `Box`, returning a wrapped raw pointer.

The pointer will be properly aligned and non-null.

After calling this function, the caller is responsible for the
memory previously managed by the `Box`. In particular, the
caller should properly destroy `T` and release the memory, taking
into account the [memory layout] used by `Box`. The easiest way to
do this is to convert the raw pointer back into a `Box` with the
[`Box::from_raw`] function, allowing the `Box` destructor to perform
the cleanup.

Note: this is an associated function, which means that you have
to call it as `Box::into_raw(b)` instead of `b.into_raw()`. This
is so that there is no conflict with a method on the inner type.

# Examples
Converting the raw pointer back into a `Box` with [`Box::from_raw`]
for automatic cleanup:
```
let x = Box::new(String::from("Hello"));
let ptr = Box::into_raw(x);
let x = unsafe { Box::from_raw(ptr) };
```
Manual cleanup by explicitly running the destructor and deallocating
the memory:
```
use std::alloc::{dealloc, Layout};
use std::ptr;

let x = Box::new(String::from("Hello"));
let p = Box::into_raw(x);
unsafe {
    ptr::drop_in_place(p);
    dealloc(p as *mut u8, Layout::new::<String>());
}
```

[memory layout]: self#memory-layout

```rust
fn into_raw(b: Self) -> *mut T
```



## allocator_api2::stable::boxed::Box::into_raw_with_allocator

*Function*

Consumes the `Box`, returning a wrapped raw pointer and the allocator.

The pointer will be properly aligned and non-null.

After calling this function, the caller is responsible for the
memory previously managed by the `Box`. In particular, the
caller should properly destroy `T` and release the memory, taking
into account the [memory layout] used by `Box`. The easiest way to
do this is to convert the raw pointer back into a `Box` with the
[`Box::from_raw_in`] function, allowing the `Box` destructor to perform
the cleanup.

Note: this is an associated function, which means that you have
to call it as `Box::into_raw_with_allocator(b)` instead of `b.into_raw_with_allocator()`. This
is so that there is no conflict with a method on the inner type.

# Examples
Converting the raw pointer back into a `Box` with [`Box::from_raw_in`]
for automatic cleanup:
```
#![feature(allocator_api)]

use std::alloc::System;

let x = Box::new_in(String::from("Hello"), System);
let (ptr, alloc) = Box::into_raw_with_allocator(x);
let x = unsafe { Box::from_raw_in(ptr, alloc) };
```
Manual cleanup by explicitly running the destructor and deallocating
the memory:
```
#![feature(allocator_api)]

use std::alloc::{Allocator, Layout, System};
use std::ptr::{self, NonNull};

let x = Box::new_in(String::from("Hello"), System);
let (ptr, alloc) = Box::into_raw_with_allocator(x);
unsafe {
    ptr::drop_in_place(ptr);
    let non_null = NonNull::new_unchecked(ptr);
    alloc.deallocate(non_null.cast(), Layout::new::<String>());
}
```

[memory layout]: self#memory-layout

```rust
fn into_raw_with_allocator(b: Self) -> (*mut T, A)
```



## allocator_api2::stable::boxed::Box::new

*Function*

Allocates memory on the heap and then places `x` into it.

This doesn't actually allocate if `T` is zero-sized.

# Examples

```
let five = Box::new(5);
```

```rust
fn new(x: T) -> Self
```



## allocator_api2::stable::boxed::Box::new_in

*Function*

Allocates memory in the given allocator then places `x` into it.

This doesn't actually allocate if `T` is zero-sized.

# Examples

```
#![feature(allocator_api)]

use std::alloc::System;

let five = Box::new_in(5, System);
```

```rust
fn new_in(x: T, alloc: A) -> Self
```



## allocator_api2::stable::boxed::Box::pin

*Function*

Constructs a new `Pin<Box<T>>`. If `T` does not implement [`Unpin`], then
`x` will be pinned in memory and unable to be moved.

Constructing and pinning of the `Box` can also be done in two steps: `Box::pin(x)`
does the same as <code>[Box::into_pin]\([Box::new]\(x))</code>. Consider using
[`into_pin`](Box::into_pin) if you already have a `Box<T>`, or if you want to
construct a (pinned) `Box` in a different way than with [`Box::new`].

```rust
fn pin(x: T) -> Pin<Box<T>>
```



