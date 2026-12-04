**winit > platform > scancode**

# Module: platform::scancode

## Contents

**Traits**

- [`PhysicalKeyExtScancode`](#physicalkeyextscancode) - Additional methods for the [`PhysicalKey`] type that allow the user to access the

---

## winit::platform::scancode::PhysicalKeyExtScancode

*Trait*

Additional methods for the [`PhysicalKey`] type that allow the user to access the
platform-specific scancode.

[`PhysicalKey`]: crate::keyboard::PhysicalKey

**Methods:**

- `to_scancode`: The raw value of the platform-specific physical key identifier.
- `from_scancode`: Constructs a `PhysicalKey` from a platform-specific physical key identifier.



