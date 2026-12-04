**bevy_reflect > ty**

# Module: ty

## Contents

**Structs**

- [`Type`](#type) - The base representation of a Rust type.

---

## bevy_reflect::ty::Type

*Struct*

The base representation of a Rust type.

When possible, it is recommended to use [`&'static TypeInfo`] instead of this
as it provides more information as well as being smaller
(since a reference only takes the same number of bytes as a `usize`).

However, where a static reference to [`TypeInfo`] is not possible,
such as with trait objects and other types that can't implement [`Typed`],
this type can be used instead.

It only requires that the type implements [`TypePath`].

And unlike [`TypeInfo`], this type implements [`Copy`], [`Eq`], and [`Hash`],
making it useful as a key type.

It's especially helpful when compared to [`TypeId`] as it can provide the
actual [type path] when debugging, while still having the same performance
as hashing/comparing [`TypeId`] directly—at the cost of a little more memory.

# Examples

```
use bevy_reflect::{Type, TypePath};

fn assert_char<T: ?Sized + TypePath>(t: &T) -> Result<(), String> {
    let ty = Type::of::<T>();
    if Type::of::<char>() == ty {
        Ok(())
    } else {
        Err(format!("expected `char`, got `{}`", ty.path()))
    }
}

assert_eq!(
    assert_char(&'a'),
    Ok(())
);
assert_eq!(
    assert_char(&String::from("Hello, world!")),
    Err(String::from("expected `char`, got `alloc::string::String`"))
);
```

[`&'static TypeInfo`]: crate::info::TypeInfo
[`TypeInfo`]: crate::info::TypeInfo
[`Typed`]: crate::info::Typed

**Methods:**

- `fn of<T>() -> Self` - Create a new [`Type`] from a type that implements [`TypePath`].
- `fn id(self: &Self) -> TypeId` - Returns the [`TypeId`] of the type.
- `fn path(self: &Self) -> &'static str` - See [`crate::type_path::TypePath::type_path`].
- `fn short_path(self: &Self) -> &'static str` - See [`crate::type_path::TypePath::short_type_path`].
- `fn ident(self: &Self) -> Option<&'static str>` - See [`crate::type_path::TypePath::type_ident`].
- `fn crate_name(self: &Self) -> Option<&'static str>` - See [`crate::type_path::TypePath::crate_name`].
- `fn module_path(self: &Self) -> Option<&'static str>` - See [`crate::type_path::TypePath::module_path`].
- `fn type_path_table(self: &Self) -> &TypePathTable` - A representation of the type path of this.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



