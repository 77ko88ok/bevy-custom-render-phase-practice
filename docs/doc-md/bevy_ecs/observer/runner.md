**bevy_ecs > observer > runner**

# Module: observer::runner

## Contents

**Type Aliases**

- [`ObserverRunner`](#observerrunner) - Type for function that is run when an observer is triggered.

---

## bevy_ecs::observer::runner::ObserverRunner

*Type Alias*: `fn(...)`

Type for function that is run when an observer is triggered.

Typically refers to the default runner that runs the system stored in the associated [`Observer`] component,
but can be overridden for custom behavior.

See `observer_system_runner` for safety considerations.



