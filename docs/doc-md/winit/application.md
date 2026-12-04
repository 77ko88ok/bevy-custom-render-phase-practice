**winit > application**

# Module: application

## Contents

**Traits**

- [`ApplicationHandler`](#applicationhandler) - The handler of the application events.

---

## winit::application::ApplicationHandler

*Trait*

The handler of the application events.

**Methods:**

- `new_events`: Emitted when new events arrive from the OS to be processed.
- `resumed`: Emitted when the application has been resumed.
- `user_event`: Emitted when an event is sent from [`EventLoopProxy::send_event`].
- `window_event`: Emitted when the OS sends an event to a winit window.
- `device_event`: Emitted when the OS sends an event to a device.
- `about_to_wait`: Emitted when the event loop is about to block and wait for new events.
- `suspended`: Emitted when the application has been suspended.
- `exiting`: Emitted when the event loop is being shut down.
- `memory_warning`: Emitted when the application has received a memory warning.



