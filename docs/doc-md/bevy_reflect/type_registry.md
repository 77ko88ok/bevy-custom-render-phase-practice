**bevy_reflect > type_registry**

# Module: type_registry

## Contents

**Structs**

- [`ReflectDeserialize`](#reflectdeserialize) - A struct used to deserialize reflected instances of a type.
- [`ReflectFromPtr`](#reflectfromptr) - [`Reflect`] values are commonly used in situations where the actual types of values
- [`ReflectSerialize`](#reflectserialize) - A struct used to serialize reflected instances of a type.
- [`TypeRegistration`](#typeregistration) - Runtime storage for type metadata, registered into the [`TypeRegistry`].
- [`TypeRegistry`](#typeregistry) - A registry of [reflected] types.
- [`TypeRegistryArc`](#typeregistryarc) - A synchronized wrapper around a [`TypeRegistry`].

**Traits**

- [`GetTypeRegistration`](#gettyperegistration) - A trait which allows a type to generate its [`TypeRegistration`]

---

## bevy_reflect::type_registry::GetTypeRegistration

*Trait*

A trait which allows a type to generate its [`TypeRegistration`]
for registration into the [`TypeRegistry`].

This trait is automatically implemented for items using [`#[derive(Reflect)]`](derive@crate::Reflect).
The macro also allows [`TypeData`] to be more easily registered.

If you need to use this trait as a generic bound along with other reflection traits,
for your convenience, consider using [`Reflectable`] instead.

See the [crate-level documentation] for more information on type registration.

[`Reflectable`]: crate::Reflectable
[crate-level documentation]: crate

**Methods:**

- `get_type_registration`: Returns the default [`TypeRegistration`] for this type.
- `register_type_dependencies`: Registers other types needed by this type.



## bevy_reflect::type_registry::ReflectDeserialize

*Struct*

A struct used to deserialize reflected instances of a type.

A `ReflectDeserialize` for type `T` can be obtained via
[`CreateTypeData::create_type_data`].

**Fields:**
- `func: fn(...)` - Function used by [`ReflectDeserialize::deserialize`] to

**Methods:**

- `fn deserialize<'de, D>(self: &Self, deserializer: D) -> Result<Box<dyn Reflect>, <D as >::Error>` - Deserializes a reflected value.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::type_registry::ReflectFromPtr

*Struct*

[`Reflect`] values are commonly used in situations where the actual types of values
are not known at runtime. In such situations you might have access to a `*const ()` pointer
that you know implements [`Reflect`], but have no way of turning it into a `&dyn Reflect`.

This is where [`ReflectFromPtr`] comes in, when creating a [`ReflectFromPtr`] for a given type `T: Reflect`.
Internally, this saves a concrete function `*mut T -> *mut dyn Reflect` which lets you create a trait object of [`Reflect`]
from a pointer.

# Example
```
use bevy_reflect::{TypeRegistry, Reflect, ReflectFromPtr};
use core::any::Any;

#[derive(Reflect)]
struct Reflected(String);

let mut type_registry = TypeRegistry::default();
type_registry.register::<Reflected>();

let mut value = Reflected("Hello world!".to_string());
let value: &dyn Any = &value;

let reflect_data = type_registry.get(core::any::TypeId::of::<Reflected>()).unwrap();
let reflect_from_ptr = reflect_data.data::<ReflectFromPtr>().unwrap();
let value = reflect_from_ptr.as_reflect(value).unwrap();

assert_eq!(value.downcast_ref::<Reflected>().unwrap().0, "Hello world!");
```

**Methods:**

- `fn type_id(self: &Self) -> TypeId` - Returns the [`TypeId`] that the [`ReflectFromPtr`] was constructed for.
- `fn raw_pointer_cast(self: &Self) -> fn(...)` - Returns the underlying function to cast from an arbitrary pointer to a [`dyn Reflect`]
- `fn as_reflect<'a>(self: &Self, any: &'a dyn Any) -> Option<&'a dyn Reflect>` - Converts a [`&dyn Any`] into a [`&dyn Reflect`] if the type matches the type used to
- `fn as_reflect_mut<'a>(self: &Self, any: &'a  mut dyn Any) -> Option<&'a  mut dyn Reflect>` - Converts a [`&mut dyn Any`] into a [`&mut dyn Reflect`] if the type matches the type used to
- `fn box_as_reflect(self: &Self, any: Box<dyn Any>) -> Result<Box<dyn Reflect>, Box<dyn Any>>` - Converts a [`Box<dyn Any>`] into a [`Box<dyn Reflect>`] if the type matches the type used to
- `fn arc_as_reflect(self: &Self, any: Arc<dyn Any>) -> Result<Arc<dyn Reflect>, Arc<dyn Any>>` - Converts a [`Arc<dyn Any>`] into a [`Arc<dyn Reflect>`] if the type matches the type used to
- `fn ptr_as_reflect<'a>(self: &Self, val: Ptr<'a>) -> &'a dyn Reflect` - Convert `Ptr` into `&dyn Reflect`.
- `fn ptr_as_reflect_mut<'a>(self: &Self, val: PtrMut<'a>) -> &'a  mut dyn Reflect` - Convert `PtrMut` into `&mut dyn Reflect`.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::type_registry::ReflectSerialize

*Struct*

A struct used to serialize reflected instances of a type.

A `ReflectSerialize` for type `T` can be obtained via
[`CreateTypeData::create_type_data`].

**Methods:**

- `fn get_serializable<'a>(self: &Self, value: &'a dyn Reflect) -> Serializable<'a>` - Turn the value into a serializable representation
- `fn serialize<S>(self: &Self, value: &dyn Reflect, serializer: S) -> Result<<S as >::Ok, <S as >::Error>` - Serializes a reflected value.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::type_registry::TypeRegistration

*Struct*

Runtime storage for type metadata, registered into the [`TypeRegistry`].

An instance of `TypeRegistration` can be created using the [`TypeRegistration::of`] method,
but is more often automatically generated using [`#[derive(Reflect)]`](derive@crate::Reflect) which itself generates
an implementation of the [`GetTypeRegistration`] trait.

Along with the type's [`TypeInfo`],
this struct also contains a type's registered [`TypeData`].

See the [crate-level documentation] for more information on type registration.

# Example

```
# use bevy_reflect::{TypeRegistration, std_traits::ReflectDefault, CreateTypeData};
let mut registration = TypeRegistration::of::<Option<String>>();

assert_eq!("core::option::Option<alloc::string::String>", registration.type_info().type_path());
assert_eq!("Option<String>", registration.type_info().type_path_table().short_path());

registration.insert::<ReflectDefault>(CreateTypeData::<Option<String>>::create_type_data(()));
assert!(registration.data::<ReflectDefault>().is_some())
```

[crate-level documentation]: crate

**Methods:**

- `fn of<T>() -> Self` - Creates type registration information for `T`.
- `fn type_id(self: &Self) -> TypeId` - Returns the [`TypeId`] of the type.
- `fn type_info(self: &Self) -> &'static TypeInfo` - Returns a reference to the registration's [`TypeInfo`]
- `fn insert<T>(self: & mut Self, data: T)` - Inserts an instance of `T` into this registration's [type data].
- `fn get_or_insert_data_with<T, impl FnOnce() -> T>(self: & mut Self, get_data: impl Trait) -> & mut T` - Gets the instance of `T` into this registration's [type data], if it exists. If it does not
- `fn register_type_data<T, V>(self: & mut Self)` - Inserts the [`TypeData`] instance of `T` created for `V`, and inserts any
- `fn register_type_data_with<T, V, I>(self: & mut Self, input: I)` - Inserts the [`TypeData`] instance of `T` created for `V` with some input `I`,
- `fn data<T>(self: &Self) -> Option<&T>` - Returns a reference to the value of type `T` in this registration's
- `fn data_by_id(self: &Self, type_id: TypeId) -> Option<&dyn TypeData>` - Returns a reference to the value with the given [`TypeId`] in this registration's
- `fn data_mut<T>(self: & mut Self) -> Option<& mut T>` - Returns a mutable reference to the value of type `T` in this registration's
- `fn data_mut_by_id(self: & mut Self, type_id: TypeId) -> Option<& mut dyn TypeData>` - Returns a mutable reference to the value with the given [`TypeId`] in this registration's
- `fn contains<T>(self: &Self) -> bool` - Returns true if this registration contains the given [type data].
- `fn contains_by_id(self: &Self, type_id: TypeId) -> bool` - Returns true if this registration contains the given [type data] with [`TypeId`].
- `fn len(self: &Self) -> usize` - The total count of [type data] in this registration.
- `fn is_empty(self: &Self) -> bool` - Returns true if this registration has no [type data].
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all [type data] in this registration.
- `fn iter_mut(self: & mut Self) -> impl Trait` - Returns a mutable iterator over all [type data] in this registration.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::type_registry::TypeRegistry

*Struct*

A registry of [reflected] types.

This struct is used as the central store for type information.
[Registering] a type will generate a new [`TypeRegistration`] entry in this store
using a type's [`GetTypeRegistration`] implementation
(which is automatically implemented when using [`#[derive(Reflect)]`](derive@crate::Reflect)).

See the [crate-level documentation] for more information.

[reflected]: crate
[Registering]: TypeRegistry::register
[crate-level documentation]: crate

**Methods:**

- `fn empty() -> Self` - Create a type registry with *no* registered types.
- `fn new() -> Self` - Create a type registry with default registrations for primitive types.
- `fn register_derived_types(self: & mut Self)` - Register all non-generic types annotated with `#[derive(Reflect)]`.
- `fn register<T>(self: & mut Self)` - Attempts to register the type `T` if it has not yet been registered already.
- `fn register_by_val<T>(self: & mut Self, _: &T)` - Attempts to register the referenced type `T` if it has not yet been registered.
- `fn add_registration(self: & mut Self, registration: TypeRegistration) -> bool` - Attempts to register the type described by `registration`.
- `fn overwrite_registration(self: & mut Self, registration: TypeRegistration)` - Registers the type described by `registration`.
- `fn register_type_data<T, D>(self: & mut Self)` - Registers the type data `D` for type `T`.
- `fn register_type_data_with<T, D, P>(self: & mut Self, params: P)` - Registers the type data `D` with parameter `P` for type `T`.
- `fn register_type_conversion<T, U, F>(self: & mut Self, function: F)` - Registers a fallible conversion from type T to U with the reflection
- `fn register_into_type_conversion<T, U>(self: & mut Self)` - Given types T and U, where `U: From<T>`, registers that conversion with
- `fn contains(self: &Self, type_id: TypeId) -> bool` - Whether the type with given [`TypeId`] has been registered in this registry.
- `fn get(self: &Self, type_id: TypeId) -> Option<&TypeRegistration>` - Returns a reference to the [`TypeRegistration`] of the type with the
- `fn get_mut(self: & mut Self, type_id: TypeId) -> Option<& mut TypeRegistration>` - Returns a mutable reference to the [`TypeRegistration`] of the type with
- `fn get_with_type_path(self: &Self, type_path: &str) -> Option<&TypeRegistration>` - Returns a reference to the [`TypeRegistration`] of the type with the
- `fn get_with_type_path_mut(self: & mut Self, type_path: &str) -> Option<& mut TypeRegistration>` - Returns a mutable reference to the [`TypeRegistration`] of the type with
- `fn get_with_short_type_path(self: &Self, short_type_path: &str) -> Option<&TypeRegistration>` - Returns a reference to the [`TypeRegistration`] of the type with
- `fn get_with_short_type_path_mut(self: & mut Self, short_type_path: &str) -> Option<& mut TypeRegistration>` - Returns a mutable reference to the [`TypeRegistration`] of the type with
- `fn is_ambiguous(self: &Self, short_type_path: &str) -> bool` - Returns `true` if the given [short type path] is ambiguous, that is, it matches multiple registered types.
- `fn get_type_data<T>(self: &Self, type_id: TypeId) -> Option<&T>` - Returns a reference to the [`TypeData`] of type `T` associated with the given [`TypeId`].
- `fn get_type_data_mut<T>(self: & mut Self, type_id: TypeId) -> Option<& mut T>` - Returns a mutable reference to the [`TypeData`] of type `T` associated with the given [`TypeId`].
- `fn get_type_info(self: &Self, type_id: TypeId) -> Option<&'static TypeInfo>` - Returns the [`TypeInfo`] associated with the given [`TypeId`].
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the [`TypeRegistration`]s of the registered
- `fn iter_mut(self: & mut Self) -> impl Trait` - Returns a mutable iterator over the [`TypeRegistration`]s of the registered
- `fn iter_with_data<T>(self: &Self) -> impl Trait` - Checks to see if the [`TypeData`] of type `T` is associated with each registered type,

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_reflect::type_registry::TypeRegistryArc

*Struct*

A synchronized wrapper around a [`TypeRegistry`].

**Fields:**
- `internal: bevy_platform::Arc<bevy_platform::RwLock<TypeRegistry>>` - The wrapped [`TypeRegistry`].

**Methods:**

- `fn read(self: &Self) -> RwLockReadGuard<TypeRegistry>` - Takes a read lock on the underlying [`TypeRegistry`].
- `fn write(self: &Self) -> RwLockWriteGuard<TypeRegistry>` - Takes a write lock on the underlying [`TypeRegistry`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



