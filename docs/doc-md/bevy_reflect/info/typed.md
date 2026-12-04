**bevy_reflect > info > typed**

# Module: info::typed

## Contents

**Traits**

- [`DynamicTyped`](#dynamictyped) - Dynamic dispatch for [`Typed`].
- [`Typed`](#typed) - A static accessor to compile-time type information.

---

## bevy_reflect::info::typed::DynamicTyped

*Trait*

Dynamic dispatch for [`Typed`].

Since this is a supertrait of [`Reflect`] its methods can be called on a `dyn Reflect`.

[`Reflect`]: crate::Reflect

**Methods:**

- `reflect_type_info`: See [`Typed::type_info`].



## bevy_reflect::info::typed::Typed

*Trait*

A static accessor to compile-time type information.

This trait is automatically implemented by the [`#[derive(Reflect)]`](derive@crate::Reflect) macro
and allows type information to be processed without an instance of that type.

If you need to use this trait as a generic bound along with other reflection traits,
for your convenience, consider using [`Reflectable`] instead.

# Implementing

While it is recommended to leave implementing this trait to the `#[derive(Reflect)]` macro,
it is possible to implement this trait manually. If a manual implementation is needed,
you _must_ ensure that the information you provide is correct, otherwise various systems that
rely on this trait may fail in unexpected ways.

Implementors may have difficulty in generating a reference to [`TypeInfo`] with a static
lifetime. Luckily, this crate comes with some [utility] structs, to make generating these
statics much simpler.

# Example

```
# use core::any::Any;
# use bevy_reflect::{DynamicTypePath, NamedField, PartialReflect, Reflect, ReflectMut, ReflectOwned, ReflectRef, structs::StructInfo, TypeInfo, TypePath, OpaqueInfo, ApplyError};
# use bevy_reflect::utility::NonGenericTypeInfoCell;
use bevy_reflect::Typed;

struct MyStruct {
  foo: usize,
  bar: (f32, f32)
}

impl Typed for MyStruct {
  fn type_info() -> &'static TypeInfo {
    static CELL: NonGenericTypeInfoCell = NonGenericTypeInfoCell::new();
    CELL.get_or_set(|| {
      let fields = [
        NamedField::new::<usize >("foo"),
        NamedField::new::<(f32, f32) >("bar"),
      ];
      let info = StructInfo::new::<Self>(&fields);
      TypeInfo::Struct(info)
    })
  }
}

# impl TypePath for MyStruct {
#     fn type_path() -> &'static str { todo!() }
#     fn short_type_path() -> &'static str { todo!() }
# }
# impl PartialReflect for MyStruct {
#     fn get_represented_type_info(&self) -> Option<&'static TypeInfo> { todo!() }
#     fn into_partial_reflect(self: Box<Self>) -> Box<dyn PartialReflect> { todo!() }
#     fn as_partial_reflect(&self) -> &dyn PartialReflect { todo!() }
#     fn as_partial_reflect_mut(&mut self) -> &mut dyn PartialReflect { todo!() }
#     fn try_into_reflect(self: Box<Self>) -> Result<Box<dyn Reflect>, Box<dyn PartialReflect>> { todo!() }
#     fn try_as_reflect(&self) -> Option<&dyn Reflect> { todo!() }
#     fn try_as_reflect_mut(&mut self) -> Option<&mut dyn Reflect> { todo!() }
#     fn try_apply(&mut self, value: &dyn PartialReflect) -> Result<(), ApplyError> { todo!() }
#     fn reflect_ref(&self) -> ReflectRef<'_> { todo!() }
#     fn reflect_mut(&mut self) -> ReflectMut<'_> { todo!() }
#     fn reflect_owned(self: Box<Self>) -> ReflectOwned { todo!() }
# }
# impl Reflect for MyStruct {
#     fn into_any(self: Box<Self>) -> Box<dyn Any> { todo!() }
#     fn as_any(&self) -> &dyn Any { todo!() }
#     fn as_any_mut(&mut self) -> &mut dyn Any { todo!() }
#     fn into_reflect(self: Box<Self>) -> Box<dyn Reflect> { todo!() }
#     fn as_reflect(&self) -> &dyn Reflect { todo!() }
#     fn as_reflect_mut(&mut self) -> &mut dyn Reflect { todo!() }
#     fn set(&mut self, value: Box<dyn Reflect>) -> Result<(), Box<dyn Reflect>> { todo!() }
# }
```

[`Reflectable`]: crate::Reflectable
[utility]: crate::utility

**Methods:**

- `type_info`: Returns the compile-time [info] for the underlying type.



