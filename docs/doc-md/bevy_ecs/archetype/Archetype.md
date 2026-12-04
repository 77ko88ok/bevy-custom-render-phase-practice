**bevy_ecs > archetype > Archetype**

# Module: archetype::Archetype

## Contents

**Functions**

- [`entity_table_row`](#entity_table_row) - Fetches the row in the [`Table`] where the components for the entity at `index`
- [`table_id`](#table_id) - Fetches the archetype's [`Table`] ID.

---

## bevy_ecs::archetype::Archetype::entity_table_row

*Function*

Fetches the row in the [`Table`] where the components for the entity at `index`
is stored.

An entity's archetype row can be fetched from [`EntityLocation::archetype_row`], which
can be retrieved from [`Entities::get`].

# Panics
This function will panic if `index >= self.len()`.

[`Table`]: crate::storage::Table
[`EntityLocation::archetype_row`]: crate::entity::EntityLocation::archetype_row
[`Entities::get`]: crate::entity::Entities::get

```rust
fn entity_table_row(self: &Self, row: ArchetypeRow) -> TableRow
```



## bevy_ecs::archetype::Archetype::table_id

*Function*

Fetches the archetype's [`Table`] ID.

[`Table`]: crate::storage::Table

```rust
fn table_id(self: &Self) -> TableId
```



