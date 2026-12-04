**bevy_ecs > schedule > stepping**

# Module: schedule::stepping

## Contents

**Structs**

- [`NotReady`](#notready)
- [`Stepping`](#stepping) - Resource for controlling system stepping behavior

---

## bevy_ecs::schedule::stepping::NotReady

*Struct*

**Unit Struct**



## bevy_ecs::schedule::stepping::Stepping

*Struct*

Resource for controlling system stepping behavior

**Methods:**

- `fn new() -> Self` - Create a new instance of the `Stepping` resource.
- `fn begin_frame(stepping: Option<ResMut<Self>>)` - System to call denoting that a new render frame has begun
- `fn schedules(self: &Self) -> Result<&Vec<InternedScheduleLabel>, NotReady>` - Return the list of schedules with stepping enabled in the order
- `fn cursor(self: &Self) -> Option<(InternedScheduleLabel, NodeId)>` - Return our current position within the stepping frame
- `fn add_schedule<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait) -> & mut Self` - Enable stepping for the provided schedule
- `fn remove_schedule<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait) -> & mut Self` - Disable stepping for the provided schedule
- `fn clear_schedule<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait) -> & mut Self` - Clear behavior set for all systems in the provided [`Schedule`]
- `fn enable(self: & mut Self) -> & mut Self` - Begin stepping at the start of the next frame
- `fn disable(self: & mut Self) -> & mut Self` - Disable stepping, resume normal systems execution
- `fn is_enabled(self: &Self) -> bool` - Check if stepping is enabled
- `fn step_frame(self: & mut Self) -> & mut Self` - Run the next system during the next render frame
- `fn continue_frame(self: & mut Self) -> & mut Self` - Run all remaining systems in the stepping frame during the next render
- `fn always_run<Marker, impl ScheduleLabel, impl IntoSystem<(), (), Marker>>(self: & mut Self, schedule: impl Trait, system: impl Trait) -> & mut Self` - Ensure this system always runs when stepping is enabled
- `fn always_run_node<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, node: NodeId) -> & mut Self` - Ensure this system instance always runs when stepping is enabled
- `fn never_run<Marker, impl ScheduleLabel, impl IntoSystem<(), (), Marker>>(self: & mut Self, schedule: impl Trait, system: impl Trait) -> & mut Self` - Ensure this system never runs when stepping is enabled
- `fn never_run_node<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, node: NodeId) -> & mut Self` - Ensure this system instance never runs when stepping is enabled
- `fn set_breakpoint<Marker, impl ScheduleLabel, impl IntoSystem<(), (), Marker>>(self: & mut Self, schedule: impl Trait, system: impl Trait) -> & mut Self` - Add a breakpoint for system
- `fn set_breakpoint_node<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, node: NodeId) -> & mut Self` - Add a breakpoint for system instance
- `fn clear_breakpoint<Marker, impl ScheduleLabel, impl IntoSystem<(), (), Marker>>(self: & mut Self, schedule: impl Trait, system: impl Trait) -> & mut Self` - Clear a breakpoint for the system
- `fn clear_breakpoint_node<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, node: NodeId) -> & mut Self` - clear a breakpoint for system instance
- `fn clear_system<Marker, impl ScheduleLabel, impl IntoSystem<(), (), Marker>>(self: & mut Self, schedule: impl Trait, system: impl Trait) -> & mut Self` - Clear any behavior set for the system
- `fn clear_node<impl ScheduleLabel>(self: & mut Self, schedule: impl Trait, node: NodeId) -> & mut Self` - clear a breakpoint for system instance
- `fn skipped_systems(self: & mut Self, schedule: &Schedule) -> Option<FixedBitSet>` - get the list of systems this schedule should skip for this render

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



