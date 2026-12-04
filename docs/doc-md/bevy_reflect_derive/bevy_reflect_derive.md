**bevy_reflect_derive**

# Module: bevy_reflect_derive

## Contents

**Proc Macros**

- [`impl_from_reflect_opaque`](#impl_from_reflect_opaque) - A macro used to generate a `FromReflect` trait implementation for the given type.
- [`impl_reflect`](#impl_reflect) - A replacement for `#[derive(Reflect)]` to be used with foreign types which
- [`impl_reflect_opaque`](#impl_reflect_opaque) - A macro used to generate reflection trait implementations for the given type.
- [`impl_type_path`](#impl_type_path) - A replacement for [deriving `TypePath`] for use on foreign types.
- [`load_type_registrations`](#load_type_registrations) - Collects and loads type registrations when using `auto_register_static` feature.
- [`reflect_remote`](#reflect_remote) - Generates a wrapper type that can be used to "derive `Reflect`" for remote types.
- [`reflect_trait`](#reflect_trait) - A macro that automatically generates type data for traits, which their implementors can then register.

---

## bevy_reflect_derive::impl_from_reflect_opaque

*Function-like Macro*

A macro used to generate a `FromReflect` trait implementation for the given type.

This is functionally the same as [deriving `FromReflect`] on a type that [derives `Reflect`] using
the `#[reflect(opaque)]` container attribute.

The only reason this macro exists is so that `bevy_reflect` can easily implement `FromReflect` on
primitives and other opaque types internally.

Please note that this macro will not work with any type that [derives `Reflect`] normally
or makes use of the [`impl_reflect_opaque!`] macro, as those macros also implement `FromReflect`
by default.

# Examples

```ignore (bevy_reflect is not accessible from this crate)
impl_from_reflect_opaque!(foo<T1, T2: Baz> where T1: Bar);
```

[deriving `FromReflect`]: FromReflect
[derives `Reflect`]: Reflect

```rust
impl_from_reflect_opaque!(...)
```



## bevy_reflect_derive::impl_reflect

*Function-like Macro*

A replacement for `#[derive(Reflect)]` to be used with foreign types which
the definitions of cannot be altered.

This macro is an alternative to [`impl_reflect_opaque!`] and [`impl_from_reflect_opaque!`]
which implement foreign types as Opaque types. Note that there is no `impl_from_reflect`,
as this macro will do the job of both. This macro implements them using one of the reflect
variant traits (`bevy_reflect::{Struct, TupleStruct, Enum}`, etc.),
which have greater functionality. The type being reflected must be in scope, as you cannot
qualify it in the macro as e.g. `bevy::prelude::Vec3`.

It is necessary to add a `#[type_path = "my_crate::foo"]` attribute to all types.

It may be necessary to add `#[reflect(Default)]` for some types, specifically non-constructible
foreign types. Without `Default` reflected for such types, you will usually get an arcane
error message and fail to compile. If the type does not implement `Default`, it may not
be possible to reflect without extending the macro.


# Example
Implementing `Reflect` for `bevy::prelude::Vec3` as a struct type:
```ignore (bevy_reflect is not accessible from this crate)
use bevy::prelude::Vec3;

impl_reflect!(
    #[reflect(PartialEq, Serialize, Deserialize, Default)]
    #[type_path = "bevy::prelude"]
    struct Vec3 {
        x: f32,
        y: f32,
        z: f32
    }
);
```

```rust
impl_reflect!(...)
```



## bevy_reflect_derive::impl_reflect_opaque

*Function-like Macro*

A macro used to generate reflection trait implementations for the given type.

This is functionally the same as [deriving `Reflect`] using the `#[reflect(opaque)]` container attribute.

The only reason for this macro's existence is so that `bevy_reflect` can easily implement the reflection traits
on primitives and other opaque types internally.

Since this macro also implements `TypePath`, the type path must be explicit.
See [`impl_type_path!`] for the exact syntax.

# Examples

Types can be passed with or without registering type data:

```ignore (bevy_reflect is not accessible from this crate)
impl_reflect_opaque!(my_crate::Foo);
impl_reflect_opaque!(my_crate::Bar(Debug, Default, Serialize, Deserialize));
```

Generic types can also specify their parameters and bounds:

```ignore (bevy_reflect is not accessible from this crate)
impl_reflect_opaque!(my_crate::Foo<T1, T2: Baz> where T1: Bar (Default, Serialize, Deserialize));
```

Custom type paths can be specified:

```ignore (bevy_reflect is not accessible from this crate)
impl_reflect_opaque!((in not_my_crate as NotFoo) Foo(Debug, Default));
```

[deriving `Reflect`]: Reflect

```rust
impl_reflect_opaque!(...)
```



## bevy_reflect_derive::impl_type_path

*Function-like Macro*

A replacement for [deriving `TypePath`] for use on foreign types.

Since (unlike the derive) this macro may be invoked in a different module to where the type is defined,
it requires an 'absolute' path definition.

Specifically, a leading `::` denoting a global path must be specified
or a preceding `(in my_crate::foo)` to specify the custom path must be used.

# Examples

Implementing `TypePath` on a foreign type:
```ignore (bevy_reflect is not accessible from this crate)
impl_type_path!(::foreign_crate::foo::bar::Baz);
```

On a generic type (this can also accept trait bounds):
```ignore (bevy_reflect is not accessible from this crate)
impl_type_path!(::foreign_crate::Foo<T>);
impl_type_path!(::foreign_crate::Goo<T: ?Sized>);
```

On a primitive (note this will not compile for a non-primitive type):
```ignore (bevy_reflect is not accessible from this crate)
impl_type_path!(bool);
```

With a custom type path:
```ignore (bevy_reflect is not accessible from this crate)
impl_type_path!((in other_crate::foo::bar) Baz);
```

With a custom type path and a custom type name:
```ignore (bevy_reflect is not accessible from this crate)
impl_type_path!((in other_crate::foo as Baz) Bar);
```

[deriving `TypePath`]: TypePath

```rust
impl_type_path!(...)
```



## bevy_reflect_derive::load_type_registrations

*Function-like Macro*

Collects and loads type registrations when using `auto_register_static` feature.

Correctly using this macro requires following:
1. This macro must be called **last** during compilation. This can be achieved by putting your main function
   in a separate crate or restructuring your project to be separated into `bin` and `lib`, and putting this macro in `bin`.
   Any automatic type registrations using `#[derive(Reflect)]` within the same crate as this macro are not guaranteed to run.
2. Your project must be compiled with `auto_register_static` feature **and** `BEVY_REFLECT_AUTO_REGISTER_STATIC=1` env variable.
   Enabling the feature generates registration functions while setting the variable enables export and
   caching of registration function names.
3. Must be called before creating `App` or using `TypeRegistry::register_derived_types`.

If you're experiencing linking issues try running `cargo clean` before rebuilding.

```rust
load_type_registrations!(...)
```



## bevy_reflect_derive::reflect_remote

*Attribute Macro*

Generates a wrapper type that can be used to "derive `Reflect`" for remote types.

This works by wrapping the remote type in a generated wrapper that has the `#[repr(transparent)]` attribute.
The generated `ReflectRemote` implementation uses this representation to convert between the
wrapper and remote type.

# Defining the Wrapper

Before defining the wrapper type, please note that it is _required_ that all fields of the remote type are public.
The generated code will, at times, need to access or mutate them,
and we do not currently have a way to assign getters/setters to each field
(but this may change in the future).

The wrapper definition should match the remote type 1-to-1.
This includes the naming and ordering of the fields and variants.

Generics and lifetimes do _not_ need to have the same names, however, they _do_ need to follow the same order.
Additionally, whether generics are inlined or placed in a where clause should not matter.

Lastly, all macros and doc-comments should be placed __below__ this attribute.
If they are placed above, they will not be properly passed to the generated wrapper type.

# Example

Given a remote type, `RemoteType`:

```
#[derive(Default)]
struct RemoteType<T>
where
  T: Default + Clone,
{
  pub foo: T,
  pub bar: usize
}
```

We would define our wrapper type as such:

```ignore
use external_crate::RemoteType;

#[reflect_remote(RemoteType<T>)]
#[derive(Default)]
pub struct WrapperType<T: Default + Clone> {
  pub foo: T,
  pub bar: usize
}
```

Apart from all the reflection trait implementations, this generates something like the following:

```ignore
use external_crate::RemoteType;

#[derive(Default)]
#[repr(transparent)]
pub struct Wrapper<T: Default + Clone>(RemoteType<T>);
```

# Usage as a Field

You can tell `Reflect` to use a remote type's wrapper internally on fields of a struct or enum.
This allows the real type to be used as usual while `Reflect` handles everything internally.
To do this, add the `#[reflect(remote = path::to::MyType)]` attribute to your field:

```ignore
#[derive(Reflect)]
struct SomeStruct {
  #[reflect(remote = RemoteTypeWrapper)]
  data: RemoteType
}
```

## Conversion

The wrapper type must implement `ReflectRemote` with `Remote` equal to the field's actual
type. Generated reflection code uses the wrapper's conversion methods; in particular,
`FromReflect` calls `ReflectRemote::into_remote` to construct the field value.


```rust
#[reflect_remote]
```



## bevy_reflect_derive::reflect_trait

*Attribute Macro*

A macro that automatically generates type data for traits, which their implementors can then register.

The output of this macro is a struct that takes reflected instances of the implementor's type
and returns the value as a trait object.
Because of this, **it can only be used on [object-safe] traits.**

For a trait named `MyTrait`, this will generate the struct `ReflectMyTrait`.
The generated struct can be created using `CreateTypeData` with any type that implements the trait.
The creation and registration of this generated struct as type data can be automatically handled
by [`#[derive(Reflect)]`](Reflect).

# Example

```ignore (bevy_reflect is not accessible from this crate)
# use std::any::TypeId;
# use bevy_reflect_derive::{Reflect, reflect_trait};
#[reflect_trait] // Generates `ReflectMyTrait`
trait MyTrait {
  fn print(&self) -> &str;
}

#[derive(Reflect)]
#[reflect(MyTrait)] // Automatically registers `ReflectMyTrait`
struct SomeStruct;

impl MyTrait for SomeStruct {
  fn print(&self) -> &str {
    "Hello, World!"
  }
}

// We can create the type data manually if we wanted:
let my_trait: ReflectMyTrait = CreateTypeData::<SomeStruct>::create_type_data(());

// Or we can simply get it from the registry:
let mut registry = TypeRegistry::default();
registry.register::<SomeStruct>();
let my_trait = registry
  .get_type_data::<ReflectMyTrait>(TypeId::of::<SomeStruct>())
  .unwrap();

// Then use it on reflected data
let reflected: Box<dyn Reflect> = Box::new(SomeStruct);
let reflected_my_trait: &dyn MyTrait = my_trait.get(&*reflected).unwrap();
assert_eq!("Hello, World!", reflected_my_trait.print());
```

[object-safe]: https://doc.rust-lang.org/reference/items/traits.html#object-safety

```rust
#[reflect_trait]
```



