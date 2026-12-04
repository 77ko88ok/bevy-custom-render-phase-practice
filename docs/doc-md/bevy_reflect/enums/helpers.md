**bevy_reflect > enums > helpers**

# Module: enums::helpers

## Contents

**Functions**

- [`enum_debug`](#enum_debug) - The default debug formatter for [`Enum`] types.
- [`enum_hash`](#enum_hash) - Returns the `u64` hash of the given [enum](Enum).
- [`enum_partial_cmp`](#enum_partial_cmp) - Compares two [`Enum`] values (by variant) and returns their ordering.
- [`enum_partial_eq`](#enum_partial_eq) - Compares an [`Enum`] with a [`PartialReflect`] value.

---

## bevy_reflect::enums::helpers::enum_debug

*Function*

The default debug formatter for [`Enum`] types.

# Example
```
use bevy_reflect::Reflect;
#[derive(Reflect)]
enum MyEnum {
  A,
  B (usize),
  C {value: i32}
}

let my_enum: &dyn Reflect = &MyEnum::B(123);
println!("{:#?}", my_enum);

// Output:

// B (
//   123,
// )
```

```rust
fn enum_debug(dyn_enum: &dyn Enum, f: & mut core::fmt::Formatter) -> core::fmt::Result
```



## bevy_reflect::enums::helpers::enum_hash

*Function*

Returns the `u64` hash of the given [enum](Enum).

```rust
fn enum_hash(value: &dyn Enum) -> Option<u64>
```



## bevy_reflect::enums::helpers::enum_partial_cmp

*Function*

Compares two [`Enum`] values (by variant) and returns their ordering.

Returns [`None`] if the comparison couldn't be performed (e.g., kinds mismatch
or an element comparison returns `None`).

The ordering is same with `derive` macro. First order by variant index, then by fields.

```rust
fn enum_partial_cmp(a: &dyn Enum, b: &dyn PartialReflect) -> Option<::core::cmp::Ordering>
```



## bevy_reflect::enums::helpers::enum_partial_eq

*Function*

Compares an [`Enum`] with a [`PartialReflect`] value.

Returns true if and only if all of the following are true:
- `b` is an enum;
- `b` is the same variant as `a`;
- For each field in `a`, `b` contains a field with the same name and
  [`PartialReflect::reflect_partial_eq`] returns `Some(true)` for the two field
  values.

```rust
fn enum_partial_eq(a: &dyn Enum, b: &dyn PartialReflect) -> Option<bool>
```



