**bevy_ptr**

# Module: bevy_ptr

## Contents

**Macros**

- [`deconstruct_moving_ptr`](#deconstruct_moving_ptr) - Deconstructs a [`MovingPtr`] into its individual fields.
- [`move_as_ptr`](#move_as_ptr) - Safely converts a owned value into a [`MovingPtr`] while minimizing the number of stack copies.

**Structs**

- [`Aligned`](#aligned) - Used as a type argument to [`Ptr`], [`PtrMut`], [`OwningPtr`], and [`MovingPtr`] to specify that the pointer is guaranteed
- [`ConstNonNull`](#constnonnull) - A newtype around [`NonNull`] that only allows conversion to read-only borrows or pointers.
- [`MovingPtr`](#movingptr) - A [`Box`]-like pointer for moving a value to a new memory location without needing to pass by
- [`OwningPtr`](#owningptr) - Type-erased [`Box`]-like pointer to some unknown type chosen when constructing this type.
- [`Ptr`](#ptr) - Type-erased borrow of some unknown type chosen when constructing this type.
- [`PtrMut`](#ptrmut) - Type-erased mutable borrow of some unknown type chosen when constructing this type.
- [`ThinSlicePtr`](#thinsliceptr) - Conceptually equivalent to `&'a [T]` but with length information cut out for performance
- [`Unaligned`](#unaligned) - Used as a type argument to [`Ptr`], [`PtrMut`], [`OwningPtr`], and [`MovingPtr`] to specify that the pointer may not [aligned].

**Traits**

- [`IsAligned`](#isaligned) - Trait that is only implemented for [`Aligned`] and [`Unaligned`] to work around the lack of ability
- [`UnsafeCellDeref`](#unsafecellderef) - Extension trait for helper methods on [`UnsafeCell`]

---

## bevy_ptr::Aligned

*Struct*

Used as a type argument to [`Ptr`], [`PtrMut`], [`OwningPtr`], and [`MovingPtr`] to specify that the pointer is guaranteed
to be [aligned].

[aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment

**Unit Struct**

**Traits:** IsAligned, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ptr::ConstNonNull

*Struct*

A newtype around [`NonNull`] that only allows conversion to read-only borrows or pointers.

This type can be thought of as the `*const T` to [`NonNull<T>`]'s `*mut T`.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new(ptr: *const T) -> Option<Self>` - Creates a new `ConstNonNull` if `ptr` is non-null.
- `fn new_unchecked(ptr: *const T) -> Self` - Creates a new `ConstNonNull`.
- `fn as_ref<'a>(self: &Self) -> &'a T` - Returns a shared reference to the value.

**Traits:** Copy

**Trait Implementations:**

- **From**
  - `fn from(value: &'a T) -> ConstNonNull<T>`
- **From**
  - `fn from(value: NonNull<T>) -> ConstNonNull<T>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: &'a  mut T) -> ConstNonNull<T>`



## bevy_ptr::IsAligned

*Trait*

Trait that is only implemented for [`Aligned`] and [`Unaligned`] to work around the lack of ability
to have const generics of an enum.



## bevy_ptr::MovingPtr

*Struct*

A [`Box`]-like pointer for moving a value to a new memory location without needing to pass by
value.

Conceptually represents ownership of whatever data is being pointed to and will call its
[`Drop`] impl upon being dropped. This pointer is _not_ responsible for freeing
the memory pointed to by this pointer as it may be pointing to an element in a `Vec` or
to a local in a function etc.

This type tries to act "borrow-like" which means that:
- Pointer should be considered exclusive and mutable. It cannot be cloned as this would lead
  to aliased mutability and potentially use after free bugs.
- It must always point to a valid value of whatever the pointee type is.
- The lifetime `'a` accurately represents how long the pointer is valid for.
- It does not support pointer arithmetic in any way.
- If `A` is [`Aligned`], the pointer must always be [properly aligned] for the type `T`.

A value can be deconstructed into its fields via [`deconstruct_moving_ptr`], see it's documentation
for an example on how to use it.

[properly aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment
[`Box`]: https://doc.rust-lang.org/std/boxed/struct.Box.html

**Generic Parameters:**
- 'a
- T
- A

**Tuple Struct**: `()`

**Methods:**

- `fn new(inner: NonNull<T>) -> Self` - Creates a new instance from a raw pointer.
- `fn partial_move<R, impl FnOnce(MovingPtr<'_, T, A>) -> R>(self: Self, f: impl Trait) -> (MovingPtr<'a, MaybeUninit<T>, A>, R)` - Partially moves out some fields inside of `self`.
- `fn read(self: Self) -> T` - Reads the value pointed to by this pointer.
- `fn write_to(self: Self, dst: *mut T)` - Writes the value pointed to by this pointer to a provided location.
- `fn assign_to(self: Self, dst: & mut T)` - Writes the value pointed to by this pointer into `dst`.
- `fn move_field<U, impl Fn(*mut T) -> *mut U>(self: &Self, f: impl Trait) -> MovingPtr<'a, U, A>` - Creates a [`MovingPtr`] for a specific field within `self`.
- `fn to_unaligned(self: Self) -> MovingPtr<'a, T, Unaligned>` - Removes the alignment requirement of this pointer
- `fn from_value(value: &'a  mut MaybeUninit<T>) -> Self` - Creates a [`MovingPtr`] from a provided value of type `T`.
- `fn assume_init(self: Self) -> MovingPtr<'a, T, A>` - Creates a [`MovingPtr`] pointing to a valid instance of `T`.
- `fn move_maybe_uninit_field<U, impl Fn(*mut T) -> *mut U>(self: &Self, f: impl Trait) -> MovingPtr<'a, MaybeUninit<U>, A>` - Creates a [`MovingPtr`] for a specific field within `self`.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **TryFrom**
  - `fn try_from(value: MovingPtr<'a, T, Unaligned>) -> Result<Self, <Self as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ptr::OwningPtr

*Struct*

Type-erased [`Box`]-like pointer to some unknown type chosen when constructing this type.

Conceptually represents ownership of whatever data is being pointed to and so is
responsible for calling its `Drop` impl. This pointer is _not_ responsible for freeing
the memory pointed to by this pointer as it may be pointing to an element in a `Vec` or
to a local in a function etc.

This type tries to act "borrow-like" which means that:
- Pointer should be considered exclusive and mutable. It cannot be cloned as this would lead
  to aliased mutability and potentially use after free bugs.
- It must always point to a valid value of whatever the pointee type is.
- The lifetime `'a` accurately represents how long the pointer is valid for.
- If `A` is [`Aligned`], the pointer must always be [properly aligned] for the unknown pointee type.

It may be helpful to think of this type as similar to `&'a mut ManuallyDrop<dyn Any>` but
without the metadata and able to point to data that does not correspond to a Rust type.

[properly aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment
[`Box`]: https://doc.rust-lang.org/std/boxed/struct.Box.html

**Generic Parameters:**
- 'a
- A

**Tuple Struct**: `()`

**Methods:**

- `fn make<T, F, R>(val: T, f: F) -> R` - Consumes a value and creates an [`OwningPtr`] to it while ensuring a double drop does not happen.
- `fn byte_offset(self: Self, count: isize) -> Self` - Calculates the offset from a pointer.
- `fn byte_add(self: Self, count: usize) -> Self` - Calculates the offset from a pointer (convenience for `.offset(count as isize)`).
- `fn to_unaligned(self: Self) -> OwningPtr<'a, Unaligned>` - Removes the alignment requirement of this pointer
- `fn read_unaligned<T>(self: Self) -> T` - Consumes the [`OwningPtr`] to obtain ownership of the underlying data of type `T`.
- `fn new(inner: NonNull<u8>) -> Self` - Creates a new instance from a raw pointer.
- `fn read<T>(self: Self) -> T` - Consumes the [`OwningPtr`] to obtain ownership of the underlying data of type `T`.
- `fn cast<T>(self: Self) -> MovingPtr<'a, T, A>` - Casts to a concrete type as a [`MovingPtr`].
- `fn drop_as<T>(self: Self)` - Consumes the [`OwningPtr`] to drop the underlying data of type `T`.
- `fn as_ptr(self: &Self) -> *mut u8` - Gets the underlying pointer, erasing the associated lifetime.
- `fn as_ref(self: &Self) -> Ptr<A>` - Gets an immutable pointer from this owned pointer.
- `fn as_mut(self: & mut Self) -> PtrMut<A>` - Gets a mutable pointer from this owned pointer.

**Trait Implementations:**

- **Pointer**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **From**
  - `fn from(value: MovingPtr<'a, T, A>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ptr::Ptr

*Struct*

Type-erased borrow of some unknown type chosen when constructing this type.

This type tries to act "borrow-like" which means that:
- It should be considered immutable: its target must not be changed while this pointer is alive.
- It must always point to a valid value of whatever the pointee type is.
- The lifetime `'a` accurately represents how long the pointer is valid for.
- If `A` is [`Aligned`], the pointer must always be [properly aligned] for the unknown pointee type.

It may be helpful to think of this type as similar to `&'a dyn Any` but without
the metadata and able to point to data that does not correspond to a Rust type.

[properly aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment

**Generic Parameters:**
- 'a
- A

**Tuple Struct**: `()`

**Methods:**

- `fn new(inner: NonNull<u8>) -> Self` - Creates a new instance from a raw pointer.
- `fn assert_unique(self: Self) -> PtrMut<'a, A>` - Transforms this [`Ptr`] into an [`PtrMut`]
- `fn deref<T>(self: Self) -> &'a T` - Transforms this [`Ptr<T>`] into a `&T` with the same lifetime
- `fn as_ptr(self: Self) -> *const u8` - Gets the underlying pointer, erasing the associated lifetime.
- `fn byte_offset(self: Self, count: isize) -> Self` - Calculates the offset from a pointer.
- `fn byte_add(self: Self, count: usize) -> Self` - Calculates the offset from a pointer (convenience for `.offset(count as isize)`).
- `fn to_unaligned(self: Self) -> Ptr<'a, Unaligned>` - Removes the alignment requirement of this pointer

**Traits:** Copy

**Trait Implementations:**

- **From**
  - `fn from(val: &'a T) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ptr::PtrMut

*Struct*

Type-erased mutable borrow of some unknown type chosen when constructing this type.

This type tries to act "borrow-like" which means that:
- Pointer is considered exclusive and mutable. It cannot be cloned as this would lead to
  aliased mutability.
- It must always point to a valid value of whatever the pointee type is.
- The lifetime `'a` accurately represents how long the pointer is valid for.
- If `A` is [`Aligned`], the pointer must always be [properly aligned] for the unknown pointee type.

It may be helpful to think of this type as similar to `&'a mut dyn Any` but without
the metadata and able to point to data that does not correspond to a Rust type.

[properly aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment

**Generic Parameters:**
- 'a
- A

**Tuple Struct**: `()`

**Methods:**

- `fn to_unaligned(self: Self) -> PtrMut<'a, Unaligned>` - Removes the alignment requirement of this pointer
- `fn new(inner: NonNull<u8>) -> Self` - Creates a new instance from a raw pointer.
- `fn promote(self: Self) -> OwningPtr<'a, A>` - Transforms this [`PtrMut`] into an [`OwningPtr`]
- `fn deref_mut<T>(self: Self) -> &'a  mut T` - Transforms this [`PtrMut<T>`] into a `&mut T` with the same lifetime
- `fn as_ptr(self: &Self) -> *mut u8` - Gets the underlying pointer, erasing the associated lifetime.
- `fn reborrow(self: & mut Self) -> PtrMut<A>` - Gets a [`PtrMut`] from this with a smaller lifetime.
- `fn as_ref(self: &Self) -> Ptr<A>` - Gets an immutable reference from this mutable reference
- `fn byte_offset(self: Self, count: isize) -> Self` - Calculates the offset from a pointer.
- `fn byte_add(self: Self, count: usize) -> Self` - Calculates the offset from a pointer (convenience for `.offset(count as isize)`).

**Trait Implementations:**

- **From**
  - `fn from(val: &'a  mut T) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`



## bevy_ptr::ThinSlicePtr

*Struct*

Conceptually equivalent to `&'a [T]` but with length information cut out for performance
reasons.

Because this type does not store the length of the slice, it is unable to do any sort of bounds
checking. As such, only [`Self::get_unchecked()`] is available for indexing into the slice,
where the user is responsible for checking the bounds.

When compiled in debug mode (`#[cfg(debug_assertion)]`), this type will store the length of the
slice and perform bounds checking in [`Self::get_unchecked()`].

# Example

```
# use core::mem::size_of;
# use bevy_ptr::ThinSlicePtr;
#
let slice: &[u32] = &[2, 4, 8];
let thin_slice = ThinSlicePtr::from(slice);

assert_eq!(*unsafe { thin_slice.get_unchecked(0) }, 2);
assert_eq!(*unsafe { thin_slice.get_unchecked(1) }, 4);
assert_eq!(*unsafe { thin_slice.get_unchecked(2) }, 8);
```

**Generic Parameters:**
- 'a
- T

**Methods:**

- `fn get_unchecked(self: &Self, index: usize) -> &'a T` - Indexes the slice without performing bounds checks.
- `fn as_slice_unchecked(self: &Self, len: usize) -> &'a [T]` - Returns a slice without performing bounds checks.
- `fn slice_unchecked(self: &Self, range: Range<usize>) -> &'a [T]` - Returns a subslice without performing bounds checks.
- `fn as_mut_slice_unchecked(self: &Self, len: usize) -> &'a  mut [T]` - Returns a mutable reference of the slice
- `fn slice_mut_unchecked(self: &Self, range: Range<usize>) -> &'a  mut [T]` - Returns a mutable subslice of the slice.
- `fn cast(self: &Self) -> ThinSlicePtr<'a, T>` - Returns a slice pointer to the underlying type `T`.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(slice: &'a [T]) -> Self`



## bevy_ptr::Unaligned

*Struct*

Used as a type argument to [`Ptr`], [`PtrMut`], [`OwningPtr`], and [`MovingPtr`] to specify that the pointer may not [aligned].

[aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment

**Unit Struct**

**Traits:** IsAligned, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ptr::UnsafeCellDeref

*Trait*

Extension trait for helper methods on [`UnsafeCell`]

**Methods:**

- `deref_mut`: # Safety
- `deref`: # Safety
- `read`: Returns a copy of the contained value.



## bevy_ptr::deconstruct_moving_ptr

*Declarative Macro*

Deconstructs a [`MovingPtr`] into its individual fields.

This consumes the [`MovingPtr`] and hands out [`MovingPtr`] wrappers around
pointers to each of its fields. The value will *not* be dropped.

The macro should wrap a `let` expression with a struct pattern.
It does not support matching tuples by position,
so for tuple structs you should use `0: pat` syntax.

For tuples themselves, pass the identifier `tuple` instead of the struct name,
like `let tuple { 0: pat0, 1: pat1 } = value`.

This can also project into `MaybeUninit`.
Wrap the type name or `tuple` with `MaybeUninit::<_>`,
and the macro will deconstruct a `MovingPtr<MaybeUninit<ParentType>>`
into `MovingPtr<MaybeUninit<FieldType>>` values.

# Examples

## Structs

```
use core::mem::{offset_of, MaybeUninit};
use bevy_ptr::{MovingPtr, move_as_ptr};
# use bevy_ptr::Unaligned;
# struct FieldAType(usize);
# struct FieldBType(usize);
# struct FieldCType(usize);

# pub struct Parent {
#  pub field_a: FieldAType,
#  pub field_b: FieldBType,
#  pub field_c: FieldCType,
# }

let parent = Parent {
  field_a: FieldAType(11),
  field_b: FieldBType(22),
  field_c: FieldCType(33),
};

let mut target_a = FieldAType(101);
let mut target_b = FieldBType(102);
let mut target_c = FieldCType(103);

// Converts `parent` into a `MovingPtr`
move_as_ptr!(parent);

// The field names must match the name used in the type definition.
// Each one will be a `MovingPtr` of the field's type.
bevy_ptr::deconstruct_moving_ptr!({
  let Parent { field_a, field_b, field_c } = parent;
});

field_a.assign_to(&mut target_a);
field_b.assign_to(&mut target_b);
field_c.assign_to(&mut target_c);

assert_eq!(target_a.0, 11);
assert_eq!(target_b.0, 22);
assert_eq!(target_c.0, 33);
```

## Tuples

```
use core::mem::{offset_of, MaybeUninit};
use bevy_ptr::{MovingPtr, move_as_ptr};
# use bevy_ptr::Unaligned;
# struct FieldAType(usize);
# struct FieldBType(usize);
# struct FieldCType(usize);

# pub struct Parent {
#   pub field_a: FieldAType,
#  pub field_b: FieldBType,
#  pub field_c: FieldCType,
# }

let parent = (
  FieldAType(11),
  FieldBType(22),
  FieldCType(33),
);

let mut target_a = FieldAType(101);
let mut target_b = FieldBType(102);
let mut target_c = FieldCType(103);

// Converts `parent` into a `MovingPtr`
move_as_ptr!(parent);

// The field names must match the name used in the type definition.
// Each one will be a `MovingPtr` of the field's type.
bevy_ptr::deconstruct_moving_ptr!({
  let tuple { 0: field_a, 1: field_b, 2: field_c } = parent;
});

field_a.assign_to(&mut target_a);
field_b.assign_to(&mut target_b);
field_c.assign_to(&mut target_c);

assert_eq!(target_a.0, 11);
assert_eq!(target_b.0, 22);
assert_eq!(target_c.0, 33);
```

## `MaybeUninit`

```
use core::mem::{offset_of, MaybeUninit};
use bevy_ptr::{MovingPtr, move_as_ptr};
# use bevy_ptr::Unaligned;
# struct FieldAType(usize);
# struct FieldBType(usize);
# struct FieldCType(usize);

# pub struct Parent {
#  pub field_a: FieldAType,
#  pub field_b: FieldBType,
#  pub field_c: FieldCType,
# }

let parent = MaybeUninit::new(Parent {
  field_a: FieldAType(11),
  field_b: FieldBType(22),
  field_c: FieldCType(33),
});

let mut target_a = MaybeUninit::new(FieldAType(101));
let mut target_b = MaybeUninit::new(FieldBType(102));
let mut target_c = MaybeUninit::new(FieldCType(103));

// Converts `parent` into a `MovingPtr`
move_as_ptr!(parent);

// The field names must match the name used in the type definition.
// Each one will be a `MovingPtr` of the field's type.
bevy_ptr::deconstruct_moving_ptr!({
  let MaybeUninit::<Parent> { field_a, field_b, field_c } = parent;
});

field_a.assign_to(&mut target_a);
field_b.assign_to(&mut target_b);
field_c.assign_to(&mut target_c);

unsafe {
  assert_eq!(target_a.assume_init().0, 11);
  assert_eq!(target_b.assume_init().0, 22);
  assert_eq!(target_c.assume_init().0, 33);
}
```

[`assign_to`]: MovingPtr::assign_to

```rust
macro_rules! deconstruct_moving_ptr {
    ({ let tuple { $($field_index:tt: $pattern:pat),* $(,)? } = $ptr:expr ;}) => { ... };
    ({ let MaybeUninit::<tuple> { $($field_index:tt: $pattern:pat),* $(,)? } = $ptr:expr ;}) => { ... };
    ({ let $struct_name:ident { $($field_index:tt$(: $pattern:pat)?),* $(,)? } = $ptr:expr ;}) => { ... };
    ({ let MaybeUninit::<$struct_name:ident> { $($field_index:tt$(: $pattern:pat)?),* $(,)? } = $ptr:expr ;}) => { ... };
}
```



## bevy_ptr::move_as_ptr

*Declarative Macro*

Safely converts a owned value into a [`MovingPtr`] while minimizing the number of stack copies.

This cannot be used as expression and must be used as a statement. Internally this macro works via variable shadowing.

```rust
macro_rules! move_as_ptr {
    ($value: ident) => { ... };
}
```



