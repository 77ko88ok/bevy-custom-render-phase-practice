**swash > scale > ScalerBuilder**

# Module: scale::ScalerBuilder

## Contents

**Functions**

- [`normalized_coords`](#normalized_coords) - Specifies the variation settings in terms of normalized coordinates. This will replace
- [`variations`](#variations) - Adds variation settings to the scaler.

---

## swash::scale::ScalerBuilder::normalized_coords

*Function*

Specifies the variation settings in terms of normalized coordinates. This will replace
any previous variation settings.

```rust
fn normalized_coords<I>(self: Self, coords: I) -> Self
```



## swash::scale::ScalerBuilder::variations

*Function*

Adds variation settings to the scaler.

```rust
fn variations<I>(self: Self, settings: I) -> Self
```



