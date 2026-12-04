**bevy_ecs > system > system_name**

# Module: system::system_name

## Contents

**Structs**

- [`SystemName`](#systemname) - [`SystemParam`] that returns the name of the system which it is used in.

---

## bevy_ecs::system::system_name::SystemName

*Struct*

[`SystemParam`] that returns the name of the system which it is used in.

This is not a reliable identifier, it is more so useful for debugging or logging.

# Examples

```
# use bevy_ecs::system::SystemName;
# use bevy_ecs::system::SystemParam;

#[derive(SystemParam)]
struct Logger {
    system_name: SystemName,
}

impl Logger {
    fn log(&mut self, message: &str) {
        eprintln!("{}: {}", self.system_name, message);
    }
}

fn system1(mut logger: Logger) {
    // Prints: "crate_name::mod_name::system1: Hello".
    logger.log("Hello");
}
```

**Tuple Struct**: `()`

**Methods:**

- `fn name(self: &Self) -> DebugName` - Gets the name of the system.
- `fn as_str(self: &Self) -> &str` - Gets a string reference of the name of the system.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __derive_more_f: & mut derive_more::core::fmt::Formatter) -> derive_more::core::fmt::Result`
- **SystemParam**
  - `fn init_state(_world: & mut World) -> <Self as >::State`
  - `fn init_access(_state: &<Self as >::State, _system_meta: & mut SystemMeta, _system_access: & mut SystemAccess, _world: & mut World)`
  - `fn get_param<'w, 's>(_state: &'s  mut <Self as >::State, system_meta: &SystemMeta, _world: UnsafeWorldCell<'w>, _change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



