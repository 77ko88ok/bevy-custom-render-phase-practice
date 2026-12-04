**tracing_core > span > Current**

# Module: span::Current

## Contents

**Functions**

- [`id`](#id) - Borrows the `Id` of the current span, if one exists and is known.
- [`into_inner`](#into_inner) - Consumes `self` and returns the span `Id` and `Metadata` of the current
- [`metadata`](#metadata) - Borrows the `Metadata` of the current span, if one exists and is known.

---

## tracing_core::span::Current::id

*Function*

Borrows the `Id` of the current span, if one exists and is known.

```rust
fn id(self: &Self) -> Option<&Id>
```



## tracing_core::span::Current::into_inner

*Function*

Consumes `self` and returns the span `Id` and `Metadata` of the current
span, if one exists and is known.

```rust
fn into_inner(self: Self) -> Option<(Id, &'static Metadata<'static>)>
```



## tracing_core::span::Current::metadata

*Function*

Borrows the `Metadata` of the current span, if one exists and is known.

```rust
fn metadata(self: &Self) -> Option<&'static Metadata<'static>>
```



