**bevy_animation > animation_event**

# Module: animation_event

## Contents

**Structs**

- [`AnimationEventTrigger`](#animationeventtrigger) - The [`Trigger`] implementation for [`AnimationEvent`]. This passes in either the [`AnimationPlayer`](crate::AnimationPlayer) or the [`AnimationTargetId`](crate::AnimationTargetId)

**Traits**

- [`AnimationEvent`](#animationevent) - An [`Event`] that an [`AnimationPlayer`](crate::AnimationPlayer) or an [`AnimationTargetId`](crate::AnimationTargetId) can trigger when playing an [`AnimationClip`](crate::AnimationClip).

---

## bevy_animation::animation_event::AnimationEvent

*Trait*

An [`Event`] that an [`AnimationPlayer`](crate::AnimationPlayer) or an [`AnimationTargetId`](crate::AnimationTargetId) can trigger when playing an [`AnimationClip`](crate::AnimationClip).

- If you used [`AnimationClip::add_event`](crate::AnimationClip::add_event), this will be triggered by the [`AnimationPlayer`](crate::AnimationPlayer).
- If you used [`AnimationClip::add_event_to_target`](crate::AnimationClip::add_event_to_target), this will be triggered by the [`AnimationTargetId`](crate::AnimationTargetId).

This trait can be derived.



## bevy_animation::animation_event::AnimationEventTrigger

*Struct*

The [`Trigger`] implementation for [`AnimationEvent`]. This passes in either the [`AnimationPlayer`](crate::AnimationPlayer) or the [`AnimationTargetId`](crate::AnimationTargetId)
context, and uses that to run any observers that target that entity. See [`AnimationEvent`] for when which entity is used.

**Fields:**
- `target: bevy_ecs::entity::Entity` - The [`AnimationPlayer`](crate::AnimationPlayer) or the [`AnimationTargetId`](crate::AnimationTargetId) where this [`AnimationEvent`] occurred.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Trigger**
  - `fn trigger(self: & mut Self, world: DeferredWorld, observers: &CachedObservers, trigger_context: &TriggerContext, event: & mut E)`



