**bevy_ecs > component > clone**

# Module: component::clone

## Contents

**Enums**

- [`ComponentCloneBehavior`](#componentclonebehavior) - The clone behavior to use when cloning or moving a [`Component`].

**Functions**

- [`component_clone_ignore`](#component_clone_ignore) - Noop implementation of component clone handler function.
- [`component_clone_via_clone`](#component_clone_via_clone) - Component [clone handler function](ComponentCloneFn) implemented using the [`Clone`] trait.
- [`component_clone_via_reflect`](#component_clone_via_reflect) - Component [clone handler function](ComponentCloneFn) implemented using reflect.

**Type Aliases**

- [`ComponentCloneFn`](#componentclonefn) - Function type that can be used to clone a component of an entity.

---

## bevy_ecs::component::clone::ComponentCloneBehavior

*Enum*

The clone behavior to use when cloning or moving a [`Component`].

**Variants:**
- `Default` - Uses the default behavior (which is passed to [`ComponentCloneBehavior::resolve`])
- `Ignore` - Do not clone/move this component.
- `Custom(ComponentCloneFn)` - Uses a custom [`ComponentCloneFn`].

**Methods:**

- `fn clone<C>() -> Self` - Set clone handler based on `Clone` trait.
- `fn reflect() -> Self` - Set clone handler based on `Reflect` trait.
- `fn global_default_fn() -> ComponentCloneFn` - Returns the "global default"
- `fn resolve(self: &Self, default: ComponentCloneFn) -> ComponentCloneFn` - Resolves the [`ComponentCloneBehavior`] to a [`ComponentCloneFn`]. If [`ComponentCloneBehavior::Default`] is

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::component::clone::ComponentCloneFn

*Type Alias*: `fn(...)`

Function type that can be used to clone a component of an entity.



## bevy_ecs::component::clone::component_clone_ignore

*Function*

Noop implementation of component clone handler function.

See [`EntityClonerBuilder`](crate::entity::EntityClonerBuilder) for details.

```rust
fn component_clone_ignore(_source: &crate::entity::SourceComponent, _ctx: & mut crate::entity::ComponentCloneCtx)
```



## bevy_ecs::component::clone::component_clone_via_clone

*Function*

Component [clone handler function](ComponentCloneFn) implemented using the [`Clone`] trait.
Can be [set](Component::clone_behavior) as clone handler for the specific component it is implemented for.
It will panic if set as handler for any other component.


```rust
fn component_clone_via_clone<C>(source: &crate::entity::SourceComponent, ctx: & mut crate::entity::ComponentCloneCtx)
```



## bevy_ecs::component::clone::component_clone_via_reflect

*Function*

Component [clone handler function](ComponentCloneFn) implemented using reflect.
Can be [set](Component::clone_behavior) as clone handler for any registered component,
but only reflected components will be cloned.

To clone a component using this handler, the following must be true:
- World has [`AppTypeRegistry`](crate::reflect::AppTypeRegistry)
- Component has [`TypeId`](core::any::TypeId)
- Component is registered
- Component has [`ReflectFromPtr`](bevy_reflect::ReflectFromPtr) registered
- Component can be cloned via [`PartialReflect::reflect_clone`] _or_ has one of the following registered: [`ReflectFromReflect`](bevy_reflect::ReflectFromReflect),
  [`ReflectDefault`](bevy_reflect::std_traits::ReflectDefault), [`ReflectFromWorld`](crate::reflect::ReflectFromWorld)

If any of the conditions is not satisfied, the component will be skipped.

See [`EntityClonerBuilder`](crate::entity::EntityClonerBuilder) for details.

[`PartialReflect::reflect_clone`]: bevy_reflect::PartialReflect::reflect_clone

```rust
fn component_clone_via_reflect(source: &crate::entity::SourceComponent, ctx: & mut crate::entity::ComponentCloneCtx)
```



