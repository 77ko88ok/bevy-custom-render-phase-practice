**winit > platform > pump_events**

# Module: platform::pump_events

## Contents

**Enums**

- [`PumpStatus`](#pumpstatus) - The return status for `pump_events`

**Traits**

- [`EventLoopExtPumpEvents`](#eventloopextpumpevents) - Additional methods on [`EventLoop`] for pumping events within an external event loop

---

## winit::platform::pump_events::EventLoopExtPumpEvents

*Trait*

Additional methods on [`EventLoop`] for pumping events within an external event loop

**Methods:**

- `UserEvent`: A type provided by the user that can be passed through [`Event::UserEvent`].
- `pump_app_events`: Pump the `EventLoop` to check for and dispatch pending events.
- `pump_events`: See [`pump_app_events`].



## winit::platform::pump_events::PumpStatus

*Enum*

The return status for `pump_events`

**Variants:**
- `Continue` - Continue running external loop.
- `Exit(i32)` - Exit external loop.



