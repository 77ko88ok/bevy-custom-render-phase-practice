**bevy_ecs > template**

# Module: template

## Contents

**Structs**

- [`FnTemplate`](#fntemplate) - A [`Template`] driven by a function that returns an output. This is used to create "free floating" templates without
- [`InnerSceneEntityReference`](#innersceneentityreference) - The inner struct actually storing the unique index
- [`SceneEntityReference`](#sceneentityreference) - A unique reference for a named entity in a scene.
- [`SceneEntityReferences`](#sceneentityreferences) - Struct to store a mapping from [`SceneEntityReference`] to [`Entity`]
- [`TemplateContext`](#templatecontext) - The context used to apply the current [`Template`]. This contains a reference to the entity that the template is being
- [`TemplateTuple`](#templatetuple) - A wrapper over a tuple of [`Template`] implementations, which also implements [`Template`]. This exists because [`Template`] cannot
- [`VecTemplate`](#vectemplate) - A [`Template`] for [`Vec`].

**Enums**

- [`EntityTemplate`](#entitytemplate) - A [`Template`] reference to an [`Entity`].
- [`OptionTemplate`](#optiontemplate) - A [`Template`] for [`Option`].

**Functions**

- [`template`](#template) - Returns a "free floating" template for a given `func`. This prevents the need to define a custom type for one-off templates.

**Traits**

- [`BuiltInTemplate`](#builtintemplate) - Roughly equivalent to [`FromTemplate`], but does not have a blanket implementation for [`Default`] + [`Clone`] types.
- [`FromTemplate`](#fromtemplate) - [`FromTemplate`] is implemented for types that can be produced by a specific, canonical [`Template`]. This creates a way to correlate to the [`Template`] using the
- [`SpecializeFromTemplate`](#specializefromtemplate) - This is used to help improve error messages related to [`FromTemplate`] specialization. Developers should generally just ignore
- [`Template`](#template) - A [`Template`] is something that, given a spawn context (target [`Entity`], [`World`], etc), can produce a [`Template::Output`].

---

## bevy_ecs::template::BuiltInTemplate

*Trait*

Roughly equivalent to [`FromTemplate`], but does not have a blanket implementation for [`Default`] + [`Clone`] types.
This is generally used for common generic collection types like [`Option`] and [`Vec`], which have [`Default`] + [`Clone`] impls and
therefore also pick up the [`FromTemplate`] behavior. This is fine when the `T` in [`Option<T>`] is not "templated"
(ex: does not have an explicit [`FromTemplate`] derive). But if `T` is "templated", such as [`Option<Handle<T>>`], then it would require
a manual `#[template(OptionTemplate<HandleTemplate<T>>)]` field annotation. This isn't fun to type out.

[`BuiltInTemplate`] enables equivalent "template type inference", by annotating a field with a type that implements [`BuiltInTemplate`] with
`#[template(built_in)]`.

**Methods:**

- `Template`: The template to consider the "built in" template for this type.



## bevy_ecs::template::EntityTemplate

*Enum*

A [`Template`] reference to an [`Entity`].

This is only valid during scene spawning and should **never** be used as a [`Component`](bevy_ecs::prelude::Component) field.

**Variants:**
- `Entity(crate::entity::Entity)` - A reference to a specific [`Entity`]
- `SceneEntityReference(SceneEntityReference)` - A reference to an entity via a unique reference
- `None` - An entity has not been specified. Building a template with this variant will result in an error.

**Methods:**

- `fn from_reference(invocation: (&'static str, usize, usize), name_id: usize, runtime: u64) -> Self` - Create a [`EntityTemplate::SceneEntityReference`] from the data needed for [`SceneEntityReference`]

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(entity: Entity) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`



## bevy_ecs::template::FnTemplate

*Struct*

A [`Template`] driven by a function that returns an output. This is used to create "free floating" templates without
defining a new type. See [`template`] for usage.

**Generic Parameters:**
- F
- O

**Tuple Struct**: `(F)`

**Trait Implementations:**

- **Template**
  - `fn build_template(self: &Self, context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`



## bevy_ecs::template::FromTemplate

*Trait*

[`FromTemplate`] is implemented for types that can be produced by a specific, canonical [`Template`]. This creates a way to correlate to the [`Template`] using the
desired template output type. This is used by Bevy's scene system.

Both [`FromTemplate`] and [`Template`] are blanket implemented for types that implement [`Default`] and [`Clone`], meaning most types you would want to use
_already have templates_.

It is best to think of [`FromTemplate`] as an alternative to [`Default`] for types that require world/spawn context to instantiate. Note that because of the blanket
impl, you cannot implement [`FromTemplate`], [`Default`], and [`Clone`] together on the same type, as it would result in two conflicting [`FromTemplate`] impls.
This is also why [`Template`] has its own [`Template::clone_template`] method (to avoid using the [`Clone`] impl, which would pull in the auto-impl).

You can _and should_ prefer deriving [`Default`] and [`Clone`] instead of an explicit [`FromTemplate`] impl, unless your type uses something that requires (or uses)
a [`Template`]. Handles in an asset system or [`Entity`] are examples of "templated" types. If you want your type to support templates of them, you probably want
to derive [`FromTemplate`].

[`FromTemplate`] can be derived for types whose fields _also_ implement [`FromTemplate`]:
```
# use bevy_ecs::prelude::*;
# #[derive(Default, Clone)]
# struct Handle<T>(core::marker::PhantomData<T>);
# #[derive(Default, Clone)]
# struct Image;
#[derive(FromTemplate)]
struct Player {
    image: Handle<Image>
}
```

Deriving [`FromTemplate`] will generate a [`Template`] type for the deriving type. The example above would generate a `PlayerTemplate` like this:
```
# use bevy_ecs::{prelude::*, template::TemplateContext};
# #[derive(FromTemplate)]
# struct Handle<T: core::marker::Unpin>(core::marker::PhantomData<T>);
# #[derive(Default, Clone)]
# struct Image;
struct Player {
    image: Handle<Image>
}

impl FromTemplate for Player {
    type Template = PlayerTemplate;
}

struct PlayerTemplate {
    image: HandleTemplate<Image>,
}

impl Template for PlayerTemplate {
    type Output = Player;
    fn build_template(&self, context: &mut TemplateContext) -> Result<Self::Output> {
        Ok(Player {
            image: self.image.build_template(context)?,
        })
    }

    fn clone_template(&self) -> Self {
        PlayerTemplate {
            image: self.image.clone_template(),
        }
    }
}
```

[`FromTemplate`] derives can specify custom templates to use instead of a canonical [`FromTemplate`]:
```
# use bevy_ecs::{prelude::*, template::TemplateContext};
# struct Image;
#[derive(FromTemplate)]
struct Counter {
    #[template(Always10)]
    count: usize
}

#[derive(Default)]
struct Always10;

impl Template for Always10 {
    type Output = usize;

    fn build_template(&self, context: &mut TemplateContext) -> Result<Self::Output> {
        Ok(10)
    }

    fn clone_template(&self) -> Self {
        Always10
    }
}
```

[`FromTemplate`] is automatically implemented for anything that is [`Default`] and [`Clone`]. "Built in" collection types like
[`Option`] and [`Vec`] pick up this "blanket" implementation, which is generally a good thing because it means these collection
types work with [`FromTemplate`] derives by default. However if the items in the collection have a custom [`FromTemplate`] impl
(ex: a manual implementation like `Handle<T>` for assets or an explicit [`FromTemplate`] derive), then relying on a [`Default`] /
[`Clone`] implementation doesn't work, as that won't run the template logic!

Therefore, cases like [`Option<Handle<T>>`] need something other than [`FromTemplate`] to determine the type. One option is to specify
the template manually:

```
# use bevy_ecs::{prelude::*, template::{TemplateContext, OptionTemplate}};
# use core::marker::PhantomData;
# struct Handle<T>(PhantomData<T>);
# struct HandleTemplate<T>(PhantomData<T>);
# struct Image;
# impl<T> FromTemplate for Handle<T> {
#     type Template = HandleTemplate<T>;
# }
# impl<T> Template for HandleTemplate<T> {
#    type Output = Handle<T>;
#    fn build_template(&self, context: &mut TemplateContext) -> Result<Self::Output> {
#        unimplemented!()
#    }
#    fn clone_template(&self) -> Self {
#        unimplemented!()
#    }
# }
#[derive(FromTemplate)]
struct Widget {
    #[template(OptionTemplate<HandleTemplate<Image>>)]
    image: Option<Handle<Image>>
}
```

However that is a bit of a mouthful! This is where [`BuiltInTemplate`] comes in. It fills the same role
as [`FromTemplate`], but has no blanket implementation for [`Default`] and [`Clone`], meaning we can have
custom implementations for types like [`Option`] and [`Vec`].

If you are deriving [`FromTemplate`] and you have a "built in" type like [`Option<Handle<T>>`] which has custom template logic,
annotate it with the `template(built_in)` attribute to use [`BuiltInTemplate`] instead of [`FromTemplate`]:

```
# use bevy_ecs::{prelude::*, template::TemplateContext};
# use core::marker::PhantomData;
# struct Handle<T>(PhantomData<T>);
# struct HandleTemplate<T>(PhantomData<T>);
# struct Image;
# impl<T> FromTemplate for Handle<T> {
#     type Template = HandleTemplate<T>;
# }
# impl<T> Template for HandleTemplate<T> {
#    type Output = Handle<T>;
#    fn build_template(&self, context: &mut TemplateContext) -> Result<Self::Output> {
#        unimplemented!()
#    }
#    fn clone_template(&self) -> Self {
#        unimplemented!()
#    }
# }
#[derive(FromTemplate)]
struct Widget {
    #[template(built_in)]
    image: Option<Handle<Image>>
}
```

**Methods:**

- `Template`: The [`Template`] for this type.



## bevy_ecs::template::InnerSceneEntityReference

*Struct*

The inner struct actually storing the unique index

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::template::OptionTemplate

*Enum*

A [`Template`] for [`Option`].

**Generic Parameters:**
- T

**Variants:**
- `Some(T)` - Template of [`Option::Some`].
- `None` - Template of [`Option::None`].

**Trait Implementations:**

- **From**
  - `fn from(value: Option<T>) -> Self`
- **From**
  - `fn from(value: T) -> Self`
- **Default**
  - `fn default() -> Self`
- **Template**
  - `fn build_template(self: &Self, context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`



## bevy_ecs::template::SceneEntityReference

*Struct*

A unique reference for a named entity in a scene.
Usually used by `bevy_scene` in generated code

Hashed here should allow implementing compile-time hashing in the future

The uniqueness of this is ensured by the following factors:
- macro invocation location: filename, line and column
- the `name_id` should uniquely identify a name in the individual macros scope
- runtime, per-scope counter for each runtime call (usually from a static `AtomicU64`)

**Tuple Struct**: `()`

**Methods:**

- `fn new((file, line, column): (&'static str, usize, usize), name_id: usize, runtime: u64) -> Self` - Create a new [`SceneEntityReference`] from the invocation location, runtime time, and a local (per-macro) counter for names

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Equivalent**
  - `fn equivalent(self: &Self, key: &Hashed<InnerSceneEntityReference>) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::template::SceneEntityReferences

*Struct*

Struct to store a mapping from [`SceneEntityReference`] to [`Entity`]
which are used for resolving `#Name` entity references in bsn! macros

**Tuple Struct**: `()`

**Methods:**

- `fn get(self: & mut Self, reference: SceneEntityReference, world: & mut World) -> Entity` - Get the [`Entity`] associated with this [`SceneEntityReference`]
- `fn set(self: & mut Self, reference: SceneEntityReference, entity: Entity)` - Set the [`Entity`] associated with a [`SceneEntityReference`]

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::template::SpecializeFromTemplate

*Trait*

This is used to help improve error messages related to [`FromTemplate`] specialization. Developers should generally just ignore
this trait and read the error message when they encounter it.



## bevy_ecs::template::Template

*Trait*

A [`Template`] is something that, given a spawn context (target [`Entity`], [`World`], etc), can produce a [`Template::Output`].

[`Template`] is the cornerstone of scene systems. It enables define types (and hierarchies) that require no [`World`] or [`Entity`] context to define,
but can _use_ that context to produce the final runtime state. A [`Template`] is notably:
* **Repeatable**: Building a [`Template`] does not consume it. This enables reusing "baked" scenes / avoids rebuilding scenes each time we want to spawn one.
* **Clone-able**: Templates can be duplicated via [`Template::clone_template`], enabling scenes to be duplicated, supporting copy-on-write behaviors, etc.
* **(Often) Serializable**: Templates are intended to be easily serialized and deserialized, as they are typically composed of raw data.

Asset handles and [`Entity`] are two commonly [`Template`]-ed types. Asset handles are often "loaded" from an "asset path". The "asset path" would be the [`Template`].
Likewise [`Entity`] on its own has no reasonable default. A type with an [`Entity`] reference could use an "entity path" template to point to a specific entity, relative
to the current spawn context.

See [`FromTemplate`], which defines the canonical [`Template`] for a type. This can be derived, which will generate a [`Template`] for the deriving type.

**Methods:**

- `Output`: The type of value produced by this [`Template`].
- `build_template`: Uses this template and the given `entity` context to produce a [`Template::Output`].
- `clone_template`: Clones this template. See [`Clone`].



## bevy_ecs::template::TemplateContext

*Struct*

The context used to apply the current [`Template`]. This contains a reference to the entity that the template is being
applied to (via an [`EntityWorldMut`]).

**Generic Parameters:**
- 'a
- 'w

**Fields:**
- `entity: &'a  mut crate::EntityWorldMut<'w>` - The current entity the template is being applied to
- `entity_references: &'a  mut SceneEntityReferences` - A mapping of [`SceneEntityReference`] to [`Entity`] used for resolving `#Name` entity references

**Methods:**

- `fn new(entity: &'a  mut EntityWorldMut<'w>, entity_references: &'a  mut SceneEntityReferences) -> Self` - Creates a new [`TemplateContext`].
- `fn get_entity(self: & mut Self, reference: SceneEntityReference) -> Entity` - Get the entity associated with the [`SceneEntityReference`], spawning a new one
- `fn resource<R>(self: &Self) -> &R` - Retrieves a reference to the given resource `R`.
- `fn resource_mut<R>(self: & mut Self) -> Mut<R>` - Retrieves a mutable reference to the given resource `R`.
- `fn resource_entity<R>(self: &Self) -> Option<Entity>` - Retrieves the entity associated with the given resource `R`, if it exists.



## bevy_ecs::template::TemplateTuple

*Struct*

A wrapper over a tuple of [`Template`] implementations, which also implements [`Template`]. This exists because [`Template`] cannot
be directly implemented for tuples of [`Template`] implementations.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Template**
  - `fn build_template(self: &Self, _context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`



## bevy_ecs::template::VecTemplate

*Struct*

A [`Template`] for [`Vec`].

**Generic Parameters:**
- T

**Tuple Struct**: `(alloc::vec::Vec<T>)`

**Trait Implementations:**

- **Template**
  - `fn build_template(self: &Self, context: & mut TemplateContext) -> Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::template::template

*Function*

Returns a "free floating" template for a given `func`. This prevents the need to define a custom type for one-off templates.

```rust
fn template<F, O>(func: F) -> FnTemplate<F, O>
```



