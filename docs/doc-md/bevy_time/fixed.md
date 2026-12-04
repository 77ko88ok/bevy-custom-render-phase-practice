**bevy_time > fixed**

# Module: fixed

## Contents

**Structs**

- [`Fixed`](#fixed) - The fixed timestep game clock following virtual time.

**Functions**

- [`run_fixed_main_schedule`](#run_fixed_main_schedule) - Runs [`FixedMain`] zero or more times based on delta of

---

## bevy_time::fixed::Fixed

*Struct*

The fixed timestep game clock following virtual time.

A specialization of the [`Time`] structure. **For method documentation, see
[`Time<Fixed>#impl-Time<Fixed>`].**

It is automatically inserted as a resource by
[`TimePlugin`](crate::TimePlugin) and updated based on
[`Time<Virtual>`](Virtual). The fixed clock is automatically set as the
generic [`Time`] resource during [`FixedUpdate`](bevy_app::FixedUpdate)
schedule processing.

The fixed timestep clock advances in fixed-size increments, which is
extremely useful for writing logic (like physics) that should have
consistent behavior, regardless of framerate.

The default [`timestep()`](Time::timestep) is 64 hertz, or 15625
microseconds. This value was chosen because using 60 hertz has the potential
for a pathological interaction with the monitor refresh rate where the game
alternates between running two fixed timesteps and zero fixed timesteps per
frame (for example when running two fixed timesteps takes longer than a
frame). Additionally, the value is a power of two which losslessly converts
into [`f32`] and [`f64`].

To run a system on a fixed timestep, add it to one of the [`FixedMain`]
schedules, most commonly [`FixedUpdate`](bevy_app::FixedUpdate).

This schedule is run a number of times between
[`PreUpdate`](bevy_app::PreUpdate) and [`Update`](bevy_app::Update)
according to the accumulated [`overstep()`](Time::overstep) time divided by
the [`timestep()`](Time::timestep). This means the schedule may run 0, 1 or
more times during a single update (which typically corresponds to a rendered
frame).

`Time<Fixed>` and the generic [`Time`] resource will report a
[`delta()`](Time::delta) equal to [`timestep()`](Time::timestep) and always
grow [`elapsed()`](Time::elapsed) by one [`timestep()`](Time::timestep) per
iteration.

The fixed timestep clock follows the [`Time<Virtual>`](Virtual) clock, which
means it is affected by [`pause()`](Time::pause),
[`set_relative_speed()`](Time::set_relative_speed) and
[`set_max_delta()`](Time::set_max_delta) from virtual time. If the virtual
clock is paused, the [`FixedUpdate`](bevy_app::FixedUpdate) schedule will
not run. It is guaranteed that the [`elapsed()`](Time::elapsed) time in
`Time<Fixed>` is always between the previous `elapsed()` and the current
`elapsed()` value in `Time<Virtual>`, so the values are compatible.

Changing the timestep size while the game is running should not normally be
done, as having a regular interval is the point of this schedule, but it may
be necessary for effects like "bullet-time" if the normal granularity of the
fixed timestep is too big for the slowed down time. In this case,
[`set_timestep()`](Time::set_timestep) and be called to set a new value. The
new value will be used immediately for the next run of the
[`FixedUpdate`](bevy_app::FixedUpdate) schedule, meaning that it will affect
the [`delta()`](Time::delta) value for the very next
[`FixedUpdate`](bevy_app::FixedUpdate), even if it is still during the same
frame. Any [`overstep()`](Time::overstep) present in the accumulator will be
processed according to the new [`timestep()`](Time::timestep) value.

**Traits:** Copy

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`



## bevy_time::fixed::run_fixed_main_schedule

*Function*

Runs [`FixedMain`] zero or more times based on delta of
[`Time<Virtual>`](Virtual) and [`Time::overstep`].
You can order your systems relative to this by using
[`RunFixedMainLoopSystems`](bevy_app::prelude::RunFixedMainLoopSystems).

```rust
fn run_fixed_main_schedule(world: & mut bevy_ecs::world::World)
```



