**bevy_ecs > query > access > FilteredAccess**

# Module: query::access::FilteredAccess

## Contents

**Functions**

- [`filter_sets`](#filter_sets) - The list of filters, expressed in disjunctive normal form.

---

## bevy_ecs::query::access::FilteredAccess::filter_sets

*Function*

The list of filters, expressed in disjunctive normal form.

This [`FilteredAccess`] will match an entity if
*any* of the [`AccessFilters`] matches the entity.

```rust
fn filter_sets(self: &Self) -> &[AccessFilters]
```



