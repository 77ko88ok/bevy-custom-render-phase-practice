**bevy_ecs > storage > table > Tables**

# Module: storage::table::Tables

## Contents

**Functions**

- [`get`](#get) - Fetches a [`Table`] by its [`TableId`].

---

## bevy_ecs::storage::table::Tables::get

*Function*

Fetches a [`Table`] by its [`TableId`].

Returns `None` if `id` is invalid.

```rust
fn get(self: &Self, id: TableId) -> Option<&Table>
```



