**bevy_ecs > reflect > entity_commands**

# Module: reflect::entity_commands

## Contents

**Traits**

- [`ReflectCommandExt`](#reflectcommandext) - An extension trait for [`EntityCommands`] for reflection related functions

---

## bevy_ecs::reflect::entity_commands::ReflectCommandExt

*Trait*

An extension trait for [`EntityCommands`] for reflection related functions

**Methods:**

- `insert_reflect`: Adds the given boxed reflect component or bundle to the entity using the reflection data in
- `insert_reflect_with_registry`: Same as [`insert_reflect`](ReflectCommandExt::insert_reflect), but using the `T` resource as type registry instead of
- `remove_reflect`: Removes from the entity the component or bundle with the given type path registered in [`AppTypeRegistry`].
- `remove_reflect_with_registry`: Same as [`remove_reflect`](ReflectCommandExt::remove_reflect), but using the `T` resource as type registry instead of



