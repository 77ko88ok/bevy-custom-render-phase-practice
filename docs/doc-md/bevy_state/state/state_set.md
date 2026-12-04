**bevy_state > state > state_set**

# Module: state::state_set

## Contents

**Traits**

- [`StateSet`](#stateset) - A [`States`] type or tuple of types which implement [`States`].

---

## bevy_state::state::state_set::StateSet

*Trait*

A [`States`] type or tuple of types which implement [`States`].

This trait is used to allow implementors of [`States`], as well
as tuples containing exclusively implementors of [`States`], to
be used as [`ComputedStates::SourceStates`].

It is sealed, and auto implemented for all [`States`] types and
tuples containing them.

**Methods:**

- `SET_DEPENDENCY_DEPTH`: The total [`DEPENDENCY_DEPTH`](`States::DEPENDENCY_DEPTH`) of all
- `register_computed_state_systems_in_schedule`: Sets up the systems needed to compute `T` whenever any `State` in this
- `register_sub_state_systems_in_schedule`: Sets up the systems needed to compute whether `T` exists whenever any `State` in this



