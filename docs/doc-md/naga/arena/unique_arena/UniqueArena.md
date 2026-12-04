**naga > arena > unique_arena > UniqueArena**

# Module: arena::unique_arena::UniqueArena

## Contents

**Functions**

- [`get_span`](#get_span) - Return the span associated with `handle`.

---

## naga::arena::unique_arena::UniqueArena::get_span

*Function*

Return the span associated with `handle`.

If a value has been inserted multiple times, the span returned is the
one provided with the first insertion.

```rust
fn get_span(self: &Self, handle: Handle<T>) -> Span
```



