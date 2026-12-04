**bevy_reflect > type_registry > TypeRegistration**

# Module: type_registry::TypeRegistration

## Contents

**Functions**

- [`contains`](#contains) - Returns true if this registration contains the given [type data].
- [`contains_by_id`](#contains_by_id) - Returns true if this registration contains the given [type data] with [`TypeId`].
- [`data`](#data) - Returns a reference to the value of type `T` in this registration's
- [`data_by_id`](#data_by_id) - Returns a reference to the value with the given [`TypeId`] in this registration's
- [`data_mut`](#data_mut) - Returns a mutable reference to the value of type `T` in this registration's
- [`data_mut_by_id`](#data_mut_by_id) - Returns a mutable reference to the value with the given [`TypeId`] in this registration's
- [`insert`](#insert) - Inserts an instance of `T` into this registration's [type data].
- [`of`](#of) - Creates type registration information for `T`.
- [`register_type_data`](#register_type_data) - Inserts the [`TypeData`] instance of `T` created for `V`, and inserts any
- [`register_type_data_with`](#register_type_data_with) - Inserts the [`TypeData`] instance of `T` created for `V` with some input `I`,

---

## bevy_reflect::type_registry::TypeRegistration::contains

*Function*

Returns true if this registration contains the given [type data].

For a dynamic version of this method, see [`contains_by_id`].

[type data]: TypeData
[`contains_by_id`]: Self::contains_by_id

```rust
fn contains<T>(self: &Self) -> bool
```



## bevy_reflect::type_registry::TypeRegistration::contains_by_id

*Function*

Returns true if this registration contains the given [type data] with [`TypeId`].

For a static version of this method, see [`contains`].

[type data]: TypeData
[`contains`]: Self::contains

```rust
fn contains_by_id(self: &Self, type_id: TypeId) -> bool
```



## bevy_reflect::type_registry::TypeRegistration::data

*Function*

Returns a reference to the value of type `T` in this registration's
[type data].

Returns `None` if no such value exists.

For a dynamic version of this method, see [`data_by_id`].

[type data]: TypeData
[`data_by_id`]: Self::data_by_id

```rust
fn data<T>(self: &Self) -> Option<&T>
```



## bevy_reflect::type_registry::TypeRegistration::data_by_id

*Function*

Returns a reference to the value with the given [`TypeId`] in this registration's
[type data].

Returns `None` if no such value exists.

For a static version of this method, see [`data`].

[type data]: TypeData
[`data`]: Self::data

```rust
fn data_by_id(self: &Self, type_id: TypeId) -> Option<&dyn TypeData>
```



## bevy_reflect::type_registry::TypeRegistration::data_mut

*Function*

Returns a mutable reference to the value of type `T` in this registration's
[type data].

Returns `None` if no such value exists.

For a dynamic version of this method, see [`data_mut_by_id`].

[type data]: TypeData
[`data_mut_by_id`]: Self::data_mut_by_id

```rust
fn data_mut<T>(self: & mut Self) -> Option<& mut T>
```



## bevy_reflect::type_registry::TypeRegistration::data_mut_by_id

*Function*

Returns a mutable reference to the value with the given [`TypeId`] in this registration's
[type data].

Returns `None` if no such value exists.

For a static version of this method, see [`data_mut`].

[type data]: TypeData
[`data_mut`]: Self::data_mut

```rust
fn data_mut_by_id(self: & mut Self, type_id: TypeId) -> Option<& mut dyn TypeData>
```



## bevy_reflect::type_registry::TypeRegistration::insert

*Function*

Inserts an instance of `T` into this registration's [type data].

If another instance of `T` was previously inserted, it is replaced.

Note that unlike [`TypeRegistration::register_type_data`], this will not
automatically insert any type data dependencies for `T`.
That will need to be done manually using [`CreateTypeData::insert_dependencies`].

[type data]: TypeData

```rust
fn insert<T>(self: & mut Self, data: T)
```



## bevy_reflect::type_registry::TypeRegistration::of

*Function*

Creates type registration information for `T`.

```rust
fn of<T>() -> Self
```



## bevy_reflect::type_registry::TypeRegistration::register_type_data

*Function*

Inserts the [`TypeData`] instance of `T` created for `V`, and inserts any
[`TypeData`] dependencies for that combination of `T` and `V`.

To register [`TypeData`] that requires input (i.e. it doesn't take `()` as its input),
see [`TypeRegistration::register_type_data_with`].

```rust
fn register_type_data<T, V>(self: & mut Self)
```



## bevy_reflect::type_registry::TypeRegistration::register_type_data_with

*Function*

Inserts the [`TypeData`] instance of `T` created for `V` with some input `I`,
and inserts any [`TypeData`] dependencies for that combination of `T`, `V`, and `I`.

To register [`TypeData`] that doesn't require input (i.e. it expects `()`),
see [`TypeRegistration::register_type_data`].

```rust
fn register_type_data_with<T, V, I>(self: & mut Self, input: I)
```



