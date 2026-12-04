# ctrlc

Cross platform handling of Ctrl-C signals.

[HandlerRoutine]:https://msdn.microsoft.com/en-us/library/windows/desktop/ms683242.aspx

[set_handler()](fn.set_handler.html) allows setting a handler closure which is executed on
`Ctrl+C`. On Unix, this corresponds to a `SIGINT` signal. On windows, `Ctrl+C` corresponds to
[`CTRL_C_EVENT`][HandlerRoutine] or [`CTRL_BREAK_EVENT`][HandlerRoutine].

Setting a handler will start a new dedicated signal handling thread where we
execute the handler each time we receive a `Ctrl+C` signal. There can only be
one handler, you would typically set one at the start of your program.

# Example
```no_run
# #[allow(clippy::needless_doctest_main)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() {
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    }).expect("Error setting Ctrl-C handler");

    println!("Waiting for Ctrl-C...");
    while running.load(Ordering::SeqCst) {}
    println!("Got it! Exiting...");
}
```

# Handling SIGTERM and SIGHUP
Handling of `SIGTERM` and `SIGHUP` can be enabled with `termination` feature. If this is enabled,
the handler specified by `set_handler()` will be executed for `SIGINT`, `SIGTERM` and `SIGHUP`.


## Modules

### [`ctrlc`](ctrlc.md)

*2 functions*

### [`error`](error.md)

*1 enum*

### [`platform::windows`](platform/windows.md)

*1 type alias*

### [`signal`](signal.md)

*1 enum*

