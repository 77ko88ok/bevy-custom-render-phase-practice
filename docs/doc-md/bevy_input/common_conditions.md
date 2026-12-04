**bevy_input > common_conditions**

# Module: common_conditions

## Contents

**Functions**

- [`input_just_pressed`](#input_just_pressed) - Run condition that is active if [`ButtonInput::just_pressed`] is true for the given input.
- [`input_just_released`](#input_just_released) - Run condition that is active if [`ButtonInput::just_released`] is true for the given input.
- [`input_pressed`](#input_pressed) - Run condition that is active if [`ButtonInput::pressed`] is true for the given input.
- [`input_toggle_active`](#input_toggle_active) - Stateful run condition that can be toggled via an input press using [`ButtonInput::just_pressed`].

---

## bevy_input::common_conditions::input_just_pressed

*Function*

Run condition that is active if [`ButtonInput::just_pressed`] is true for the given input.

```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, Update};
# use bevy_ecs::prelude::IntoScheduleConfigs;
# use bevy_input::{common_conditions::input_just_pressed, prelude::KeyCode};
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Update, jump.run_if(input_just_pressed(KeyCode::Space)))
        .run();
}

# fn jump() {}
```

```rust
fn input_just_pressed<T>(input: T) -> impl Trait
```



## bevy_input::common_conditions::input_just_released

*Function*

Run condition that is active if [`ButtonInput::just_released`] is true for the given input.

```rust
fn input_just_released<T>(input: T) -> impl Trait
```



## bevy_input::common_conditions::input_pressed

*Function*

Run condition that is active if [`ButtonInput::pressed`] is true for the given input.

```rust
fn input_pressed<T>(input: T) -> impl Trait
```



## bevy_input::common_conditions::input_toggle_active

*Function*

Stateful run condition that can be toggled via an input press using [`ButtonInput::just_pressed`].

```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, Update};
# use bevy_ecs::prelude::IntoScheduleConfigs;
# use bevy_input::{common_conditions::input_toggle_active, prelude::KeyCode};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Update, pause_menu.run_if(input_toggle_active(false, KeyCode::Escape)))
        .run();
}

fn pause_menu() {
    println!("in pause menu");
}
```

If you want other systems to be able to access whether the toggled state is active,
you should use a custom resource or a state for that:
```no_run
# use bevy_app::{App, NoopPluginGroup as DefaultPlugins, Update};
# use bevy_ecs::prelude::{IntoScheduleConfigs, Res, ResMut, Resource};
# use bevy_input::{common_conditions::input_just_pressed, prelude::KeyCode};

#[derive(Resource, Default)]
struct Paused(bool);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<Paused>()
        .add_systems(Update, toggle_pause_state.run_if(input_just_pressed(KeyCode::Escape)))
        .add_systems(Update, pause_menu.run_if(|paused: Res<Paused>| paused.0))
        .run();
}

fn toggle_pause_state(mut paused: ResMut<Paused>) {
    paused.0 = !paused.0;
}

fn pause_menu() {
    println!("in pause menu");
}
```

```rust
fn input_toggle_active<T>(default: bool, input: T) -> impl Trait
```



