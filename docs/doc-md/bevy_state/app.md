**bevy_state > app**

# Module: app

## Contents

**Structs**

- [`StatesPlugin`](#statesplugin) - Registers the [`StateTransition`] schedule in the [`MainScheduleOrder`] to enable state processing.

**Traits**

- [`AppExtStates`](#appextstates) - State installation methods for [`App`] and [`SubApp`].

---

## bevy_state::app::AppExtStates

*Trait*

State installation methods for [`App`] and [`SubApp`].

**Methods:**

- `init_state`: Initializes a [`State`] with standard starting values.
- `insert_state`: Inserts a specific [`State`] to the current [`App`] and overrides any [`State`] previously
- `add_computed_state`: Sets up a type implementing [`ComputedStates`].
- `add_sub_state`: Sets up a type implementing [`SubStates`].
- `register_type_state`: Registers the state type `T` using [`App::register_type`],
- `register_type_mutable_state`: Registers the state type `T` using [`App::register_type`],



## bevy_state::app::StatesPlugin

*Struct*

Registers the [`StateTransition`] schedule in the [`MainScheduleOrder`] to enable state processing.

**Unit Struct**

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



