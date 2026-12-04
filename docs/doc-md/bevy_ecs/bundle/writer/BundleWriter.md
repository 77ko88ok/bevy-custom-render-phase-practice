**bevy_ecs > bundle > writer > BundleWriter**

# Module: bundle::writer::BundleWriter

## Contents

**Functions**

- [`push_component`](#push_component) - Pushes the given component to the back of the current bundle scratch space. It will register
- [`push_component_by_id`](#push_component_by_id) - Pushes the given component ptr to the back of the current bundle scratch space.
- [`write`](#write) - Writes the current contents of the bundle to the given `entity` and clears the scratch space.
- [`write_with_relationship_hook_insert_mode`](#write_with_relationship_hook_insert_mode) - Writes the current contents of the bundle to the given `entity` and clears the scratch space.

---

## bevy_ecs::bundle::writer::BundleWriter::push_component

*Function*

Pushes the given component to the back of the current bundle scratch space. It will register
the component in `components` if it does not already exist.

# Safety

`components` must be from the same world that all previous [`Self::push_component`] or [`Self::push_component_by_id`] calls were called with,
and the _next_ [`Self::write`] or [`Self::write_with_relationship_hook_insert_mode`] call.

```rust
fn push_component<C>(self: & mut Self, components: & mut ComponentsRegistrator, component: C)
```



## bevy_ecs::bundle::writer::BundleWriter::push_component_by_id

*Function*

Pushes the given component ptr to the back of the current bundle scratch space.

# Safety

`components` must be from the same world that all previous [`Self::push_component`] or [`Self::push_component_by_id`] calls were called with,
and the _next_ [`Self::write`] or [`Self::write_with_relationship_hook_insert_mode`] call. `component` must point to a [`Component`] value that matches `id`.
`layout` must correspond to the layout of the [`Component`] type.

```rust
fn push_component_by_id(self: & mut Self, id: ComponentId, component: OwningPtr, layout: Layout)
```



## bevy_ecs::bundle::writer::BundleWriter::write

*Function*

Writes the current contents of the bundle to the given `entity` and clears the scratch space.

Runs with [`RelationshipHookMode::Run`] by default.
Use [`write_with_relationship_hook_insert_mode`](Self::write_with_relationship_hook_insert_mode) if you need more flexibility.

# Safety

`entity` must be from the same world that all [`Self::push_component`] or [`Self::push_component_by_id`] calls since the last
[`Self::write`] or [`Self::write_with_relationship_hook_insert_mode`] were called with.

```rust
fn write(self: Self, entity: & mut EntityWorldMut)
```



## bevy_ecs::bundle::writer::BundleWriter::write_with_relationship_hook_insert_mode

*Function*

Writes the current contents of the bundle to the given `entity` and clears the scratch space.

Also accepts [`RelationshipHookMode`] as an argument. Prefer [`write`](Self::write) to this if
[`RelationshipHookMode::Run`] by default is enough.

# Safety

`entity` must be from the same world that all [`Self::push_component`] or [`Self::push_component_by_id`] calls since the last
 [`Self::write`] or [`Self::write_with_relationship_hook_insert_mode`] were called with.

```rust
fn write_with_relationship_hook_insert_mode(self: Self, entity: & mut EntityWorldMut, relationship_hook_insert_mode: RelationshipHookMode)
```



