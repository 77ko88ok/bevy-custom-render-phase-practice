**bevy_time > time**

# Module: time

## Contents

**Structs**

- [`Time`](#time) - A generic clock resource that tracks how much it has advanced since its

---

## bevy_time::time::Time

*Struct*

A generic clock resource that tracks how much it has advanced since its
previous update and since its creation.

Multiple instances of this resource are inserted automatically by
[`TimePlugin`](crate::TimePlugin):

- [`Time<Real>`](crate::real::Real) tracks real wall-clock time elapsed.
- [`Time<Virtual>`](crate::virt::Virtual) tracks virtual game time that may
  be paused or scaled.
- [`Time<Fixed>`](crate::fixed::Fixed) tracks fixed timesteps based on
  virtual time.
- [`Time`] is a generic clock that corresponds to "current" or "default"
  time for systems. It contains [`Time<Virtual>`](crate::virt::Virtual)
  except inside the [`FixedMain`](bevy_app::FixedMain) schedule when it
  contains [`Time<Fixed>`](crate::fixed::Fixed).

The time elapsed since the previous time this clock was advanced is saved as
[`delta()`](Time::delta) and the total amount of time the clock has advanced
is saved as [`elapsed()`](Time::elapsed). Both are represented as exact
[`Duration`] values with fixed nanosecond precision. The clock does not
support time moving backwards, but it can be updated with [`Duration::ZERO`]
which will set [`delta()`](Time::delta) to zero.

These values are also available in seconds as `f32` via
[`delta_secs()`](Time::delta_secs) and
[`elapsed_secs()`](Time::elapsed_secs), and also in seconds as `f64`
via [`delta_secs_f64()`](Time::delta_secs_f64) and
[`elapsed_secs_f64()`](Time::elapsed_secs_f64).

Since [`elapsed_secs()`](Time::elapsed_secs) will grow constantly and
is `f32`, it will exhibit gradual precision loss. For applications that
require an `f32` value but suffer from gradual precision loss there is
[`elapsed_secs_wrapped()`](Time::elapsed_secs_wrapped) available. The
same wrapped value is also available as [`Duration`] and `f64` for
consistency. The wrap period is by default 1 hour, and can be set by
[`set_wrap_period()`](Time::set_wrap_period).

# Accessing clocks

By default, any systems requiring current [`delta()`](Time::delta) or
[`elapsed()`](Time::elapsed) should use `Res<Time>` to access the default
time configured for the program. By default, this refers to
[`Time<Virtual>`](crate::virt::Virtual) except during the
[`FixedMain`](bevy_app::FixedMain) schedule when it refers to
[`Time<Fixed>`](crate::fixed::Fixed). This ensures your system can be used
either in [`Update`](bevy_app::Update) or
[`FixedUpdate`](bevy_app::FixedUpdate) schedule depending on what is needed.

```
# use bevy_ecs::prelude::*;
# use bevy_time::prelude::*;
#
fn ambivalent_system(time: Res<Time>) {
    println!("this how I see time: delta {:?}, elapsed {:?}", time.delta(), time.elapsed());
}
```

If your system needs to react based on real time (wall clock time), like for
user interfaces, it should use `Res<Time<Real>>`. The
[`delta()`](Time::delta) and [`elapsed()`](Time::elapsed) values will always
correspond to real time and will not be affected by pause, time scaling or
other tweaks.

```
# use bevy_ecs::prelude::*;
# use bevy_time::prelude::*;
#
fn real_time_system(time: Res<Time<Real>>) {
    println!("this will always be real time: delta {:?}, elapsed {:?}", time.delta(), time.elapsed());
}
```

If your system specifically needs to access fixed timestep clock, even when
placed in `Update` schedule, you should use `Res<Time<Fixed>>`. The
[`delta()`](Time::delta) and [`elapsed()`](Time::elapsed) values will
correspond to the latest fixed timestep that has been run.

```
# use bevy_ecs::prelude::*;
# use bevy_time::prelude::*;
#
fn fixed_time_system(time: Res<Time<Fixed>>) {
    println!("this will always be the last executed fixed timestep: delta {:?}, elapsed {:?}", time.delta(), time.elapsed());
}
```

Finally, if your system specifically needs to know the current virtual game
time, even if placed inside [`FixedUpdate`](bevy_app::FixedUpdate), for
example to know if the game is [`was_paused()`](Time::was_paused) or to use
[`effective_speed()`](Time::effective_speed), you can use
`Res<Time<Virtual>>`. However, if the system is placed in
[`FixedUpdate`](bevy_app::FixedUpdate), extra care must be used because your
system might be run multiple times with the same [`delta()`](Time::delta)
and [`elapsed()`](Time::elapsed) values as the virtual game time has not
changed between the iterations.

```
# use bevy_ecs::prelude::*;
# use bevy_time::prelude::*;
#
fn fixed_time_system(time: Res<Time<Virtual>>) {
    println!("this will be virtual time for this update: delta {:?}, elapsed {:?}", time.delta(), time.elapsed());
    println!("also the relative speed of the game is now {}", time.effective_speed());
}
```

If you need to change the settings for any of the clocks, for example to
[`pause()`](Time::pause) the game, you should use `ResMut<Time<Virtual>>`.

```
# use bevy_ecs::prelude::*;
# use bevy_time::prelude::*;
#
#[derive(Message)]
struct Pause(bool);

fn pause_system(mut time: ResMut<Time<Virtual>>, mut pause_reader: MessageReader<Pause>) {
    for pause in pause_reader.read() {
        if pause.0 {
            time.pause();
        } else {
            time.unpause();
        }
    }
}
```

# Adding custom clocks

New custom clocks can be created by creating your own struct as a context
and passing it to [`new_with()`](Time::new_with). These clocks can be
inserted as resources as normal and then accessed by systems. You can use
the [`advance_by()`](Time::advance_by) or [`advance_to()`](Time::advance_to)
methods to move the clock forwards based on your own logic.

If you want to add methods for your time instance and they require access to
both your context and the generic time part, it's probably simplest to add a
custom trait for them and implement it for `Time<Custom>`.

Your context struct will need to implement the [`Default`] trait because
[`Time`] structures support reflection. It also makes initialization trivial
by being able to call `app.init_resource::<Time<Custom>>()`.

You can also replace the "generic" `Time` clock resource if the "default"
time for your game should not be the default virtual time provided. You can
get a "generic" snapshot of your clock by calling `as_generic()` and then
overwrite the [`Time`] resource with it. The default systems added by
[`TimePlugin`](crate::TimePlugin) will overwrite the [`Time`] clock during
[`First`](bevy_app::First) and [`FixedUpdate`](bevy_app::FixedUpdate)
schedules.

```
# use bevy_ecs::prelude::*;
# use bevy_time::prelude::*;
# use bevy_platform::time::Instant;
#
#[derive(Debug)]
struct Custom {
    last_external_time: Instant,
}

impl Default for Custom {
    fn default() -> Self {
        Self {
            last_external_time: Instant::now(),
        }
    }
}

trait CustomTime {
    fn update_from_external(&mut self, instant: Instant);
}

impl CustomTime for Time<Custom> {
    fn update_from_external(&mut self, instant: Instant) {
         let delta = instant - self.context().last_external_time;
         self.advance_by(delta);
         self.context_mut().last_external_time = instant;
    }
}
```

**Generic Parameters:**
- T

**Methods:**

- `fn new(startup: Instant) -> Self` - Constructs a new `Time<Real>` instance with a specific startup
- `fn update(self: & mut Self)` - Updates the internal time measurements.
- `fn update_with_duration(self: & mut Self, duration: Duration)` - Updates time with a specified [`Duration`].
- `fn update_with_instant(self: & mut Self, instant: Instant)` - Updates time with a specified [`Instant`].
- `fn startup(self: &Self) -> Instant` - Returns the [`Instant`] the clock was created.
- `fn first_update(self: &Self) -> Option<Instant>` - Returns the [`Instant`] when [`Self::update`] was first called, if it
- `fn last_update(self: &Self) -> Option<Instant>` - Returns the [`Instant`] when [`Self::update`] was last called, if it
- `fn new_with(context: T) -> Self` - Create a new clock from context with [`Self::delta`] and [`Self::elapsed`] starting from
- `fn advance_by(self: & mut Self, delta: Duration)` - Advance this clock by adding a `delta` duration to it.
- `fn advance_to(self: & mut Self, elapsed: Duration)` - Advance this clock to a specific `elapsed` time.
- `fn wrap_period(self: &Self) -> Duration` - Returns the modulus used to calculate [`elapsed_wrapped`](#method.elapsed_wrapped).
- `fn set_wrap_period(self: & mut Self, wrap_period: Duration)` - Sets the modulus used to calculate [`elapsed_wrapped`](#method.elapsed_wrapped).
- `fn delta(self: &Self) -> Duration` - Returns how much time has advanced since the last [`update`](#method.update), as a
- `fn delta_secs(self: &Self) -> f32` - Returns how much time has advanced since the last [`update`](#method.update), as [`f32`]
- `fn delta_secs_f64(self: &Self) -> f64` - Returns how much time has advanced since the last [`update`](#method.update), as [`f64`]
- `fn elapsed(self: &Self) -> Duration` - Returns how much time has advanced since [`startup`](#method.startup), as [`Duration`].
- `fn elapsed_secs(self: &Self) -> f32` - Returns how much time has advanced since [`startup`](#method.startup), as [`f32`] seconds.
- `fn elapsed_secs_f64(self: &Self) -> f64` - Returns how much time has advanced since [`startup`](#method.startup), as [`f64`] seconds.
- `fn elapsed_wrapped(self: &Self) -> Duration` - Returns how much time has advanced since [`startup`](#method.startup) modulo
- `fn elapsed_secs_wrapped(self: &Self) -> f32` - Returns how much time has advanced since [`startup`](#method.startup) modulo
- `fn elapsed_secs_wrapped_f64(self: &Self) -> f64` - Returns how much time has advanced since [`startup`](#method.startup) modulo
- `fn context(self: &Self) -> &T` - Returns a reference to the context of this specific clock.
- `fn context_mut(self: & mut Self) -> & mut T` - Returns a mutable reference to the context of this specific clock.
- `fn as_generic(self: &Self) -> Time<()>` - Returns a copy of this clock as fully generic clock without context.
- `fn from_duration(timestep: Duration) -> Self` - Return new fixed time clock with given timestep as [`Duration`]
- `fn from_seconds(seconds: f64) -> Self` - Return new fixed time clock with given timestep seconds as `f64`
- `fn from_hz(hz: f64) -> Self` - Return new fixed time clock with given timestep frequency in Hertz (1/seconds)
- `fn timestep(self: &Self) -> Duration` - Returns the amount of virtual time that must pass before the fixed
- `fn set_timestep(self: & mut Self, timestep: Duration)` - Sets the amount of virtual time that must pass before the fixed timestep
- `fn set_timestep_seconds(self: & mut Self, seconds: f64)` - Sets the amount of virtual time that must pass before the fixed timestep
- `fn set_timestep_hz(self: & mut Self, hz: f64)` - Sets the amount of virtual time that must pass before the fixed timestep
- `fn overstep(self: &Self) -> Duration` - Returns the amount of overstep time accumulated toward new steps, as
- `fn accumulate_overstep(self: & mut Self, delta: Duration)` - Increase the overstep time accumulated towards new steps.
- `fn discard_overstep(self: & mut Self, discard: Duration)` - Discard a part of the overstep amount.
- `fn overstep_fraction(self: &Self) -> f32` - Returns the amount of overstep time accumulated toward new steps, as an
- `fn overstep_fraction_f64(self: &Self) -> f64` - Returns the amount of overstep time accumulated toward new steps, as an
- `fn from_max_delta(max_delta: Duration) -> Self` - Create new virtual clock with given maximum delta step [`Duration`]
- `fn max_delta(self: &Self) -> Duration` - Returns the maximum amount of time that can be added to this clock by a
- `fn set_max_delta(self: & mut Self, max_delta: Duration)` - Sets the maximum amount of time that can be added to this clock by a
- `fn relative_speed(self: &Self) -> f32` - Returns the speed the clock advances relative to your system clock, as [`f32`].
- `fn relative_speed_f64(self: &Self) -> f64` - Returns the speed the clock advances relative to your system clock, as [`f64`].
- `fn effective_speed(self: &Self) -> f32` - Returns the speed the clock advanced relative to your system clock in
- `fn effective_speed_f64(self: &Self) -> f64` - Returns the speed the clock advanced relative to your system clock in
- `fn set_relative_speed(self: & mut Self, ratio: f32)` - Sets the speed the clock advances relative to your system clock, given as an [`f32`].
- `fn set_relative_speed_f64(self: & mut Self, ratio: f64)` - Sets the speed the clock advances relative to your system clock, given as an [`f64`].
- `fn toggle(self: & mut Self)` - Stops the clock if it is running, otherwise resumes the clock.
- `fn pause(self: & mut Self)` - Stops the clock, preventing it from advancing until resumed.
- `fn unpause(self: & mut Self)` - Resumes the clock.
- `fn is_paused(self: &Self) -> bool` - Returns `true` if the clock is currently paused.
- `fn was_paused(self: &Self) -> bool` - Returns `true` if the clock was paused at the start of this update.

**Traits:** Resource, Copy

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`



