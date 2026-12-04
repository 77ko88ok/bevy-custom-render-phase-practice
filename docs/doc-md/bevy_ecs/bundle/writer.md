**bevy_ecs > bundle > writer**

# Module: bundle::writer

## Contents

**Structs**

- [`BundleScratch`](#bundlescratch) - Enables pushing components to internal scratch space (uses a bump allocator), which can then be
- [`BundleWriter`](#bundlewriter) - Enables pushing components to the internal [`BundleScratch`], which can then be

---

## bevy_ecs::bundle::writer::BundleScratch

*Struct*

Enables pushing components to internal scratch space (uses a bump allocator), which can then be
written as a dynamic bundle. The contents are cleared after each write and the allocated scratch
space is reused across writes.

Also see [`BundleWriter`].

**Methods:**

- `fn writer<'a>(self: &'a  mut Self) -> BundleWriter<'a>` - Creates a new [`BundleWriter`] using this scratch space. For safety / correctness, this will
- `fn is_empty(self: &Self) -> bool` - Returns true if there are currently no components stored in the scratch space.
- `fn manual_drop(self: & mut Self, components: &Components)` - This will drop all components currently stored in the scratch space. This is generally used to

**Traits:** Send

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::bundle::writer::BundleWriter

*Struct*

Enables pushing components to the internal [`BundleScratch`], which can then be
written as a dynamic bundle.

Components pushed to this writer should either be followed by a [`BundleWriter::write`] or a
[`BundleScratch::manual_drop`] to avoid leaking.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn push_component<C>(self: & mut Self, components: & mut ComponentsRegistrator, component: C)` - Pushes the given component to the back of the current bundle scratch space. It will register
- `fn push_component_by_id(self: & mut Self, id: ComponentId, component: OwningPtr, layout: Layout)` - Pushes the given component ptr to the back of the current bundle scratch space.
- `fn write(self: Self, entity: & mut EntityWorldMut)` - Writes the current contents of the bundle to the given `entity` and clears the scratch space.
- `fn write_with_relationship_hook_insert_mode(self: Self, entity: & mut EntityWorldMut, relationship_hook_insert_mode: RelationshipHookMode)` - Writes the current contents of the bundle to the given `entity` and clears the scratch space.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are currently no components.



