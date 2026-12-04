**bevy_picking > backend > HitData**

# Module: backend::HitData

## Contents

**Functions**

- [`extra_as`](#extra_as) - Returns any attached extra data as `T` if available.

---

## bevy_picking::backend::HitData::extra_as

*Function*

Returns any attached extra data as `T` if available.

This returns `None` if no extra data was attached, or if the hit stores a
different concrete extra data type.

```rust
fn extra_as<T>(self: &Self) -> Option<&T>
```



