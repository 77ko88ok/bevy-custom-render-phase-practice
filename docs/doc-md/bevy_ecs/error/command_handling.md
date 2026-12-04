**bevy_ecs > error > command_handling**

# Module: error::command_handling

## Contents

**Traits**

- [`CommandOutput`](#commandoutput) - A trait implemented for types that can be used as the output of a [`Command`].
- [`EntityCommandOutput`](#entitycommandoutput) - A trait implemented for types that can be used as the output of an [`EntityCommand`].

---

## bevy_ecs::error::command_handling::CommandOutput

*Trait*

A trait implemented for types that can be used as the output of a [`Command`].

[`Command`]: crate::system::Command

**Methods:**

- `to_err`: Converts the output into an optional [`BevyError`].



## bevy_ecs::error::command_handling::EntityCommandOutput

*Trait*

A trait implemented for types that can be used as the output of an [`EntityCommand`].

[`EntityCommand`]: crate::system::EntityCommand

**Methods:**

- `Out`: The type returned when the command is successfully applied.
- `Error`: The error type returned when the command fails to apply. The type must
- `into_result`: Converts the output into a `Result` containing either the successful output or an error.



