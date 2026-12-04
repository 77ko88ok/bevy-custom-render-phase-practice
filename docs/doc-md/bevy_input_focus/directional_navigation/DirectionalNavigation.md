**bevy_input_focus > directional_navigation > DirectionalNavigation**

# Module: directional_navigation::DirectionalNavigation

## Contents

**Functions**

- [`navigate`](#navigate) - Navigates to the neighbor in a given direction from the current focus, if any.

---

## bevy_input_focus::directional_navigation::DirectionalNavigation::navigate

*Function*

Navigates to the neighbor in a given direction from the current focus, if any.

Returns the new focus if successful.
Returns an error if there is no focus set or if there is no neighbor in the requested direction.

If the result was `Ok`, the [`InputFocus`] resource is updated to the new focus as part of this method call.

```rust
fn navigate(self: & mut Self, direction: CompassOctant) -> Result<Entity, DirectionalNavigationError>
```



