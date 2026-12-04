**bevy_diagnostic > diagnostic**

# Module: diagnostic

## Contents

**Structs**

- [`Diagnostic`](#diagnostic) - A timeline of [`DiagnosticMeasurement`]s of a specific type.
- [`DiagnosticMeasurement`](#diagnosticmeasurement) - A single measurement of a [`Diagnostic`].
- [`DiagnosticPath`](#diagnosticpath) - Unique diagnostic path, separated by `/`.
- [`Diagnostics`](#diagnostics) - Record new [`DiagnosticMeasurement`]'s.
- [`DiagnosticsStore`](#diagnosticsstore) - A collection of [`Diagnostic`]s.

**Traits**

- [`RegisterDiagnostic`](#registerdiagnostic) - Extend [`App`] with new `register_diagnostic` function.

---

## bevy_diagnostic::diagnostic::Diagnostic

*Struct*

A timeline of [`DiagnosticMeasurement`]s of a specific type.
Diagnostic examples: frames per second, CPU usage, network latency

**Fields:**
- `suffix: alloc::borrow::Cow<'static, str>` - Suffix to use when logging measurements for this [`Diagnostic`], for example to show units.
- `is_enabled: bool` - Disabled [`Diagnostic`]s are not measured or logged.

**Methods:**

- `fn add_measurement(self: & mut Self, measurement: DiagnosticMeasurement)` - Add a new value as a [`DiagnosticMeasurement`].
- `fn new(path: DiagnosticPath) -> Diagnostic` - Create a new diagnostic with the given path.
- `fn with_max_history_length(self: Self, max_history_length: usize) -> Self` - Set the maximum history length.
- `fn with_suffix<impl Into<Cow<'static, str>>>(self: Self, suffix: impl Trait) -> Self` - Add a suffix to use when logging the value, can be used to show a unit.
- `fn with_smoothing_factor(self: Self, smoothing_factor: f64) -> Self` - The smoothing factor used for the exponential smoothing used for
- `fn path(self: &Self) -> &DiagnosticPath` - Get the [`DiagnosticPath`] that identifies this [`Diagnostic`].
- `fn measurement(self: &Self) -> Option<&DiagnosticMeasurement>` - Get the latest measurement from this diagnostic.
- `fn value(self: &Self) -> Option<f64>` - Get the latest value from this diagnostic.
- `fn average(self: &Self) -> Option<f64>` - Return the simple moving average of this diagnostic's recent values.
- `fn smoothed(self: &Self) -> Option<f64>` - Return the exponential moving average of this diagnostic.
- `fn history_len(self: &Self) -> usize` - Return the number of elements for this diagnostic.
- `fn duration(self: &Self) -> Option<Duration>` - Return the duration between the oldest and most recent values for this diagnostic.
- `fn get_max_history_length(self: &Self) -> usize` - Return the maximum number of elements for this diagnostic.
- `fn values(self: &Self) -> impl Trait` - All measured values from this [`Diagnostic`], up to the configured maximum history length.
- `fn measurements(self: &Self) -> impl Trait` - All measurements from this [`Diagnostic`], up to the configured maximum history length.
- `fn clear_history(self: & mut Self)` - Clear the history of this diagnostic.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_diagnostic::diagnostic::DiagnosticMeasurement

*Struct*

A single measurement of a [`Diagnostic`].

**Fields:**
- `time: bevy_platform::time::Instant` - When this measurement was taken.
- `value: f64` - Value of the measurement.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_diagnostic::diagnostic::DiagnosticPath

*Struct*

Unique diagnostic path, separated by `/`.

Requirements:
- Can't be empty
- Can't have leading or trailing `/`
- Can't have empty components.

**Methods:**

- `fn const_new(path: &'static str) -> DiagnosticPath` - Create a new `DiagnosticPath`. Usable in const contexts.
- `fn new<impl Into<Cow<'static, str>>>(path: impl Trait) -> DiagnosticPath` - Create a new `DiagnosticPath` from the specified string.
- `fn from_components<'a, impl IntoIterator<Item = &'a str>>(components: impl Trait) -> DiagnosticPath` - Create a new `DiagnosticPath` from an iterator over components.
- `fn as_str(self: &Self) -> &str` - Returns full path, joined by `/`
- `fn components(self: &Self) -> impl Trait` - Returns an iterator over path components.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_diagnostic::diagnostic::Diagnostics

*Struct*

Record new [`DiagnosticMeasurement`]'s.

**Generic Parameters:**
- 'w
- 's

**Methods:**

- `fn add_measurement<F>(self: & mut Self, path: &DiagnosticPath, value: F)` - Add a measurement to an enabled [`Diagnostic`]. The measurement is passed as a function so that

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_diagnostic::diagnostic::DiagnosticsStore

*Struct*

A collection of [`Diagnostic`]s.

**Methods:**

- `fn add(self: & mut Self, diagnostic: Diagnostic)` - Add a new [`Diagnostic`].
- `fn get(self: &Self, path: &DiagnosticPath) -> Option<&Diagnostic>` - Get the [`Diagnostic`] with the given [`DiagnosticPath`], if it exists.
- `fn get_mut(self: & mut Self, path: &DiagnosticPath) -> Option<& mut Diagnostic>` - Mutably get the [`Diagnostic`] with the given [`DiagnosticPath`], if it exists.
- `fn get_measurement(self: &Self, path: &DiagnosticPath) -> Option<&DiagnosticMeasurement>` - Get the latest [`DiagnosticMeasurement`] from an enabled [`Diagnostic`].
- `fn iter(self: &Self) -> impl Trait` - Return an iterator over all [`Diagnostic`]s.
- `fn iter_mut(self: & mut Self) -> impl Trait` - Return an iterator over all [`Diagnostic`]s, by mutable reference.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_diagnostic::diagnostic::RegisterDiagnostic

*Trait*

Extend [`App`] with new `register_diagnostic` function.

**Methods:**

- `register_diagnostic`: Register a new [`Diagnostic`] with an [`App`].



