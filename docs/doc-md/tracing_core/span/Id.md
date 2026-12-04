**tracing_core > span > Id**

# Module: span::Id

## Contents

**Functions**

- [`from_u64`](#from_u64) - Constructs a new span ID from the given `u64`.

---

## tracing_core::span::Id::from_u64

*Function*

Constructs a new span ID from the given `u64`.

<pre class="ignore" style="white-space:normal;font:inherit;">
    <strong>Note</strong>: Span IDs must be greater than zero.
</pre>

# Panics
- If the provided `u64` is 0.

```rust
fn from_u64(u: u64) -> Self
```



