**bevy_animation > transition > AnimationTransitions**

# Module: transition::AnimationTransitions

## Contents

**Functions**

- [`play`](#play) - Plays a new animation on the given [`AnimationPlayer`], fading out any

---

## bevy_animation::transition::AnimationTransitions::play

*Function*

Plays a new animation on the given [`AnimationPlayer`], fading out any
existing animations that were already playing over the
`transition_duration`.

Pass [`Duration::ZERO`] to instantly switch to a new animation, avoiding
any transition.

```rust
fn play<'p>(self: & mut Self, player: &'p  mut AnimationPlayer, new_animation: AnimationNodeIndex, transition_duration: Duration) -> &'p  mut ActiveAnimation
```



