**bevy_reflect > type_registry > TypeRegistry**

# Module: type_registry::TypeRegistry

## Contents

**Functions**

- [`add_registration`](#add_registration) - Attempts to register the type described by `registration`.
- [`get_type_info`](#get_type_info) - Returns the [`TypeInfo`] associated with the given [`TypeId`].
- [`overwrite_registration`](#overwrite_registration) - Registers the type described by `registration`.
- [`register`](#register) - Attempts to register the type `T` if it has not yet been registered already.
- [`register_derived_types`](#register_derived_types) - Register all non-generic types annotated with `#[derive(Reflect)]`.
- [`register_type_data`](#register_type_data) - Registers the type data `D` for type `T`.
- [`register_type_data_with`](#register_type_data_with) - Registers the type data `D` with parameter `P` for type `T`.

---

## bevy_reflect::type_registry::TypeRegistry::add_registration

*Function*

Attempts to register the type described by `registration`.

If the registration for the type already exists, it will not be registered again.

To forcibly register the type, overwriting any existing registration, use the
[`overwrite_registration`](Self::overwrite_registration) method instead.

This method will _not_ register type dependencies.
Use [`register`](Self::register) to register a type with its dependencies.

Returns `true` if the registration was added and `false` if it already exists.

```rust
fn add_registration(self: & mut Self, registration: TypeRegistration) -> bool
```



## bevy_reflect::type_registry::TypeRegistry::get_type_info

*Function*

Returns the [`TypeInfo`] associated with the given [`TypeId`].

If the specified type has not been registered, returns `None`.

```rust
fn get_type_info(self: &Self, type_id: TypeId) -> Option<&'static TypeInfo>
```



## bevy_reflect::type_registry::TypeRegistry::overwrite_registration

*Function*

Registers the type described by `registration`.

If the registration for the type already exists, it will be overwritten.

To avoid overwriting existing registrations, it's recommended to use the
[`register`](Self::register) or [`add_registration`](Self::add_registration) methods instead.

This method will _not_ register type dependencies.
Use [`register`](Self::register) to register a type with its dependencies.

```rust
fn overwrite_registration(self: & mut Self, registration: TypeRegistration)
```



## bevy_reflect::type_registry::TypeRegistry::register

*Function*

Attempts to register the type `T` if it has not yet been registered already.

This will also recursively register any type dependencies as specified by [`GetTypeRegistration::register_type_dependencies`].
When deriving `Reflect`, this will generally be all the fields of the struct or enum variant.
As with any type registration, these type dependencies will not be registered more than once.

If the registration for type `T` already exists, it will not be registered again and neither will its type dependencies.
To register the type, overwriting any existing registration, use [register](Self::overwrite_registration) instead.

Additionally, this will add any reflect [type data](TypeData) as specified in the [`Reflect`] derive.

# Example

```
# use core::any::TypeId;
# use bevy_reflect::{Reflect, TypeRegistry, std_traits::ReflectDefault};
#[derive(Reflect, Default)]
#[reflect(Default)]
struct Foo {
  name: Option<String>,
  value: i32
}

let mut type_registry = TypeRegistry::default();

type_registry.register::<Foo>();

// The main type
assert!(type_registry.contains(TypeId::of::<Foo>()));

// Its type dependencies
assert!(type_registry.contains(TypeId::of::<Option<String>>()));
assert!(type_registry.contains(TypeId::of::<i32>()));

// Its type data
assert!(type_registry.get_type_data::<ReflectDefault>(TypeId::of::<Foo>()).is_some());
```

```rust
fn register<T>(self: & mut Self)
```



## bevy_reflect::type_registry::TypeRegistry::register_derived_types

*Function*

Register all non-generic types annotated with `#[derive(Reflect)]`.

Calling this method is equivalent to calling [`register`](Self::register) on all types without generic parameters
that derived [`Reflect`] trait.

This method is supported on Linux, macOS, Windows, iOS, Android, and Web via the `inventory` crate.
It does nothing on platforms not supported by either of those crates.

# Example

```
# use std::any::TypeId;
# use bevy_reflect::{Reflect, TypeRegistry, std_traits::ReflectDefault};
#[derive(Reflect, Default)]
#[reflect(Default)]
struct Foo {
  name: Option<String>,
  value: i32
}

let mut type_registry = TypeRegistry::empty();
type_registry.register_derived_types();

// The main type
assert!(type_registry.contains(TypeId::of::<Foo>()));

// Its type dependencies
assert!(type_registry.contains(TypeId::of::<Option<String>>()));
assert!(type_registry.contains(TypeId::of::<i32>()));

// Its type data
assert!(type_registry.get_type_data::<ReflectDefault>(TypeId::of::<Foo>()).is_some());
```

```rust
fn register_derived_types(self: & mut Self)
```



## bevy_reflect::type_registry::TypeRegistry::register_type_data

*Function*

Registers the type data `D` for type `T`.

Most of the time [`TypeRegistry::register`] can be used instead to register a type you derived [`Reflect`] for.
However, in cases where you want to add a piece of type data that was not included in the list of `#[reflect(...)]` type data in the derive,
or where the type is generic and cannot register the type data unconditionally without knowing the specific type parameters,
this method can be used to insert additional type data.

# Example
```
use bevy_reflect::{TypeRegistry, ReflectSerialize, ReflectDeserialize};

let mut type_registry = TypeRegistry::default();
type_registry.register::<Option<String>>();
type_registry.register_type_data::<Option<String>, ReflectSerialize>();
type_registry.register_type_data::<Option<String>, ReflectDeserialize>();
```

```rust
fn register_type_data<T, D>(self: & mut Self)
```



## bevy_reflect::type_registry::TypeRegistry::register_type_data_with

*Function*

Registers the type data `D` with parameter `P` for type `T`.

Most of the time [`TypeRegistry::register`] can be used instead to register a type you derived [`Reflect`] for.
However, in cases where you want to add a piece of type data that was not included in the list of `#[reflect(...)]` type data in the derive,
or where the type is generic and cannot register the type data unconditionally without knowing the specific type parameters,
this method can be used to insert additional type data.

If no parameters are needed for the type data or the type data does not accept parameters,
then [`TypeRegistry::register_type_data`] may be used instead.

```rust
fn register_type_data_with<T, D, P>(self: & mut Self, params: P)
```



