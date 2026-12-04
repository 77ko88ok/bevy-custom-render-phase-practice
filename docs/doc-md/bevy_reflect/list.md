**bevy_reflect > list**

# Module: list

## Contents

**Structs**

- [`DynamicList`](#dynamiclist) - A list of reflected values.
- [`ListInfo`](#listinfo) - A container for compile-time list info.
- [`ListIter`](#listiter) - An iterator over an [`List`].

**Functions**

- [`list_apply`](#list_apply) - Applies the elements of `b` to the corresponding elements of `a`.
- [`list_debug`](#list_debug) - The default debug formatter for [`List`] types.
- [`list_hash`](#list_hash) - Returns the `u64` hash of the given [list](List).
- [`list_partial_cmp`](#list_partial_cmp) - Lexicographically compares two [List] values and returns their ordering.
- [`list_partial_eq`](#list_partial_eq) - Compares a [`List`] with a [`Reflect`] value.
- [`list_try_apply`](#list_try_apply) - Tries to apply the elements of `b` to the corresponding elements of `a` and

**Traits**

- [`List`](#list) - A trait used to power [list-like] operations via [reflection].

---

## bevy_reflect::list::DynamicList

*Struct*

A list of reflected values.

**Methods:**

- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicList`.
- `fn push<T>(self: & mut Self, value: T)` - Appends a typed value to the list.
- `fn push_box(self: & mut Self, value: Box<dyn PartialReflect>)` - Appends a [`Reflect`] trait object to the list.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> Option<&'static TypeInfo>`
  - `fn into_partial_reflect(self: Box<Self>) -> Box<dyn PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn PartialReflect`
  - `fn try_into_reflect(self: Box<Self>) -> Result<Box<dyn Reflect>, Box<dyn PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> Option<&dyn Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> Option<& mut dyn Reflect>`
  - `fn apply(self: & mut Self, value: &dyn PartialReflect)`
  - `fn try_apply(self: & mut Self, value: &dyn PartialReflect) -> Result<(), ApplyError>`
  - `fn reflect_kind(self: &Self) -> ReflectKind`
  - `fn reflect_ref(self: &Self) -> ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> ReflectMut`
  - `fn reflect_owned(self: Box<Self>) -> ReflectOwned`
  - `fn reflect_hash(self: &Self) -> Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn PartialReflect) -> Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn PartialReflect) -> Option<::core::cmp::Ordering>`
  - `fn debug(self: &Self, f: & mut Formatter) -> core::fmt::Result`
  - `fn is_dynamic(self: &Self) -> bool`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromIterator**
  - `fn from_iter<I>(values: I) -> Self`
- **List**
  - `fn get(self: &Self, index: usize) -> Option<&dyn PartialReflect>`
  - `fn get_mut(self: & mut Self, index: usize) -> Option<& mut dyn PartialReflect>`
  - `fn insert(self: & mut Self, index: usize, element: Box<dyn PartialReflect>)`
  - `fn remove(self: & mut Self, index: usize) -> Box<dyn PartialReflect>`
  - `fn push(self: & mut Self, value: Box<dyn PartialReflect>)`
  - `fn pop(self: & mut Self) -> Option<Box<dyn PartialReflect>>`
  - `fn len(self: &Self) -> usize`
  - `fn iter(self: &Self) -> ListIter`
  - `fn drain(self: & mut Self) -> Vec<Box<dyn PartialReflect>>`
- **FromIterator**
  - `fn from_iter<I>(values: I) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Default**
  - `fn default() -> Self`



## bevy_reflect::list::List

*Trait*

A trait used to power [list-like] operations via [reflection].

This corresponds to types, like [`Vec`], which contain an ordered sequence
of elements that implement [`Reflect`].

Unlike the [`Array`](crate::array::Array) trait, implementors of this trait are not expected to
maintain a constant length.
Methods like [insertion](List::insert) and [removal](List::remove) explicitly allow for their
internal size to change.

[`push`](List::push) and [`pop`](List::pop) have default implementations,
however it will generally be more performant to implement them manually
as the default implementation uses a very naive approach to find the correct position.

This trait expects its elements to be ordered linearly from front to back.
The _front_ element starts at index 0 with the _back_ element ending at the largest index.
This contract above should be upheld by any manual implementors.

Due to the [type-erasing] nature of the reflection API as a whole,
this trait does not make any guarantees that the implementor's elements
are homogeneous (i.e. all the same type).

# Example

```
use bevy_reflect::{PartialReflect, Reflect, list::List};

let foo: &mut dyn List = &mut vec![123_u32, 456_u32, 789_u32];
assert_eq!(foo.len(), 3);

let last_field: Box<dyn PartialReflect> = foo.pop().unwrap();
assert_eq!(last_field.try_downcast_ref::<u32>(), Some(&789));
```

[list-like]: https://doc.rust-lang.org/book/ch08-01-vectors.html
[reflection]: crate
[type-erasing]: https://doc.rust-lang.org/book/ch17-02-trait-objects.html

**Methods:**

- `get`: Returns a reference to the element at `index`, or `None` if out of bounds.
- `get_mut`: Returns a mutable reference to the element at `index`, or `None` if out of bounds.
- `insert`: Inserts an element at position `index` within the list,
- `remove`: Removes and returns the element at position `index` within the list,
- `push`: Appends an element to the _back_ of the list.
- `pop`: Removes the _back_ element from the list and returns it, or [`None`] if it is empty.
- `len`: Returns the number of elements in the list.
- `is_empty`: Returns `true` if the collection contains no elements.
- `iter`: Returns an iterator over the list.
- `drain`: Drain the elements of this list to get a vector of owned values.
- `to_dynamic_list`: Creates a new [`DynamicList`] from this list.
- `get_represented_list_info`: Will return `None` if [`TypeInfo`] is not available.



## bevy_reflect::list::ListInfo

*Struct*

A container for compile-time list info.

**Methods:**

- `fn new<TList, TItem>() -> Self` - Create a new [`ListInfo`].
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn item_info(self: &Self) -> Option<&'static TypeInfo>` - The [`TypeInfo`] of the list item.
- `fn item_ty(self: &Self) -> Type` - The [type] of the list item.
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::list::ListIter

*Struct*

An iterator over an [`List`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(list: &dyn List) -> ListIter` - Creates a new [`ListIter`].

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bevy_reflect::list::list_apply

*Function*

Applies the elements of `b` to the corresponding elements of `a`.

If the length of `b` is greater than that of `a`, the excess elements of `b`
are cloned and appended to `a`.

# Panics

This function panics if `b` is not a list.

```rust
fn list_apply<L>(a: & mut L, b: &dyn PartialReflect)
```



## bevy_reflect::list::list_debug

*Function*

The default debug formatter for [`List`] types.

# Example
```
use bevy_reflect::Reflect;

let my_list: &dyn Reflect = &vec![1, 2, 3];
println!("{:#?}", my_list);

// Output:

// [
//   1,
//   2,
//   3,
// ]
```

```rust
fn list_debug(dyn_list: &dyn List, f: & mut core::Formatter) -> core::fmt::Result
```



## bevy_reflect::list::list_hash

*Function*

Returns the `u64` hash of the given [list](List).

```rust
fn list_hash<L>(list: &L) -> Option<u64>
```



## bevy_reflect::list::list_partial_cmp

*Function*

Lexicographically compares two [List] values and returns their ordering.

Returns [`None`] if the comparison couldn't be performed (e.g., kinds mismatch
or an element comparison returns `None`).

```rust
fn list_partial_cmp<L>(a: &L, b: &dyn PartialReflect) -> Option<::core::cmp::Ordering>
```



## bevy_reflect::list::list_partial_eq

*Function*

Compares a [`List`] with a [`Reflect`] value.

Returns true if and only if all of the following are true:
- `b` is a list;
- `b` is the same length as `a`;
- [`PartialReflect::reflect_partial_eq`] returns `Some(true)` for pairwise elements of `a` and `b`.

Returns [`None`] if the comparison couldn't even be performed.

```rust
fn list_partial_eq<L>(a: &L, b: &dyn PartialReflect) -> Option<bool>
```



## bevy_reflect::list::list_try_apply

*Function*

Tries to apply the elements of `b` to the corresponding elements of `a` and
returns a Result.

If the length of `b` is greater than that of `a`, the excess elements of `b`
are cloned and appended to `a`.

# Errors

This function returns an [`ApplyError::MismatchedKinds`] if `b` is not a list or if
applying elements to each other fails.

```rust
fn list_try_apply<L>(a: & mut L, b: &dyn PartialReflect) -> Result<(), crate::ApplyError>
```



