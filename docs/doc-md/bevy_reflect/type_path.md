**bevy_reflect > type_path**

# Module: type_path

## Contents

**Structs**

- [`TypePathTable`](#typepathtable) - Provides dynamic access to all methods on [`TypePath`].

**Traits**

- [`DynamicTypePath`](#dynamictypepath) - Dynamic dispatch for [`TypePath`].
- [`TypePath`](#typepath) - A static accessor to type paths and names.

---

## bevy_reflect::type_path::DynamicTypePath

*Trait*

Dynamic dispatch for [`TypePath`].

Since this is a supertrait of [`Reflect`] its methods can be called on a `dyn Reflect`.

[`Reflect`]: crate::Reflect

**Methods:**

- `reflect_type_path`: See [`TypePath::type_path`].
- `reflect_short_type_path`: See [`TypePath::short_type_path`].
- `reflect_type_ident`: See [`TypePath::type_ident`].
- `reflect_crate_name`: See [`TypePath::crate_name`].
- `reflect_module_path`: See [`TypePath::module_path`].



## bevy_reflect::type_path::TypePath

*Trait*

A static accessor to type paths and names.

The engine uses this trait over [`core::any::type_name`] for stability and flexibility.

This trait is automatically implemented by the `#[derive(Reflect)]` macro
and allows type path information to be processed without an instance of that type.

Implementors may have difficulty in generating references with static
lifetimes. Luckily, this crate comes with some [utility] structs, to make generating these
statics much simpler.

# Stability

Certain parts of the engine, e.g. [(de)serialization], rely on type paths as identifiers
for matching dynamic values to concrete types.

Using [`core::any::type_name`], a scene containing `my_crate::foo::MyComponent` would break,
failing to deserialize if the component was moved from the `foo` module to the `bar` module,
becoming `my_crate::bar::MyComponent`.
This trait, through attributes when deriving itself or [`Reflect`], can ensure breaking changes are avoidable.

The only external factor we rely on for stability when deriving is the [`module_path!`] macro,
only if the derive does not provide a `#[type_path = "..."]` attribute.

# Anonymity

Some methods on this trait return `Option<&'static str>` over `&'static str`
because not all types define all parts of a type path, for example the array type `[T; N]`.

Such types are 'anonymous' in that they have only a defined [`type_path`] and [`short_type_path`]
and the methods [`crate_name`], [`module_path`] and [`type_ident`] all return `None`.

Primitives are treated like anonymous types, except they also have a defined [`type_ident`].

# Example

```
use bevy_reflect::TypePath;

// This type path will not change with compiler versions or recompiles,
// although it will not be the same if the definition is moved.
#[derive(TypePath)]
struct NonStableTypePath;

// This type path will never change, even if the definition is moved.
#[derive(TypePath)]
#[type_path = "my_crate::foo"]
struct StableTypePath;

// Type paths can have any number of path segments.
#[derive(TypePath)]
#[type_path = "my_crate::foo::bar::baz"]
struct DeeplyNestedStableTypePath;

// Including just a crate name!
#[derive(TypePath)]
#[type_path = "my_crate"]
struct ShallowStableTypePath;

// We can also rename the identifier/name of types.
#[derive(TypePath)]
#[type_path = "my_crate::foo"]
#[type_name = "RenamedStableTypePath"]
struct NamedStableTypePath;

// Generics are also supported.
#[derive(TypePath)]
#[type_path = "my_crate::foo"]
struct StableGenericTypePath<T, const N: usize>([T; N]);
```

[utility]: crate::utility
[(de)serialization]: crate::serde::ReflectDeserializer
[`Reflect`]: crate::Reflect
[`type_path`]: TypePath::type_path
[`short_type_path`]: TypePath::short_type_path
[`crate_name`]: TypePath::crate_name
[`module_path`]: TypePath::module_path
[`type_ident`]: TypePath::type_ident

**Methods:**

- `type_path`: Returns the fully qualified path of the underlying type.
- `short_type_path`: Returns a short, pretty-print enabled path to the type.
- `type_ident`: Returns the name of the type, or [`None`] if it is [anonymous].
- `crate_name`: Returns the name of the crate the type is in, or [`None`] if it is [anonymous].
- `module_path`: Returns the path to the module the type is in, or [`None`] if it is [anonymous].



## bevy_reflect::type_path::TypePathTable

*Struct*

Provides dynamic access to all methods on [`TypePath`].

**Methods:**

- `fn of<T>() -> Self` - Creates a new table from a type.
- `fn path(self: &Self) -> &'static str` - See [`TypePath::type_path`].
- `fn short_path(self: &Self) -> &'static str` - See [`TypePath::short_type_path`].
- `fn ident(self: &Self) -> Option<&'static str>` - See [`TypePath::type_ident`].
- `fn crate_name(self: &Self) -> Option<&'static str>` - See [`TypePath::crate_name`].
- `fn module_path(self: &Self) -> Option<&'static str>` - See [`TypePath::module_path`].

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



