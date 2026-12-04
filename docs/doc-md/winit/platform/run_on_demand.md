**winit > platform > run_on_demand**

# Module: platform::run_on_demand

## Contents

**Traits**

- [`EventLoopExtRunOnDemand`](#eventloopextrunondemand) - Additional methods on [`EventLoop`] to return control flow to the caller.

---

## winit::platform::run_on_demand::EventLoopExtRunOnDemand

*Trait*

Additional methods on [`EventLoop`] to return control flow to the caller.

**Methods:**

- `UserEvent`: A type provided by the user that can be passed through [`Event::UserEvent`].
- `run_on_demand`: See [`run_app_on_demand`].
- `run_app_on_demand`: Run the application with the event loop on the calling thread.



