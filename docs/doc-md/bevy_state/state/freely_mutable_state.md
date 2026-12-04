**bevy_state > state > freely_mutable_state**

# Module: state::freely_mutable_state

## Contents

**Traits**

- [`FreelyMutableState`](#freelymutablestate) - This trait allows a state to be mutated directly using the [`NextState<S>`](crate::state::NextState) resource.

---

## bevy_state::state::freely_mutable_state::FreelyMutableState

*Trait*

This trait allows a state to be mutated directly using the [`NextState<S>`](crate::state::NextState) resource.

While ordinary states are freely mutable (and implement this trait as part of their derive macro),
computed states are not: instead, they can *only* change when the states that drive them do.

**Methods:**

- `register_state`: This function registers all the necessary systems to apply state changes and run transition schedules



