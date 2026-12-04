**tracing_core > subscriber > Interest**

# Module: subscriber::Interest

## Contents

**Functions**

- [`always`](#always) - Returns an `Interest` indicating the subscriber is always interested in
- [`never`](#never) - Returns an `Interest` indicating that the subscriber is never interested
- [`sometimes`](#sometimes) - Returns an `Interest` indicating the subscriber is sometimes interested

---

## tracing_core::subscriber::Interest::always

*Function*

Returns an `Interest` indicating the subscriber is always interested in
being notified about a callsite.

If any subscriber expresses that it is `always()` interested in a given
callsite, then the callsite will always be enabled.

```rust
fn always() -> Self
```



## tracing_core::subscriber::Interest::never

*Function*

Returns an `Interest` indicating that the subscriber is never interested
in being notified about a callsite.

If all active subscribers are `never()` interested in a callsite, it will
be completely disabled unless a new subscriber becomes active.

```rust
fn never() -> Self
```



## tracing_core::subscriber::Interest::sometimes

*Function*

Returns an `Interest` indicating the subscriber is sometimes interested
in being notified about a callsite.

If all active subscribers are `sometimes` or `never` interested in a
callsite, the currently active subscriber will be asked to filter that
callsite every time it creates a span. This will be the case until a new
subscriber expresses that it is `always` interested in the callsite.

```rust
fn sometimes() -> Self
```



