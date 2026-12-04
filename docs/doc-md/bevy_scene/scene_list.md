**bevy_scene > scene_list**

# Module: scene_list

## Contents

**Structs**

- [`EntityScene`](#entityscene) - Corresponds to a single member of a [`SceneList`] (an [`Entity`] with an `S` [`Scene`]).

**Traits**

- [`SceneList`](#scenelist) - This behaves like a list of [`Scene`], where each entry in the list is a new entity (see [`Scene`] for more details).
- [`SceneListBox`](#scenelistbox) - Boxed version of [`SceneList`], which enables implementing [`SceneList`] for [`Box<dyn SceneList>`].

---

## bevy_scene::scene_list::EntityScene

*Struct*

Corresponds to a single member of a [`SceneList`] (an [`Entity`] with an `S` [`Scene`]).

[`Entity`]: bevy_ecs::entity::Entity

**Generic Parameters:**
- S

**Tuple Struct**: `(S)`

**Trait Implementations:**

- **SceneList**
  - `fn resolve_list(self: Self, context: & mut ResolveContext, scenes: & mut Vec<ResolvedScene>) -> Result<(), ResolveSceneError>`
  - `fn register_dependencies(self: &Self, dependencies: & mut SceneDependencies)`



## bevy_scene::scene_list::SceneList

*Trait*

This behaves like a list of [`Scene`], where each entry in the list is a new entity (see [`Scene`] for more details).

[`Scene`] is to [`Entity`] as [`SceneList`] is to [`Vec<Entity>`].

[`Entity`]: bevy_ecs::entity::Entity

**Methods:**

- `resolve_list`: This will apply the changes described in this [`SceneList`] to the given [`Vec<ResolvedScene>`]. This should not be called until all of
- `register_dependencies`: [`SceneList`] can have [`Asset`] dependencies, which _must_ be loaded before calling [`SceneList::resolve_list`] or it might return a



## bevy_scene::scene_list::SceneListBox

*Trait*

Boxed version of [`SceneList`], which enables implementing [`SceneList`] for [`Box<dyn SceneList>`].
Most developers do not need to think about or use this trait.

Related: [`SceneBox`].

## Why does this exist?

[`SceneList::resolve_list`] consumes `self`, which by default is not something that
[`Box<dyn SceneList>`] can do in Rust, as `dyn Scene` is "unsized". The "way out" is to have
every [`Scene`] type _also_ know how to resolve itself for `self: Box<Self>`. [`SceneListBox`]
has a blanket impl for `SceneList + Sized` (which can just rely on the [`SceneList`] impl).
Then [`Box<dyn SceneList>`] has a manual [`SceneListBox`] impl that relies on the _stored_
[`SceneListBox::resolve_list_box`] impl.

[`SceneBox`]: crate::SceneBox

**Methods:**

- `resolve_list_box`: See [`SceneList::resolve_list`].
- `register_dependencies_box`: See [`SceneList::register_dependencies`].



