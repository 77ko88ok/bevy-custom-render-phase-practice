**bevy_animation**

# Module: bevy_animation

## Contents

**Modules**

- [`animatable`](#animatable) - Traits and type for interpolating between values.
- [`animation_curves`](#animation_curves) - The [`AnimationCurve`] trait and adaptors that allow curves to implement it.
- [`gltf_curves`](#gltf_curves) - Concrete curve structures used to load glTF curves into the animation system.
- [`graph`](#graph) - The animation graph, which allows animations to be blended together.
- [`prelude`](#prelude) - The animation prelude.
- [`transition`](#transition) - Animation transitions.

**Macros**

- [`animated_field`](#animated_field) - Returns an [`AnimatedField`] with a given `$component` and `$field`.

**Structs**

- [`ActiveAnimation`](#activeanimation) - An animation that an [`AnimationPlayer`] is currently either playing or was
- [`AnimatedBy`](#animatedby) - A component that links an animated entity to an entity containing an
- [`AnimationClip`](#animationclip) - A list of [`VariableCurve`]s and the [`AnimationTargetId`]s to which they
- [`AnimationEvaluationState`](#animationevaluationstate) - Temporary data that the [`animate_targets`] system maintains.
- [`AnimationPlayer`](#animationplayer) - Animation controls.
- [`AnimationPlugin`](#animationplugin) - Adds animation support to an app
- [`AnimationTargetId`](#animationtargetid) - A component that identifies which parts of an [`AnimationClip`] asset can
- [`VariableCurve`](#variablecurve) - Contains an [animation curve] which is used to animate a property of an entity.

**Enums**

- [`AnimationEvaluationError`](#animationevaluationerror) - Why Bevy failed to evaluate an animation.
- [`RepeatAnimation`](#repeatanimation) - Repetition behavior of an animation.

**Functions**

- [`advance_animations`](#advance_animations) - A system that advances the time for all playing animations.
- [`animate_targets`](#animate_targets) - A system that modifies animation targets (e.g. bones in a skinned mesh)

**Statics**

- [`ANIMATION_TARGET_NAMESPACE`](#animation_target_namespace) - The [UUID namespace] of animation targets (e.g. bones).

**Type Aliases**

- [`AnimationCurves`](#animationcurves) - A mapping from [`AnimationTargetId`] (e.g. bone in a skinned mesh) to the
- [`AnimationEntityMut`](#animationentitymut) - A type alias for [`EntityMutExcept`] as used in animation.

---

## bevy_animation::ANIMATION_TARGET_NAMESPACE

*Static*

The [UUID namespace] of animation targets (e.g. bones).

[UUID namespace]: https://en.wikipedia.org/wiki/Universally_unique_identifier#Versions_3_and_5_(namespace_name-based)

```rust
static ANIMATION_TARGET_NAMESPACE: uuid::Uuid
```



## bevy_animation::ActiveAnimation

*Struct*

An animation that an [`AnimationPlayer`] is currently either playing or was
playing, but is presently paused.

A stopped animation is considered no longer active.

**Methods:**

- `fn is_finished(self: &Self) -> bool` - Check if the animation has finished, based on its repetition behavior and the number of times it has repeated.
- `fn replay(self: & mut Self)` - Reset back to the initial state as if no time has elapsed.
- `fn weight(self: &Self) -> f32` - Returns the current weight of this animation.
- `fn set_weight(self: & mut Self, weight: f32) -> & mut Self` - Sets the weight of this animation.
- `fn pause(self: & mut Self) -> & mut Self` - Pause the animation.
- `fn resume(self: & mut Self) -> & mut Self` - Unpause the animation.
- `fn is_paused(self: &Self) -> bool` - Returns true if this animation is currently paused.
- `fn set_repeat(self: & mut Self, repeat: RepeatAnimation) -> & mut Self` - Sets the repeat mode for this playing animation.
- `fn repeat(self: & mut Self) -> & mut Self` - Marks this animation as repeating forever.
- `fn repeat_mode(self: &Self) -> RepeatAnimation` - Returns the repeat mode assigned to this active animation.
- `fn completions(self: &Self) -> u32` - Returns the number of times this animation has completed.
- `fn is_playback_reversed(self: &Self) -> bool` - Returns true if the animation is playing in reverse.
- `fn speed(self: &Self) -> f32` - Returns the speed of the animation playback.
- `fn set_speed(self: & mut Self, speed: f32) -> & mut Self` - Sets the speed of the animation playback.
- `fn elapsed(self: &Self) -> f32` - Returns the amount of time the animation has been playing.
- `fn last_seek_time(self: &Self) -> Option<f32>` - Returns the last seek time of the animation.
- `fn just_completed(self: &Self) -> bool` - Returns true if the animation was completed at least once this tick.
- `fn seek_time(self: &Self) -> f32` - Returns the seek time of the animation.
- `fn set_seek_time(self: & mut Self, seek_time: f32) -> & mut Self` - Seeks to a specific time in the animation.
- `fn seek_to(self: & mut Self, seek_time: f32) -> & mut Self` - Seeks to a specific time in the animation.
- `fn rewind(self: & mut Self) -> & mut Self` - Seeks to the beginning of the animation.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`



## bevy_animation::AnimatedBy

*Struct*

A component that links an animated entity to an entity containing an
[`AnimationPlayer`]. Typically used alongside the [`AnimationTargetId`]
component - the linked `AnimationPlayer` plays [`AnimationClip`] assets, and
the `AnimationTargetId` identifies which curves in the `AnimationClip` will
affect the target entity.

By convention, asset loaders add [`AnimationTargetId`] components to the
descendants of an [`AnimationPlayer`], as well as to the [`AnimationPlayer`]
entity itself, but Bevy doesn't require this in any way. So, for example,
it's entirely possible for an [`AnimationPlayer`] to animate a target that
it isn't an ancestor of. If you add a new bone to or delete a bone from an
armature at runtime, you may want to update the [`AnimationTargetId`]
component as appropriate, as Bevy won't do this automatically.

Note that each entity can only be animated by one animation player at a
time. However, you can change [`AnimatedBy`] components at runtime and
link them to a different player.

**Tuple Struct**: `(Entity)`

**Traits:** Copy

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`



## bevy_animation::AnimationClip

*Struct*

A list of [`VariableCurve`]s and the [`AnimationTargetId`]s to which they
apply.

Because animation clips refer to targets by UUID, they can target any
entity with that ID.

**Methods:**

- `fn curves(self: &Self) -> &AnimationCurves` - [`VariableCurve`]s for each animation target. Indexed by the [`AnimationTargetId`].
- `fn curves_mut(self: & mut Self) -> & mut AnimationCurves` - Get mutable references of [`VariableCurve`]s for each animation target. Indexed by the [`AnimationTargetId`].
- `fn curves_for_target(self: &Self, target_id: AnimationTargetId) -> Option<&Vec<VariableCurve>>` - Gets the curves for a single animation target.
- `fn curves_for_target_mut(self: & mut Self, target_id: AnimationTargetId) -> Option<& mut Vec<VariableCurve>>` - Gets mutable references of the curves for a single animation target.
- `fn duration(self: &Self) -> f32` - Duration of the clip, represented in seconds.
- `fn set_duration(self: & mut Self, duration_sec: f32)` - Set the duration of the clip in seconds.
- `fn add_curve_to_target<impl AnimationCurve>(self: & mut Self, target_id: AnimationTargetId, curve: impl Trait)` - Adds an [`AnimationCurve`] that can target an entity with the given
- `fn add_variable_curve_to_target(self: & mut Self, target_id: AnimationTargetId, variable_curve: VariableCurve)` - Like [`add_curve_to_target`], but adding a [`VariableCurve`] directly.
- `fn add_event<impl AnimationEvent>(self: & mut Self, time: f32, event: impl Trait)` - Add an [`EntityEvent`] with no [`AnimationTargetId`].
- `fn add_event_to_target<impl AnimationEvent>(self: & mut Self, target_id: AnimationTargetId, time: f32, event: impl Trait)` - Add an [`EntityEvent`] with an [`AnimationTargetId`].
- `fn sample_clamped<P>(self: &Self, animatable_property: P, target: AnimationTargetId, time: f32) -> Option<<P as >::Property>` - Samples an [`AnimatableProperty`] of a specific [`AnimationTargetId`].
- `fn add_event_fn<impl Fn(&mut Commands, Entity, f32, f32) + Send + Sync + 'static>(self: & mut Self, time: f32, func: impl Trait)` - Add an event function with no [`AnimationTargetId`] to this [`AnimationClip`].
- `fn add_event_fn_to_target<impl Fn(&mut Commands, Entity, f32, f32) + Send + Sync + 'static>(self: & mut Self, target_id: AnimationTargetId, time: f32, func: impl Trait)` - Add an event function with an [`AnimationTargetId`].

**Traits:** Asset

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`



## bevy_animation::AnimationCurves

*Type Alias*: `bevy_platform::collections::HashMap<AnimationTargetId, Vec<VariableCurve>, bevy_platform::hash::NoOpHash>`

A mapping from [`AnimationTargetId`] (e.g. bone in a skinned mesh) to the
animation curves.



## bevy_animation::AnimationEntityMut

*Type Alias*: `bevy_ecs::world::EntityMutExcept<'w, 's, (AnimationTargetId, AnimatedBy, AnimationPlayer, crate::AnimationGraphHandle)>`

A type alias for [`EntityMutExcept`] as used in animation.



## bevy_animation::AnimationEvaluationError

*Enum*

Why Bevy failed to evaluate an animation.

**Variants:**
- `ComponentNotPresent(core::any::TypeId)` - The component to be animated isn't present on the animation target.
- `PropertyNotPresent(core::any::TypeId)` - The component to be animated was present, but the property on the
- `InconsistentEvaluatorImplementation(core::any::TypeId)` - An internal error occurred in the implementation of

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_animation::AnimationEvaluationState

*Struct*

Temporary data that the [`animate_targets`] system maintains.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_animation::AnimationPlayer

*Struct*

Animation controls.

Automatically added to any root animations of a scene when it is
spawned.

**Methods:**

- `fn start(self: & mut Self, animation: AnimationNodeIndex) -> & mut ActiveAnimation` - Start playing an animation, restarting it if necessary.
- `fn play(self: & mut Self, animation: AnimationNodeIndex) -> & mut ActiveAnimation` - Start playing an animation, unless the requested animation is already playing.
- `fn stop(self: & mut Self, animation: AnimationNodeIndex) -> & mut Self` - Stops playing the given animation, removing it from the list of playing
- `fn stop_all(self: & mut Self) -> & mut Self` - Stops all currently-playing animations.
- `fn playing_animations(self: &Self) -> impl Trait` - Iterates through all animations that this [`AnimationPlayer`] is
- `fn playing_animations_mut(self: & mut Self) -> impl Trait` - Iterates through all animations that this [`AnimationPlayer`] is
- `fn is_playing_animation(self: &Self, animation: AnimationNodeIndex) -> bool` - Returns true if the animation is currently playing or paused, or false
- `fn all_finished(self: &Self) -> bool` - Check if all playing animations have finished, according to the repetition behavior.
- `fn all_paused(self: &Self) -> bool` - Check if all playing animations are paused.
- `fn pause_all(self: & mut Self) -> & mut Self` - Pause all playing animations.
- `fn resume_all(self: & mut Self) -> & mut Self` - Resume all active animations.
- `fn rewind_all(self: & mut Self) -> & mut Self` - Rewinds all active animations.
- `fn adjust_speeds(self: & mut Self, factor: f32) -> & mut Self` - Multiplies the speed of all active animations by the given factor.
- `fn seek_all_by(self: & mut Self, amount: f32) -> & mut Self` - Seeks all active animations forward or backward by the same amount.
- `fn animation(self: &Self, animation: AnimationNodeIndex) -> Option<&ActiveAnimation>` - Returns the [`ActiveAnimation`] associated with the given animation
- `fn animation_mut(self: & mut Self, animation: AnimationNodeIndex) -> Option<& mut ActiveAnimation>` - Returns a mutable reference to the [`ActiveAnimation`] associated with

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`



## bevy_animation::AnimationPlugin

*Struct*

Adds animation support to an app

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_animation::AnimationTargetId

*Struct*

A component that identifies which parts of an [`AnimationClip`] asset can
be applied to an entity. Typically used alongside the
[`AnimatedBy`] component.

`AnimationTargetId` is implemented as a [UUID]. When importing an armature
or an animation clip, asset loaders typically use the full path name from
the armature to the bone to generate these UUIDs. The ID is unique to the
full path name and based only on the names. So, for example, any imported
armature with a bone at the root named `Hips` will assign the same
[`AnimationTargetId`] to its root bone. Likewise, any imported animation
clip that animates a root bone named `Hips` will reference the same
[`AnimationTargetId`]. Any animation is playable on any armature as long as
the bone names match, which allows for easy animation retargeting.

Note that asset loaders generally use the *full* path name to generate the
[`AnimationTargetId`]. Thus a bone named `Chest` directly connected to a
bone named `Hips` will have a different ID from a bone named `Chest` that's
connected to a bone named `Stomach`.

[UUID]: https://en.wikipedia.org/wiki/Universally_unique_identifier

**Tuple Struct**: `(uuid::Uuid)`

**Methods:**

- `fn from_names<'a, impl Iterator<Item = &'a Name>>(names: impl Trait) -> Self` - Creates a new [`AnimationTargetId`] by hashing a list of names.
- `fn from_name(name: &Name) -> Self` - Creates a new [`AnimationTargetId`] by hashing a single name.

**Traits:** Eq, Copy

**Trait Implementations:**

- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(name: &Name) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> Self` - Creates a new [`AnimationTargetId`] by hashing a list of strings.
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## bevy_animation::RepeatAnimation

*Enum*

Repetition behavior of an animation.

**Variants:**
- `Never` - The animation will finish after running once.
- `Count(u32)` - The animation will finish after running "n" times.
- `Forever` - The animation will never finish.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Default**
  - `fn default() -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_animation::VariableCurve

*Struct*

Contains an [animation curve] which is used to animate a property of an entity.

[animation curve]: AnimationCurve

**Tuple Struct**: `(Box<dyn AnimationCurve>)`

**Methods:**

- `fn new<impl AnimationCurve>(animation_curve: impl Trait) -> Self` - Create a new [`VariableCurve`] from an [animation curve].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_animation::advance_animations

*Function*

A system that advances the time for all playing animations.

```rust
fn advance_animations(time: Res<bevy_time::Time>, animation_clips: Res<bevy_asset::Assets<AnimationClip>>, animation_graphs: Res<bevy_asset::Assets<crate::AnimationGraph>>, players: Query<(& mut AnimationPlayer, &crate::AnimationGraphHandle)>)
```



## Module: animatable

Traits and type for interpolating between values.



## bevy_animation::animate_targets

*Function*

A system that modifies animation targets (e.g. bones in a skinned mesh)
according to the currently-playing animations.

```rust
fn animate_targets(par_commands: ParallelCommands, clips: Res<bevy_asset::Assets<AnimationClip>>, graphs: Res<bevy_asset::Assets<crate::AnimationGraph>>, threaded_animation_graphs: Res<crate::ThreadedAnimationGraphs>, players: Query<(&AnimationPlayer, &crate::AnimationGraphHandle)>, targets: Query<(Entity, &AnimationTargetId, &AnimatedBy, AnimationEntityMut), Without<bevy_ecs::resource::IsResource>>, animation_evaluation_state: Local<thread_local::ThreadLocal<core::cell::RefCell<AnimationEvaluationState>>>)
```



## bevy_animation::animated_field

*Declarative Macro*

Returns an [`AnimatedField`] with a given `$component` and `$field`.

This can be used in the following way:

```
# use bevy_animation::animated_field;
# use bevy_color::Srgba;
# use bevy_ecs::component::Component;
# use bevy_math::Vec3;
# use bevy_reflect::Reflect;
#[derive(Component, Reflect)]
struct Transform {
    translation: Vec3,
}

let field = animated_field!(Transform::translation);

#[derive(Component, Reflect)]
struct Color(Srgba);

let tuple_field = animated_field!(Color::0);
```

```rust
macro_rules! animated_field {
    ($component:ident::$field:tt) => { ... };
}
```



## Module: animation_curves

The [`AnimationCurve`] trait and adaptors that allow curves to implement it.

# Overview

The flow of curves into the animation system generally begins with something that
implements the [`Curve`] trait. Let's imagine, for example, that we have some
`Curve<Vec3>` that we want to use to animate something. That could be defined in
a number of different ways, but let's imagine that we've defined it [using a function]:

    # use bevy_curve::{Curve, Interval, FunctionCurve};
    # use bevy_math::vec3;
    let wobble_curve = FunctionCurve::new(
        Interval::UNIT,
        |t| { vec3(t.cos(), 0.0, 0.0) },
    );

Okay, so we have a curve, but the animation system also needs to know, in some way,
how the values from this curve should actually be used. That is, it needs to know what
to animate! That's what [`AnimationCurve`] is for. In particular, what we need to do
is take our curve and turn it into an `AnimationCurve` which will be usable by the
animation system.

For instance, let's imagine that we want to use the `Vec3` output
from our curve to animate the [translation component of a `Transform`]. For this, there is
the adaptor [`AnimatableCurve`], which wraps any [`Curve`] and [`AnimatableProperty`] and turns it into an
[`AnimationCurve`] that will use the given curve to animate the entity's property:

    # use bevy_curve::{Curve, Interval, FunctionCurve};
    # use bevy_math::vec3;
    # use bevy_transform::components::Transform;
    # use bevy_animation::{animated_field, animation_curves::*};
    # let wobble_curve = FunctionCurve::new(
    #     Interval::UNIT,
    #     |t| vec3(t.cos(), 0.0, 0.0)
    # );
    let wobble_animation = AnimatableCurve::new(animated_field!(Transform::translation), wobble_curve);

And finally, this [`AnimationCurve`] needs to be added to an [`AnimationClip`] in order to
actually animate something. This is what that looks like:

    # use bevy_curve::{Curve, Interval, FunctionCurve};
    # use bevy_animation::{AnimationClip, AnimationTargetId, animated_field, animation_curves::*};
    # use bevy_transform::components::Transform;
    # use bevy_ecs::name::Name;
    # use bevy_math::vec3;
    # let wobble_curve = FunctionCurve::new(
    #     Interval::UNIT,
    #     |t| { vec3(t.cos(), 0.0, 0.0) },
    # );
    # let wobble_animation = AnimatableCurve::new(animated_field!(Transform::translation), wobble_curve);
    # let animation_target_id = AnimationTargetId::from(&Name::new("Test"));
    let mut animation_clip = AnimationClip::default();
    animation_clip.add_curve_to_target(
        animation_target_id,
        wobble_animation,
    );

# Making animation curves

The overview showed one example, but in general there are a few different ways of going from
a [`Curve`], which produces time-related data of some kind, to an [`AnimationCurve`], which
knows how to apply that data to an entity.

## Animated Fields

The [`animated_field`] macro (which returns an [`AnimatedField`]), in combination with [`AnimatableCurve`]
is the easiest way to make an animation curve (see the example above).

This will select a field on a component and pass it to a [`Curve`] with a type that matches the field.

## Animatable Properties

Animation of arbitrary aspects of entities can be accomplished using [`AnimatableProperty`] in
conjunction with [`AnimatableCurve`]. See the documentation [there] for details.

## Custom [`AnimationCurve`] and [`AnimationCurveEvaluator`]

This is the lowest-level option with the most control, but it is also the most complicated.

[using a function]: bevy_curve::FunctionCurve
[translation component of a `Transform`]: bevy_transform::prelude::Transform::translation
[`AnimationClip`]: crate::AnimationClip
[there]: AnimatableProperty
[`animated_field`]: crate::animated_field



## Module: gltf_curves

Concrete curve structures used to load glTF curves into the animation system.



## Module: graph

The animation graph, which allows animations to be blended together.



## Module: prelude

The animation prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: transition

Animation transitions.

Please note that this is an unstable temporary API. It may be replaced by a
state machine in the future.



