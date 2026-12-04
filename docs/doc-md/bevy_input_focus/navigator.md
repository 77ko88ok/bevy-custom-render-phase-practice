**bevy_input_focus > navigator**

# Module: navigator

## Contents

**Functions**

- [`find_best_candidate`](#find_best_candidate) - Finds the best entity to navigate to from the origin towards the given direction.

---

## bevy_input_focus::navigator::find_best_candidate

*Function*

Finds the best entity to navigate to from the origin towards the given direction.

For details on what "best" means here, refer to [`AutoNavigationConfig`], which configures
how candidates are scored.

```rust
fn find_best_candidate(origin: &crate::directional_navigation::FocusableArea, direction: bevy_math::CompassOctant, candidates: &[crate::directional_navigation::FocusableArea], config: &crate::directional_navigation::AutoNavigationConfig) -> Option<Entity>
```



