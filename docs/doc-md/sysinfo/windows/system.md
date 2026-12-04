**sysinfo > windows > system**

# Module: windows::system

## Contents

**Constants**

- [`MINIMUM_CPU_UPDATE_INTERVAL`](#minimum_cpu_update_interval) - This is the minimum interval time used internally by `sysinfo` to refresh the CPU time.
- [`SUPPORTED_SIGNALS`](#supported_signals) - Returns the list of the supported signals on this system (used by

---

## sysinfo::windows::system::MINIMUM_CPU_UPDATE_INTERVAL

*Constant*: `std::time::Duration`

This is the minimum interval time used internally by `sysinfo` to refresh the CPU time.

⚠️ This value differs from one OS to another.

Why is this constant even needed?

If refreshed too often, the CPU usage of processes will be `0` whereas on Linux it'll
always be the maximum value (`number of CPUs * 100`).



## sysinfo::windows::system::SUPPORTED_SIGNALS

*Constant*: `&[crate::Signal]`

Returns the list of the supported signals on this system (used by
[`Process::kill_with`][crate::Process::kill_with]).

```
use sysinfo::{System, SUPPORTED_SIGNALS};

println!("supported signals: {:?}", SUPPORTED_SIGNALS);
```



