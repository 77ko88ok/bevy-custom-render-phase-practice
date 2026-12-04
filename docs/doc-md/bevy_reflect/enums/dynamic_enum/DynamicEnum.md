**bevy_reflect > enums > dynamic_enum > DynamicEnum**

# Module: enums::dynamic_enum::DynamicEnum

## Contents

**Functions**

- [`from`](#from) - Create a [`DynamicEnum`] from an existing one.
- [`from_ref`](#from_ref) - Create a [`DynamicEnum`] from an existing one.
- [`set_variant`](#set_variant) - Set the current enum variant represented by this struct.
- [`set_variant_with_index`](#set_variant_with_index) - Set the current enum variant represented by this struct along with its variant index.
- [`try_from`](#try_from) - Create a [`DynamicEnum`] from an existing one.
- [`try_from_ref`](#try_from_ref) - Create a [`DynamicEnum`] from an existing one.

---

## bevy_reflect::enums::dynamic_enum::DynamicEnum::from

*Function*

Create a [`DynamicEnum`] from an existing one.

This is functionally the same as [`DynamicEnum::from_ref`] except it takes an owned value.

```rust
fn from<TEnum>(value: TEnum) -> Self
```



## bevy_reflect::enums::dynamic_enum::DynamicEnum::from_ref

*Function*

Create a [`DynamicEnum`] from an existing one.

This is functionally the same as [`DynamicEnum::from`] except it takes a reference.

```rust
fn from_ref<TEnum>(value: &TEnum) -> Self
```



## bevy_reflect::enums::dynamic_enum::DynamicEnum::set_variant

*Function*

Set the current enum variant represented by this struct.

```rust
fn set_variant<I, V>(self: & mut Self, name: I, variant: V)
```



## bevy_reflect::enums::dynamic_enum::DynamicEnum::set_variant_with_index

*Function*

Set the current enum variant represented by this struct along with its variant index.

```rust
fn set_variant_with_index<I, V>(self: & mut Self, variant_index: usize, variant_name: I, variant: V)
```



## bevy_reflect::enums::dynamic_enum::DynamicEnum::try_from

*Function*

Create a [`DynamicEnum`] from an existing one.

This is functionally the same as [`DynamicEnum::try_from_ref`] except it takes an owned value.

Returns an error if any field of the active variant cannot be converted via
[`PartialReflect::to_dynamic`].

```rust
fn try_from<TEnum>(value: TEnum) -> Result<Self, ReflectCloneError>
```



## bevy_reflect::enums::dynamic_enum::DynamicEnum::try_from_ref

*Function*

Create a [`DynamicEnum`] from an existing one.

This is functionally the same as [`DynamicEnum::try_from`] except it takes a reference.

Returns an error if any field of the active variant cannot be converted via
[`PartialReflect::to_dynamic`].

```rust
fn try_from_ref<TEnum>(value: &TEnum) -> Result<Self, ReflectCloneError>
```



