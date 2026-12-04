**bevy_animation > AnimationClip**

# Module: AnimationClip

## Contents

**Functions**

- [`add_curve_to_target`](#add_curve_to_target) - Adds an [`AnimationCurve`] that can target an entity with the given
- [`add_event`](#add_event) - Add an [`EntityEvent`] with no [`AnimationTargetId`].
- [`add_event_to_target`](#add_event_to_target) - Add an [`EntityEvent`] with an [`AnimationTargetId`].

---

## bevy_animation::AnimationClip::add_curve_to_target

*Function*

Adds an [`AnimationCurve`] that can target an entity with the given
[`AnimationTargetId`] component.

If the curve extends beyond the current duration of this clip, this
method lengthens this clip to include the entire time span that the
curve covers.

More specifically:
- This clip will be sampled on the interval `[0, duration]`.
- Each curve in the clip is sampled by first clamping the sample time to its [domain].
- Curves that extend forever never contribute to the duration.

For example, a curve with domain `[2, 5]` will extend the clip to cover `[0, 5]`
when added and will produce the same output on the entire interval `[0, 2]` because
these time values all get clamped to `2`.

By contrast, a curve with domain `[-10, ∞]` will never extend the clip duration when
added and will be sampled only on `[0, duration]`, ignoring all negative time values.

[domain]: AnimationCurve::domain

```rust
fn add_curve_to_target<impl AnimationCurve>(self: & mut Self, target_id: AnimationTargetId, curve: impl Trait)
```



## bevy_animation::AnimationClip::add_event

*Function*

Add an [`EntityEvent`] with no [`AnimationTargetId`].

The `event` will be cloned and triggered on the [`AnimationPlayer`] entity once the `time` (in seconds)
is reached in the animation.

See also [`add_event_to_target`](Self::add_event_to_target).

```rust
fn add_event<impl AnimationEvent>(self: & mut Self, time: f32, event: impl Trait)
```



## bevy_animation::AnimationClip::add_event_to_target

*Function*

Add an [`EntityEvent`] with an [`AnimationTargetId`].

The `event` will be cloned and triggered on the entity matching the target once the `time` (in seconds)
is reached in the animation.

Use [`add_event`](Self::add_event) instead if you don't have a specific target.

```rust
fn add_event_to_target<impl AnimationEvent>(self: & mut Self, target_id: AnimationTargetId, time: f32, event: impl Trait)
```



