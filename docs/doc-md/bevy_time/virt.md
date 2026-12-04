**bevy_time > virt**

# Module: virt

## Contents

**Structs**

- [`Virtual`](#virtual) - The virtual game clock representing game time.

**Functions**

- [`update_virtual_time`](#update_virtual_time) - Advances [`Time<Virtual>`] and [`Time`] based on the elapsed [`Time<Real>`].

---

## bevy_time::virt::Virtual

*Struct*

The virtual game clock representing game time.

A specialization of the [`Time`] structure. **For method documentation, see
[`Time<Virtual>#impl-Time<Virtual>`].**

Normally used as `Time<Virtual>`. It is automatically inserted as a resource
by [`TimePlugin`](crate::TimePlugin) and updated based on
[`Time<Real>`](Real). The virtual clock is automatically set as the default
generic [`Time`] resource for the update.

The virtual clock differs from real time clock in that it can be paused, sped up
and slowed down. It also limits how much it can advance in a single update
in order to prevent unexpected behavior in cases where updates do not happen
at regular intervals (e.g. coming back after the program was suspended a long time).

The virtual clock can be paused by calling [`pause()`](Time::pause),
unpaused by calling [`unpause()`](Time::unpause), or toggled by calling
[`toggle()`](Time::toggle). When the game clock is
paused [`delta()`](Time::delta) will be zero on each update, and
[`elapsed()`](Time::elapsed) will not grow.
[`effective_speed()`](Time::effective_speed) will return `0.0`. Calling
[`pause()`](Time::pause) will not affect value the [`delta()`](Time::delta)
value for the update currently being processed.

The speed of the virtual clock can be changed by calling
[`set_relative_speed()`](Time::set_relative_speed). A value of `2.0` means
that virtual clock should advance twice as fast as real time, meaning that
[`delta()`](Time::delta) values will be double of what
[`Time<Real>::delta()`](Time::delta) reports and
[`elapsed()`](Time::elapsed) will go twice as fast as
[`Time<Real>::elapsed()`](Time::elapsed). Calling
[`set_relative_speed()`](Time::set_relative_speed) will not affect the
[`delta()`](Time::delta) value for the update currently being processed.

The maximum amount of delta time that can be added by a single update can be
set by [`set_max_delta()`](Time::set_max_delta). This value serves a dual
purpose in the virtual clock.

If the game temporarily freezes due to any reason, such as disk access, a
blocking system call, or operating system level suspend, reporting the full
elapsed delta time is likely to cause bugs in game logic. Usually if a
laptop is suspended for an hour, it doesn't make sense to try to simulate
the game logic for the elapsed hour when resuming. Instead it is better to
lose the extra time and pretend a shorter duration of time passed. Setting
[`max_delta()`](Time::max_delta) to a relatively short time means that the
impact on game logic will be minimal.

If the game lags for some reason, meaning that it will take a longer time to
compute a frame than the real time that passes during the computation, then
we would fall behind in processing virtual time. If this situation persists,
and computing a frame takes longer depending on how much virtual time has
passed, the game would enter a "death spiral" where computing each frame
takes longer and longer and the game will appear to freeze. By limiting the
maximum time that can be added at once, we also limit the amount of virtual
time the game needs to compute for each frame. This means that the game will
run slow, and it will run slower than real time, but it will not freeze and
it will recover as soon as computation becomes fast again.

You should set [`max_delta()`](Time::max_delta) to a value that is
approximately the minimum FPS your game should have even if heavily lagged
for a moment. The actual FPS when lagged will be somewhat lower than this,
depending on how much more time it takes to compute a frame compared to real
time. You should also consider how stable your FPS is, as the limit will
also dictate how big of an FPS drop you can accept without losing time and
falling behind real time.

**Traits:** Copy

**Trait Implementations:**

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
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## bevy_time::virt::update_virtual_time

*Function*

Advances [`Time<Virtual>`] and [`Time`] based on the elapsed [`Time<Real>`].

The virtual time will be advanced up to the provided [`Time::max_delta`].

```rust
fn update_virtual_time(current: & mut crate::time::Time, virt: & mut crate::time::Time<Virtual>, real: &crate::time::Time<crate::real::Real>)
```



