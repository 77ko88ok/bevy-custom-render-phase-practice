**tracing_core > metadata > LevelFilter**

# Module: metadata::LevelFilter

## Contents

**Functions**

- [`current`](#current) - Returns a `LevelFilter` that matches the most verbose [`Level`] that any

---

## tracing_core::metadata::LevelFilter::current

*Function*

Returns a `LevelFilter` that matches the most verbose [`Level`] that any
currently active [`Subscriber`] will enable.

User code should treat this as a *hint*. If a given span or event has a
level *higher* than the returned `LevelFilter`, it will not be enabled.
However, if the level is less than or equal to this value, the span or
event is *not* guaranteed to be enabled; the subscriber will still
filter each callsite individually.

Therefore, comparing a given span or event's level to the returned
`LevelFilter` **can** be used for determining if something is
*disabled*, but **should not** be used for determining if something is
*enabled*.

[`Level`]: super::Level
[`Subscriber`]: super::Subscriber

```rust
fn current() -> Self
```



