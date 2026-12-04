**bevy_ecs > bundle > writer > BundleScratch**

# Module: bundle::writer::BundleScratch

## Contents

**Functions**

- [`manual_drop`](#manual_drop) - This will drop all components currently stored in the scratch space. This is generally used to

---

## bevy_ecs::bundle::writer::BundleScratch::manual_drop

*Function*

This will drop all components currently stored in the scratch space. This is generally used to
ensure drops occur in error scenarios.

# Safety
`components` must be from the same world as the components that were pushed to this writer.

```rust
fn manual_drop(self: & mut Self, components: &Components)
```



