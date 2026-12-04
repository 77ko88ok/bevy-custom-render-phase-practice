**bevy_input > axis > Axis**

# Module: axis::Axis

## Contents

**Functions**

- [`get`](#get) - Returns the position data of the provided `input_device`.
- [`get_unclamped`](#get_unclamped) - Returns the unclamped position data of the provided `input_device`.
- [`set`](#set) - Sets the position data of the `input_device` to `position_data`.

---

## bevy_input::axis::Axis::get

*Function*

Returns the position data of the provided `input_device`.

This will be clamped between [`Axis::MIN`] and [`Axis::MAX`] inclusive.

```rust
fn get<impl Into<T>>(self: &Self, input_device: impl Trait) -> Option<f32>
```



## bevy_input::axis::Axis::get_unclamped

*Function*

Returns the unclamped position data of the provided `input_device`.

This value may be outside the [`Axis::MIN`] and [`Axis::MAX`] range.

Use for things like camera zoom, where you want devices like mouse wheels to be able to
exceed the normal range. If being able to move faster on one input device
than another would give an unfair advantage, you should likely use [`Axis::get`] instead.

```rust
fn get_unclamped<impl Into<T>>(self: &Self, input_device: impl Trait) -> Option<f32>
```



## bevy_input::axis::Axis::set

*Function*

Sets the position data of the `input_device` to `position_data`.

If the `input_device`:
- was present before, the position data is updated, and the old value is returned.
- wasn't present before, `None` is returned.

```rust
fn set<impl Into<T>>(self: & mut Self, input_device: impl Trait, position_data: f32) -> Option<f32>
```



