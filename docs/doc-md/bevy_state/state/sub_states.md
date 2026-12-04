**bevy_state > state > sub_states**

# Module: state::sub_states

## Contents

**Traits**

- [`SubStates`](#substates) - A sub-state is a state that exists only when the source state meet certain conditions,

---

## bevy_state::state::sub_states::SubStates

*Trait*

A sub-state is a state that exists only when the source state meet certain conditions,
but unlike [`ComputedStates`](crate::state::ComputedStates) - while they exist they can be manually modified.

The default approach to creating [`SubStates`] is using the derive macro, and defining a single source state
and value to determine its existence.

```
# use bevy_ecs::prelude::*;
# use bevy_state::prelude::*;

#[derive(States, Clone, PartialEq, Eq, Hash, Debug, Default)]
enum AppState {
    #[default]
    Menu,
    InGame
}


#[derive(SubStates, Clone, PartialEq, Eq, Hash, Debug, Default)]
#[source(AppState = AppState::InGame)]
enum GamePhase {
    #[default]
    Setup,
    Battle,
    Conclusion
}
```

you can then add it to an App, and from there you use the state as normal:

```
# use bevy_ecs::prelude::*;
# use bevy_state::prelude::*;

# struct App;
# impl App {
#   fn new() -> Self { App }
#   fn init_state<S>(&mut self) -> &mut Self {self}
#   fn add_sub_state<S>(&mut self) -> &mut Self {self}
# }
# struct AppState;
# struct GamePhase;

    App::new()
        .init_state::<AppState>()
        .add_sub_state::<GamePhase>();
```

In more complex situations, the recommendation is to use an intermediary computed state, like so:

```
# use bevy_ecs::prelude::*;
# use bevy_state::prelude::*;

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
    /// We set the source state to be the state, or set of states,
    /// we want to depend on. Any of the states can be wrapped in an Option.
    type SourceStates = Option<AppState>;

    /// We then define the compute function, which takes in the AppState
    fn compute(sources: Option<AppState>) -> Option<Self> {
        match sources {
            /// When we are in game, we want to return the InGame state
            Some(AppState::InGame { .. }) => Some(InGame),
            /// Otherwise, we don't want the `State<InGame>` resource to exist,
            /// so we return None.
            _ => None
        }
    }
}

#[derive(SubStates, Clone, PartialEq, Eq, Hash, Debug, Default)]
#[source(InGame = InGame)]
enum GamePhase {
    #[default]
    Setup,
    Battle,
    Conclusion
}
```

However, you can also manually implement them. If you do so, you'll also need to manually implement the `States` & `FreelyMutableState` traits.

```
# use bevy_ecs::prelude::*;
# use bevy_state::prelude::*;
# use bevy_state::state::{FreelyMutableState, NextState};

/// Computed States require some state to derive from
#[derive(States, Clone, PartialEq, Eq, Hash, Debug, Default)]
enum AppState {
    #[default]
    Menu,
    InGame { paused: bool }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum GamePhase {
    Setup,
    Battle,
    Conclusion
}

impl SubStates for GamePhase {
    /// We set the source state to be the state, or set of states,
    /// we want to depend on. Any of the states can be wrapped in an Option.
    type SourceStates = Option<AppState>;

    /// We then define the compute function, which takes in the [`Self::SourceStates`]
    fn should_exist(sources: Option<AppState>) -> Option<Self> {
        match sources {
            /// When we are in game, we want a GamePhase state to exist.
            /// We can set the initial value here or overwrite it through [`NextState`].
            Some(AppState::InGame { .. }) => Some(Self::Setup),
            /// If we don't want the `State<GamePhase>` resource to exist we return [`None`].
            _ => None
        }
    }
}

impl States for GamePhase {
    const DEPENDENCY_DEPTH : usize = <GamePhase as SubStates>::SourceStates::SET_DEPENDENCY_DEPTH + 1;
}

impl FreelyMutableState for GamePhase {}
```

**Methods:**

- `SourceStates`: The set of states from which the [`Self`] is derived.
- `should_exist`: This function gets called whenever one of the [`SourceStates`](Self::SourceStates) changes.
- `register_sub_state_systems`: This function sets up systems that compute the state whenever one of the [`SourceStates`](Self::SourceStates)



