**bevy_state > state > computed_states**

# Module: state::computed_states

## Contents

**Traits**

- [`ComputedStates`](#computedstates) - A state whose value is automatically computed based on the values of other [`States`].

---

## bevy_state::state::computed_states::ComputedStates

*Trait*

A state whose value is automatically computed based on the values of other [`States`].

A **computed state** is a state that is deterministically derived from a set of `SourceStates`.
The [`StateSet`] is passed into the `compute` method whenever one of them changes, and the
result becomes the state's value.

```
# use bevy_state::prelude::*;
# use bevy_ecs::prelude::*;
#
/// Computed States require some state to derive from
#[derive(States, Clone, PartialEq, Eq, Hash, Debug, Default)]
enum AppState {
    #[default]
    Menu,
    InGame { paused: bool }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct InGame;

impl ComputedStates for InGame {
    /// We set the source state to be the state, or a tuple of states,
    /// we want to depend on. You can also wrap each state in an Option,
    /// if you want the computed state to execute even if the state doesn't
    /// currently exist in the world.
    type SourceStates = AppState;

    /// We then define the compute function, which takes in
    /// your SourceStates
    fn compute(sources: AppState) -> Option<Self> {
        match sources {
            /// When we are in game, we want to return the InGame state
            AppState::InGame { .. } => Some(InGame),
            /// Otherwise, we don't want the `State<InGame>` resource to exist,
            /// so we return None.
            _ => None
        }
    }
}
```

you can then add it to an App, and from there you use the state as normal

```
# use bevy_state::prelude::*;
# use bevy_ecs::prelude::*;
#
# struct App;
# impl App {
#   fn new() -> Self { App }
#   fn init_state<S>(&mut self) -> &mut Self {self}
#   fn add_computed_state<S>(&mut self) -> &mut Self {self}
# }
# struct AppState;
# struct InGame;
#
App::new()
    .init_state::<AppState>()
    .add_computed_state::<InGame>();
```

**Methods:**

- `SourceStates`: The set of states from which the [`Self`] is derived.
- `ALLOW_SAME_STATE_TRANSITIONS`: Whether state transition schedules should be run when the state changes to the same value. Default is `true`.
- `compute`: Computes the next value of [`State<Self>`](crate::state::State).
- `register_computed_state_systems`: This function sets up systems that compute the state whenever one of the [`SourceStates`](Self::SourceStates)



