**bevy_transform > commands**

# Module: commands

## Contents

**Traits**

- [`BuildChildrenTransformExt`](#buildchildrentransformext) - Collection of methods similar to the built-in parenting methods on [`EntityWorldMut`] and [`EntityCommands`], but preserving each

---

## bevy_transform::commands::BuildChildrenTransformExt

*Trait*

Collection of methods similar to the built-in parenting methods on [`EntityWorldMut`] and [`EntityCommands`], but preserving each
entity's [`GlobalTransform`].

**Methods:**

- `set_parent_in_place`: Change this entity's parent while preserving this entity's [`GlobalTransform`]
- `remove_parent_in_place`: Make this entity parentless while preserving this entity's [`GlobalTransform`]



