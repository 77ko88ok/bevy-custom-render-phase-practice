# bevy_state

In Bevy, states are app-wide interdependent, finite state machines that are generally used to model the large scale structure of your program: whether a game is paused, if the player is in combat, if assets are loaded and so on.

This module provides 3 distinct types of state, all of which implement the [`States`](state::States) trait:

- Standard [`States`](state::States) can only be changed by manually setting the [`NextState<S>`](state::NextState) resource.
  These states are the baseline on which the other state types are built, and can be used on
  their own for many simple patterns. See the [states example](https://github.com/bevyengine/bevy/blob/latest/examples/state/states.rs)
  for a simple use case.
- [`SubStates`](state::SubStates) are children of other states - they can be changed manually using [`NextState<S>`](state::NextState),
  but are removed from the [`World`](bevy_ecs::prelude::World) if the source states aren't in the right state. See the [sub_states example](https://github.com/bevyengine/bevy/blob/latest/examples/state/sub_states.rs)
  for a simple use case based on the derive macro, or read the trait docs for more complex scenarios.
- [`ComputedStates`](state::ComputedStates) are fully derived from other states - they provide a [`compute`](state::ComputedStates::compute) method
  that takes in the source states and returns their derived value. They are particularly useful for situations
  where a simplified view of the source states is necessary - such as having an `InAMenu` computed state, derived
  from a source state that defines multiple distinct menus. See the [computed state example](https://github.com/bevyengine/bevy/blob/latest/examples/state/computed_states.rs)
  to see usage samples for these states.

Most of the utilities around state involve running systems during transitions between states, or
determining whether to run certain systems, though they can be used more directly as well. This
makes it easier to transition between menus, add loading screens, pause games, and more.

Specifically, Bevy provides the following utilities:

- 3 Transition Schedules - [`OnEnter<S>`](crate::state::OnEnter), [`OnExit<S>`](crate::state::OnExit) and [`OnTransition<S>`](crate::state::OnTransition) - which are used
  to trigger systems specifically during matching transitions.
- A [`StateTransitionEvent<S>`](crate::state::StateTransitionEvent) that gets fired when a given state changes.
- The [`in_state<S>`](crate::condition::in_state) and [`state_changed<S>`](crate::condition::state_changed) run conditions - which are used
  to determine whether a system should run based on the current state.

Bevy also provides functionality for managing the lifetime of entities in the context of game states, using the [`state_scoped`] module.
Specifically, the marker components [`DespawnOnEnter<S>`](crate::state_scoped::DespawnOnEnter) and [`DespawnOnExit<S>`](crate::state_scoped::DespawnOnExit) are provided for despawning entities on state transition.
This, especially in combination with system scheduling, enables a flexible and expressive way to manage spawning and despawning entities.

## Modules

### [`bevy_state`](bevy_state.md)

*8 modules*

### [`app`](app.md)

*1 struct, 1 trait*

### [`commands`](commands.md)

*1 trait*

### [`condition`](condition.md)

*3 functions*

### [`reflect`](reflect.md)

*4 structs*

### [`reflect::ReflectFreelyMutableState`](reflect/ReflectFreelyMutableState.md)

*2 functions*

### [`reflect::ReflectState`](reflect/ReflectState.md)

*1 function*

### [`state::computed_states`](state/computed_states.md)

*1 trait*

### [`state::freely_mutable_state`](state/freely_mutable_state.md)

*1 trait*

### [`state::resources`](state/resources.md)

*1 enum, 2 structs*

### [`state::resources::NextState`](state/resources/NextState.md)

*2 functions*

### [`state::state_set`](state/state_set.md)

*1 trait*

### [`state::state_set::sealed`](state/state_set/sealed.md)

*1 trait*

### [`state::states`](state/states.md)

*1 trait*

### [`state::sub_states`](state/sub_states.md)

*1 trait*

### [`state::transitions`](state/transitions.md)

*1 enum, 2 functions, 8 structs*

### [`state_scoped`](state_scoped.md)

*9 functions, 9 structs*

### [`state_scoped_events`](state_scoped_events.md)

*1 trait*

