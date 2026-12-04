**bevy_reflect > convert**

# Module: convert

## Contents

**Structs**

- [`ReflectConvert`](#reflectconvert) - Provides a mechanism for converting values of one type to another.

---

## bevy_reflect::convert::ReflectConvert

*Struct*

Provides a mechanism for converting values of one type to another.

This [`crate::type_data::TypeData`] is associated with the type to be
converted *into*, not the type to be converted *from*. To convert a value,
use code like the following:

```rust
# use bevy_reflect::{convert::ReflectConvert, GetTypeRegistration, TypeRegistry};
# use std::any::TypeId;
#
# let mut registry = TypeRegistry::default();
# registry.add_registration(i32::get_type_registration());
# registry.add_registration(String::get_type_registration());
# registry.register_type_conversion(|x: i32| Ok(x.to_string()));

let reflect_convert = registry
    .get_type_data::<ReflectConvert>(TypeId::of::<String>())
    .unwrap();
let converted: String = *reflect_convert
    .try_convert_from(Box::new(12345i32))
    .unwrap()
    .downcast::<String>()
    .unwrap();
```

**Methods:**

- `fn try_convert_from(self: &Self, input: Box<dyn Reflect>) -> Result<Box<dyn Reflect>, Box<dyn Reflect>>` - Attempts to construct an instance of this type from the provided
- `fn register_type_conversion<T, U, F>(self: & mut Self, function: F)` - Adds a conversion function from the type `T` to this type.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



