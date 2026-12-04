**sysinfo > common > system > System**

# Module: common::system::System

## Contents

**Functions**

- [`available_memory`](#available_memory) - Returns the amount of available RAM in bytes.
- [`cgroup_limits`](#cgroup_limits) - Retrieves the limits for the root cgroup (if any), otherwise it returns `None`.
- [`distribution_id`](#distribution_id) - Returns the distribution id as defined by os-release,
- [`free_memory`](#free_memory) - Returns the amount of free RAM in bytes.
- [`kernel_version`](#kernel_version) - Returns the system's kernel version.
- [`load_average`](#load_average) - Returns the system load average value.
- [`new_with_specifics`](#new_with_specifics) - Creates a new [`System`] instance and refresh the data corresponding to the
- [`processes_by_exact_name`](#processes_by_exact_name) - Returns an iterator of processes with exactly the given `name`.
- [`processes_by_name`](#processes_by_name) - Returns an iterator of process containing the given `name`.
- [`refresh_cpu_list`](#refresh_cpu_list) - Refreshes the list of CPU.
- [`refresh_cpu_specifics`](#refresh_cpu_specifics) - Refreshes CPUs specific information. It does not refresh the CPU list.
- [`refresh_cpu_usage`](#refresh_cpu_usage) - Refreshes CPUs usage.
- [`refresh_memory_specifics`](#refresh_memory_specifics) - Refreshes system memory specific information.
- [`refresh_processes`](#refresh_processes) - Gets all processes and updates their information, along with all the tasks each process has.
- [`refresh_processes_specifics`](#refresh_processes_specifics) - Gets all processes and updates the specified information.
- [`refresh_specifics`](#refresh_specifics) - Refreshes according to the given [`RefreshKind`]. It calls the corresponding

---

## sysinfo::common::system::System::available_memory

*Function*

Returns the amount of available RAM in bytes.

Generally, "free" memory refers to unallocated memory whereas "available" memory refers to
memory that is available for (re)use.

⚠️ Windows and FreeBSD don't report "available" memory so [`System::free_memory`]
returns the same value as this method.

```no_run
use sysinfo::System;

let s = System::new_all();
println!("{} bytes", s.available_memory());
```

```rust
fn available_memory(self: &Self) -> u64
```



## sysinfo::common::system::System::cgroup_limits

*Function*

Retrieves the limits for the root cgroup (if any), otherwise it returns `None`.

This information is computed every time the method is called.

⚠️ This method is only implemented for Linux. It always returns `None` for all other
systems.

```no_run
use sysinfo::System;

let s = System::new_all();
println!("limits: {:?}", s.cgroup_limits());
```

```rust
fn cgroup_limits(self: &Self) -> Option<CGroupLimits>
```



## sysinfo::common::system::System::distribution_id

*Function*

Returns the distribution id as defined by os-release,
or [`std::env::consts::OS`].

See also
- <https://www.freedesktop.org/software/systemd/man/os-release.html#ID=>
- <https://doc.rust-lang.org/std/env/consts/constant.OS.html>

| example platform | value of `System::distribution_id()` |
|---|---|
| linux laptop | "ubuntu" |
| android phone | "android" |
| apple laptop | "macos" |
| windows server | "windows" |

**Important**: this information is computed every time this function is called.

```no_run
use sysinfo::System;

println!("Distribution ID: {:?}", System::distribution_id());
```

```rust
fn distribution_id() -> String
```



## sysinfo::common::system::System::free_memory

*Function*

Returns the amount of free RAM in bytes.

Generally, "free" memory refers to unallocated memory whereas "available" memory refers to
memory that is available for (re)use.

Side note: Windows doesn't report "free" memory so this method returns the same value
as [`available_memory`](System::available_memory).

```no_run
use sysinfo::System;

let s = System::new_all();
println!("{} bytes", s.free_memory());
```

```rust
fn free_memory(self: &Self) -> u64
```



## sysinfo::common::system::System::kernel_version

*Function*

Returns the system's kernel version.

| example platform | value of `System::kernel_version()` |
|---|---|
| linux laptop | "6.8.0-48-generic" |
| android phone | "6.1.84-android14-11" |
| apple laptop | "24.1.0" |
| windows server | "20348" |

**Important**: this information is computed every time this function is called.

```no_run
use sysinfo::System;

println!("kernel version: {:?}", System::kernel_version());
```

```rust
fn kernel_version() -> Option<String>
```



## sysinfo::common::system::System::load_average

*Function*

Returns the system load average value.

**Important**: this information is computed every time this function is called.

⚠️ This is currently not working on **Windows**.

```no_run
use sysinfo::System;

let load_avg = System::load_average();
println!(
    "one minute: {}%, five minutes: {}%, fifteen minutes: {}%",
    load_avg.one,
    load_avg.five,
    load_avg.fifteen,
);
```

```rust
fn load_average() -> LoadAvg
```



## sysinfo::common::system::System::new_with_specifics

*Function*

Creates a new [`System`] instance and refresh the data corresponding to the
given [`RefreshKind`].

[`System`]: crate::System

```
use sysinfo::{ProcessRefreshKind, RefreshKind, System};

// We want to only refresh processes.
let mut system = System::new_with_specifics(
     RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()),
);

# if sysinfo::IS_SUPPORTED_SYSTEM && !cfg!(feature = "apple-sandbox") {
assert!(!system.processes().is_empty());
# }
```

```rust
fn new_with_specifics(refreshes: RefreshKind) -> Self
```



## sysinfo::common::system::System::processes_by_exact_name

*Function*

Returns an iterator of processes with exactly the given `name`.

If you instead want the processes containing `name`, take a look at
[`System::processes_by_name`].

**⚠️ Important ⚠️**

On **Linux**, there are two things to know about processes' name:
 1. It is limited to 15 characters.
 2. It is not always the exe name.

```no_run
use sysinfo::System;

let s = System::new_all();
for process in s.processes_by_exact_name("htop".as_ref()) {
    println!("{} {:?}", process.pid(), process.name());
}
```

```rust
fn processes_by_exact_name<'a, 'b>(self: &'a Self, name: &'b OsStr) -> impl Trait
```



## sysinfo::common::system::System::processes_by_name

*Function*

Returns an iterator of process containing the given `name`.

If you want only the processes with exactly the given `name`, take a look at
[`System::processes_by_exact_name`].

**⚠️ Important ⚠️**

On **Linux**, there are two things to know about processes' name:
 1. It is limited to 15 characters.
 2. It is not always the exe name.

```no_run
use sysinfo::System;

let s = System::new_all();
for process in s.processes_by_name("htop".as_ref()) {
    println!("{} {:?}", process.pid(), process.name());
}
```

```rust
fn processes_by_name<'a, 'b>(self: &'a Self, name: &'b OsStr) -> impl Trait
```



## sysinfo::common::system::System::refresh_cpu_list

*Function*

Refreshes the list of CPU.

Normally, this should almost never be needed as it's pretty rare for a computer
to add a CPU while running, but it's possible on some computers which shutdown
CPU if the load is low enough.

The `refresh_kind` argument tells what information you want to be retrieved
for each CPU.

```no_run
use sysinfo::{CpuRefreshKind, System};

let mut s = System::new_all();
// We already have the list of CPU filled, but we want to recompute it
// in case new CPUs were added.
s.refresh_cpu_list(CpuRefreshKind::everything());
```

```rust
fn refresh_cpu_list(self: & mut Self, refresh_kind: CpuRefreshKind)
```



## sysinfo::common::system::System::refresh_cpu_specifics

*Function*

Refreshes CPUs specific information. It does not refresh the CPU list.
If you want to refresh the CPU list, use [`System::refresh_cpu_list`] instead.

```no_run
use sysinfo::{System, CpuRefreshKind};

let mut s = System::new_all();
s.refresh_cpu_specifics(CpuRefreshKind::everything());
```

```rust
fn refresh_cpu_specifics(self: & mut Self, refresh_kind: CpuRefreshKind)
```



## sysinfo::common::system::System::refresh_cpu_usage

*Function*

Refreshes CPUs usage.

⚠️ Please note that the result will very likely be inaccurate at the first call.
You need to call this method at least twice (with a bit of time between each call, like
200 ms, take a look at [`MINIMUM_CPU_UPDATE_INTERVAL`] for more information)
to get accurate value as it uses previous results to compute the next value.

Calling this method is the same as calling
`system.refresh_cpu_specifics(CpuRefreshKind::nothing().with_cpu_usage())`.

```no_run
use sysinfo::System;

let mut s = System::new_all();
// Wait a bit because CPU usage is based on diff.
std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
// Refresh CPUs again.
s.refresh_cpu_usage();
```

[`MINIMUM_CPU_UPDATE_INTERVAL`]: crate::MINIMUM_CPU_UPDATE_INTERVAL

```rust
fn refresh_cpu_usage(self: & mut Self)
```



## sysinfo::common::system::System::refresh_memory_specifics

*Function*

Refreshes system memory specific information.

```no_run
use sysinfo::{MemoryRefreshKind, System};

let mut s = System::new();
s.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
```

```rust
fn refresh_memory_specifics(self: & mut Self, refresh_kind: MemoryRefreshKind)
```



## sysinfo::common::system::System::refresh_processes

*Function*

Gets all processes and updates their information, along with all the tasks each process has.

It does the same as:

```no_run
# use sysinfo::{ProcessesToUpdate, ProcessRefreshKind, System, UpdateKind};
# let mut system = System::new();
system.refresh_processes_specifics(
    ProcessesToUpdate::All,
    true,
    ProcessRefreshKind::nothing()
        .with_memory()
        .with_cpu()
        .with_disk_usage()
        .with_exe(UpdateKind::OnlyIfNotSet)
);
```

⚠️ `remove_dead_processes` works as follows: if an updated process is dead, then it is
removed. So if you refresh pids 1, 2 and 3. If 2 and 7 are dead, only 2 will be removed
since 7 is not part of the update.

⚠️ On Linux, `sysinfo` keeps the `stat` files open by default. You can change this behaviour
by using [`set_open_files_limit`][crate::set_open_files_limit].

⚠️ On Linux, if you dont need the tasks of each process, you can use
`refresh_processes_specifics` with `ProcessRefreshKind::everything().without_tasks()`.
Refreshing all processes and their tasks can be quite expensive. For more information
see [`ProcessRefreshKind`].

Example:

```no_run
use sysinfo::{ProcessesToUpdate, System};

let mut s = System::new_all();
s.refresh_processes(ProcessesToUpdate::All, true);
```

```rust
fn refresh_processes(self: & mut Self, processes_to_update: ProcessesToUpdate, remove_dead_processes: bool) -> usize
```



## sysinfo::common::system::System::refresh_processes_specifics

*Function*

Gets all processes and updates the specified information.

Returns the number of updated processes.

⚠️ `remove_dead_processes` works as follows: if an updated process is dead, then it is
removed. So if you refresh pids 1, 2 and 3. If 2 and 7 are dead, only 2 will be removed
since 7 is not part of the update.

⚠️ On Linux, `sysinfo` keeps the `stat` files open by default. You can change this behaviour
by using [`set_open_files_limit`][crate::set_open_files_limit].

```no_run
use sysinfo::{ProcessesToUpdate, ProcessRefreshKind, System};

let mut s = System::new_all();
s.refresh_processes_specifics(
    ProcessesToUpdate::All,
    true,
    ProcessRefreshKind::everything(),
);
```

```rust
fn refresh_processes_specifics(self: & mut Self, processes_to_update: ProcessesToUpdate, remove_dead_processes: bool, refresh_kind: ProcessRefreshKind) -> usize
```



## sysinfo::common::system::System::refresh_specifics

*Function*

Refreshes according to the given [`RefreshKind`]. It calls the corresponding
"refresh_" methods.

It will remove dead processes if [`RefreshKind::processes`] returns `Some`.
If you want to keep dead processes, use [`System::refresh_processes_specifics`]
directly.

```
use sysinfo::{ProcessRefreshKind, RefreshKind, System};

let mut s = System::new_all();

// Let's just update processes:
s.refresh_specifics(
    RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()),
);
```

```rust
fn refresh_specifics(self: & mut Self, refreshes: RefreshKind)
```



