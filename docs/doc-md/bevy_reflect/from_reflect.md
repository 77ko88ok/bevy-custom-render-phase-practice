**bevy_reflect > from_reflect**

# Module: from_reflect

## Contents

**Structs**

- [`ReflectFromReflect`](#reflectfromreflect) - Type data that represents the [`FromReflect`] trait and allows it to be used dynamically.

**Traits**

- [`FromReflect`](#fromreflect) - A trait that enables types to be dynamically constructed from reflected data.

---

## bevy_reflect::from_reflect::FromReflect

*Trait*

A trait that enables types to be dynamically constructed from reflected data.

It's recommended to use the [derive macro] rather than manually implementing this trait.

`FromReflect` allows dynamic proxy types, like [`DynamicStruct`], to be used to generate
their concrete counterparts.
It can also be used to partially or fully clone a type (depending on whether it has
ignored fields or not).

In some cases, this trait may even be required.
Deriving [`Reflect`] on an enum requires all its fields to implement `FromReflect`.
Additionally, some complex types like `Vec<T>` require that their element types
implement this trait.
The reason for such requirements is that some operations require new data to be constructed,
such as swapping to a new variant or pushing data to a homogeneous list.

See the [crate-level documentation] to see how this trait can be used.

[derive macro]: bevy_reflect_derive::FromReflect
[`DynamicStruct`]: crate::structs::DynamicStruct
[crate-level documentation]: crate

**Methods:**

- `from_reflect`: Constructs a concrete instance of `Self` from a reflected value.
- `take_from_reflect`: Attempts to downcast the given value to `Self` using,



## bevy_reflect::from_reflect::ReflectFromReflect

*Struct*

Type data that represents the [`FromReflect`] trait and allows it to be used dynamically.

`FromReflect` allows dynamic types (e.g. [`DynamicStruct`], [`DynamicEnum`], etc.) to be converted
to their full, concrete types. This is most important when it comes to deserialization where it isn't
guaranteed that every field exists when trying to construct the final output.

However, to do this, you normally need to specify the exact concrete type:

```
# use bevy_reflect::{tuple_struct::DynamicTupleStruct, FromReflect, Reflect};
#[derive(Reflect, PartialEq, Eq, Debug)]
struct Foo(#[reflect(default = "default_value")] usize);

fn default_value() -> usize { 123 }

let reflected = DynamicTupleStruct::default();

let concrete: Foo = <Foo as FromReflect>::from_reflect(&reflected).unwrap();

assert_eq!(Foo(123), concrete);
```

In a dynamic context where the type might not be known at compile-time, this is nearly impossible to do.
That is why this type data struct exists— it allows us to construct the full type without knowing
what the actual type is.

# Example

```
# use bevy_reflect::{tuple_struct::DynamicTupleStruct, Reflect, ReflectFromReflect, Typed, TypeRegistry, TypePath};
# #[derive(Reflect, PartialEq, Eq, Debug)]
# struct Foo(#[reflect(default = "default_value")] usize);
# fn default_value() -> usize { 123 }
# let mut registry = TypeRegistry::new();
# registry.register::<Foo>();

let mut reflected = DynamicTupleStruct::default();
reflected.set_represented_type(Some(<Foo as Typed>::type_info()));

let registration = registry.get_with_type_path(<Foo as TypePath>::type_path()).unwrap();
let rfr = registration.data::<ReflectFromReflect>().unwrap();

let concrete: Box<dyn Reflect> = rfr.from_reflect(&reflected).unwrap();

assert_eq!(Foo(123), concrete.take::<Foo>().unwrap());
```

[`DynamicStruct`]: crate::structs::DynamicStruct
[`DynamicEnum`]: crate::enums::DynamicEnum

**Methods:**

- `fn from_reflect(self: &Self, reflect_value: &dyn PartialReflect) -> Option<Box<dyn Reflect>>` - Perform a [`FromReflect::from_reflect`] conversion on the given reflection object.

**Trait Implementations:**

- **CreateTypeData**
  - `fn create_type_data(_input: ()) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



