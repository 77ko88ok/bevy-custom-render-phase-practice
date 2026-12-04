**icu_provider > response > DataResponse**

# Module: response::DataResponse

## Contents

**Functions**

- [`cast`](#cast) - Convert between two [`DynamicDataMarker`] types that are compatible with each other
- [`dynamic_cast`](#dynamic_cast) - Convert a [`DataResponse`] to one of the same type with runtime type checking.

---

## icu_provider::response::DataResponse::cast

*Function*

Convert between two [`DynamicDataMarker`] types that are compatible with each other
with compile-time type checking.

This happens if they both have the same [`DynamicDataMarker::DataStruct`] type.

Can be used to erase the marker of a data payload in cases where multiple markers correspond
to the same data struct.

For runtime dynamic casting, use [`DataResponse::dynamic_cast()`].

```rust
fn cast<M2>(self: Self) -> DataResponse<M2>
```



## icu_provider::response::DataResponse::dynamic_cast

*Function*

Convert a [`DataResponse`] to one of the same type with runtime type checking.

Primarily useful to convert from a generic to a concrete marker type.

If the `M2` type argument does not match the true marker type, a `DataError` is returned.

For compile-time static casting, use [`DataResponse::cast()`].

```rust
fn dynamic_cast<M2>(self: Self) -> Result<DataResponse<M2>, DataError>
```



