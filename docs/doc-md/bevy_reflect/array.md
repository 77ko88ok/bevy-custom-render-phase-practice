**bevy_reflect > array**

# Module: array

## Contents

**Structs**

- [`ArrayInfo`](#arrayinfo) - A container for compile-time array info.
- [`ArrayIter`](#arrayiter) - An iterator over an [`Array`].
- [`DynamicArray`](#dynamicarray) - A fixed-size list of reflected values.

**Functions**

- [`array_apply`](#array_apply) - Applies the reflected [array](Array) data to the given [array](Array).
- [`array_debug`](#array_debug) - The default debug formatter for [`Array`] types.
- [`array_hash`](#array_hash) - Returns the `u64` hash of the given [array](Array).
- [`array_partial_cmp`](#array_partial_cmp) - Lexicographically compares two [arrays](Array) and returns their ordering.
- [`array_partial_eq`](#array_partial_eq) - Compares two [arrays](Array) (one concrete and one reflected) to see if they
- [`array_try_apply`](#array_try_apply) - Tries to apply the reflected [array](Array) data to the given [array](Array) and

**Traits**

- [`Array`](#array) - A trait used to power [array-like] operations via [reflection].

---

## bevy_reflect::array::Array

*Trait*

A trait used to power [array-like] operations via [reflection].

This corresponds to true Rust arrays like `[T; N]`,
but also to any fixed-size linear sequence types.
It is expected that implementors of this trait uphold this contract
and maintain a fixed size as returned by the [`Array::len`] method.

Due to the [type-erasing] nature of the reflection API as a whole,
this trait does not make any guarantees that the implementor's elements
are homogeneous (i.e. all the same type).

This trait has a blanket implementation over Rust arrays of up to 32 items.
This implementation can technically contain more than 32,
but the blanket [`GetTypeRegistration`] is only implemented up to the 32
item limit due to a [limitation] on [`Deserialize`].

# Example

```
use bevy_reflect::{PartialReflect, array::Array};

let foo: &dyn Array = &[123_u32, 456_u32, 789_u32];
assert_eq!(foo.len(), 3);

let field: &dyn PartialReflect = foo.get(0).unwrap();
assert_eq!(field.try_downcast_ref::<u32>(), Some(&123));
```

[array-like]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-array-type
[reflection]: crate
[`List`]: crate::list::List
[type-erasing]: https://doc.rust-lang.org/book/ch17-02-trait-objects.html
[`GetTypeRegistration`]: crate::GetTypeRegistration
[limitation]: https://github.com/serde-rs/serde/issues/1937
[`Deserialize`]: ::serde::Deserialize

**Methods:**

- `get`: Returns a reference to the element at `index`, or `None` if out of bounds.
- `get_mut`: Returns a mutable reference to the element at `index`, or `None` if out of bounds.
- `len`: Returns the number of elements in the array.
- `is_empty`: Returns `true` if the collection contains no elements.
- `iter`: Returns an iterator over the array.
- `drain`: Drain the elements of this array to get a vector of owned values.
- `to_dynamic_array`: Creates a new [`DynamicArray`] from this array.
- `get_represented_array_info`: Will return `None` if [`TypeInfo`] is not available.



## bevy_reflect::array::ArrayInfo

*Struct*

A container for compile-time array info.

**Methods:**

- `fn new<TArray, TItem>(capacity: usize) -> Self` - Create a new [`ArrayInfo`].
- `fn capacity(self: &Self) -> usize` - The compile-time capacity of the array.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn item_info(self: &Self) -> Option<&'static TypeInfo>` - The [`TypeInfo`] of the array item.
- `fn item_ty(self: &Self) -> Type` - The [type] of the array item.
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::array::ArrayIter

*Struct*

An iterator over an [`Array`].

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(array: &dyn Array) -> ArrayIter` - Creates a new [`ArrayIter`].

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## bevy_reflect::array::DynamicArray

*Struct*

A fixed-size list of reflected values.

This differs from [`DynamicList`] in that the size of the [`DynamicArray`]
is constant, whereas a [`DynamicList`] can have items added and removed.

This isn't to say that a [`DynamicArray`] is immutable— its items
can be mutated— just that the _number_ of items cannot change.

[`DynamicList`]: crate::list::DynamicList

**Methods:**

- `fn new(values: Box<[Box<dyn PartialReflect>]>) -> Self` - Creates a new [`DynamicArray`].
- `fn set_represented_type(self: & mut Self, represented_type: Option<&'static TypeInfo>)` - Sets the [type] to be represented by this `DynamicArray`.

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<I>(values: I) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Array**
  - `fn get(self: &Self, index: usize) -> Option<&dyn PartialReflect>`
  - `fn get_mut(self: & mut Self, index: usize) -> Option<& mut dyn PartialReflect>`
  - `fn len(self: &Self) -> usize`
  - `fn iter(self: &Self) -> ArrayIter`
  - `fn drain(self: Box<Self>) -> Vec<Box<dyn PartialReflect>>`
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
- **FromIterator**
  - `fn from_iter<I>(values: I) -> Self`



## bevy_reflect::array::array_apply

*Function*

Applies the reflected [array](Array) data to the given [array](Array).

# Panics

* Panics if the two arrays have differing lengths.
* Panics if the reflected value is not a [valid array](ReflectRef::Array).

```rust
fn array_apply<A>(array: & mut A, reflect: &dyn PartialReflect)
```



## bevy_reflect::array::array_debug

*Function*

The default debug formatter for [`Array`] types.

# Example
```
use bevy_reflect::Reflect;

let my_array: &dyn Reflect = &[1, 2, 3];
println!("{:#?}", my_array);

// Output:

// [
//   1,
//   2,
//   3,
// ]
```

```rust
fn array_debug(dyn_array: &dyn Array, f: & mut core::Formatter) -> core::fmt::Result
```



## bevy_reflect::array::array_hash

*Function*

Returns the `u64` hash of the given [array](Array).

```rust
fn array_hash<A>(array: &A) -> Option<u64>
```



## bevy_reflect::array::array_partial_cmp

*Function*

Lexicographically compares two [arrays](Array) and returns their ordering.

Returns [`None`] if the comparison couldn't be performed (e.g., kinds mismatch
or an element comparison returns `None`).

```rust
fn array_partial_cmp<A>(array: &A, reflect: &dyn PartialReflect) -> Option<::core::cmp::Ordering>
```



## bevy_reflect::array::array_partial_eq

*Function*

Compares two [arrays](Array) (one concrete and one reflected) to see if they
are equal.

Returns [`None`] if the comparison couldn't even be performed.

```rust
fn array_partial_eq<A>(array: &A, reflect: &dyn PartialReflect) -> Option<bool>
```



## bevy_reflect::array::array_try_apply

*Function*

Tries to apply the reflected [array](Array) data to the given [array](Array) and
returns a Result.

# Errors

* Returns an [`ApplyError::DifferentSize`] if the two arrays have differing lengths.
* Returns an [`ApplyError::MismatchedKinds`] if the reflected value is not a
  [valid array](ReflectRef::Array).
* Returns any error that is generated while applying elements to each other.

```rust
fn array_try_apply<A>(array: & mut A, reflect: &dyn PartialReflect) -> Result<(), crate::ApplyError>
```



