**sysinfo > common > system**

# Module: common::system

## Contents

**Structs**

- [`CGroupLimits`](#cgrouplimits) - Contains memory limits for a cgroup.
- [`Cpu`](#cpu) - Contains all the methods of the [`Cpu`][crate::Cpu] struct.
- [`CpuRefreshKind`](#cpurefreshkind) - Used to determine what you want to refresh specifically on the [`Cpu`] type.
- [`LoadAvg`](#loadavg) - A struct representing system load average value.
- [`MemoryRefreshKind`](#memoryrefreshkind) - Used to determine which memory you want to refresh specifically.
- [`Motherboard`](#motherboard) - This type allows to retrieve motherboard-related information.
- [`Pid`](#pid) - Process ID.
- [`Process`](#process) - Struct containing information of a process.
- [`ProcessRefreshKind`](#processrefreshkind) - Used to determine what you want to refresh specifically on the [`Process`] type.
- [`Product`](#product) - This type allows to retrieve product-related information.
- [`RefreshKind`](#refreshkind) - Used to determine what you want to refresh specifically on the [`System`][crate::System] type.
- [`System`](#system) - Type containing system's information such as processes, memory and CPU.

**Enums**

- [`KillError`](#killerror) - Enum describing possible [`Process::kill_and_wait`] errors.
- [`ProcessStatus`](#processstatus) - Enum describing the different status of a process.
- [`ProcessesToUpdate`](#processestoupdate) - This enum allows you to specify if you want all processes to be updated or just
- [`Signal`](#signal) - An enum representing signals on UNIX-like systems.
- [`ThreadKind`](#threadkind) - Enum describing the different kind of threads.
- [`UpdateKind`](#updatekind) - This enum allows you to specify when you want the related information to be updated.

**Functions**

- [`get_current_pid`](#get_current_pid) - Returns the pid for the current process.

---

## sysinfo::common::system::CGroupLimits

*Struct*

Contains memory limits for a cgroup.

**Fields:**
- `total_memory: u64` - Total memory (in bytes) for the cgroup.
- `free_memory: u64` - Free memory (in bytes) for the cgroup.
- `free_swap: u64` - Free swap (in bytes) for the cgroup.
- `rss: u64` - Resident Set Size (RSS) (in bytes) for the cgroup.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## sysinfo::common::system::Cpu

*Struct*

Contains all the methods of the [`Cpu`][crate::Cpu] struct.

```no_run
use sysinfo::{System, RefreshKind, CpuRefreshKind};

let mut s = System::new_with_specifics(
    RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
);

// Wait a bit because CPU usage is based on diff.
std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
// Refresh CPUs again to get actual value.
s.refresh_cpu_all();

for cpu in s.cpus() {
    println!("{}%", cpu.cpu_usage());
}
```

**Methods:**

- `fn cpu_usage(self: &Self) -> f32` - Returns this CPU's usage.
- `fn name(self: &Self) -> &str` - Returns this CPU's name.
- `fn vendor_id(self: &Self) -> &str` - Returns the CPU's vendor id.
- `fn brand(self: &Self) -> &str` - Returns the CPU's brand.
- `fn frequency(self: &Self) -> u64` - Returns the CPU's frequency (in MHz).

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## sysinfo::common::system::CpuRefreshKind

*Struct*

Used to determine what you want to refresh specifically on the [`Cpu`] type.

⚠️ Just like all other refresh types, ruling out a refresh doesn't assure you that
the information won't be retrieved if the information is accessible without needing
extra computation.

```
use sysinfo::{CpuRefreshKind, System};

let mut system = System::new();

// We don't want to update all the CPU information.
system.refresh_cpu_specifics(CpuRefreshKind::everything().without_frequency());

for cpu in system.cpus() {
    assert_eq!(cpu.frequency(), 0);
}
```

[`Cpu`]: crate::Cpu

**Methods:**

- `fn nothing() -> Self` - Creates a new `CpuRefreshKind` with every refresh set to `false`.
- `fn everything() -> Self` - Creates a new `CpuRefreshKind` with every refresh set to `true`.
- `fn cpu_usage(self: &Self) -> bool` - Returns the value of the "cpu_usage" refresh kind.
- `fn with_cpu_usage(self: Self) -> Self` - Sets the value of the "cpu_usage" refresh kind to `true`.
- `fn without_cpu_usage(self: Self) -> Self` - Sets the value of the "cpu_usage" refresh kind to `false`.
- `fn frequency(self: &Self) -> bool` - Returns the value of the "frequency" refresh kind.
- `fn with_frequency(self: Self) -> Self` - Sets the value of the "frequency" refresh kind to `true`.
- `fn without_frequency(self: Self) -> Self` - Sets the value of the "frequency" refresh kind to `false`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## sysinfo::common::system::KillError

*Enum*

Enum describing possible [`Process::kill_and_wait`] errors.

**Variants:**
- `SignalDoesNotExist` - This signal doesn't exist on this platform.
- `FailedToSendSignal` - The signal failed to be sent to the target process.

**Traits:** Copy, Eq, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## sysinfo::common::system::LoadAvg

*Struct*

A struct representing system load average value.

It is returned by [`System::load_average`][crate::System::load_average].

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

**Fields:**
- `one: f64` - Average load within one minute.
- `five: f64` - Average load within five minutes.
- `fifteen: f64` - Average load within fifteen minutes.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## sysinfo::common::system::MemoryRefreshKind

*Struct*

Used to determine which memory you want to refresh specifically.

⚠️ Just like all other refresh types, ruling out a refresh doesn't assure you that
the information won't be retrieved if the information is accessible without needing
extra computation.

```
use sysinfo::{MemoryRefreshKind, System};

let mut system = System::new();

// We don't want to update all memories information.
system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

println!("total RAM: {}", system.total_memory());
println!("free RAM:  {}", system.free_memory());
```

**Methods:**

- `fn nothing() -> Self` - Creates a new `MemoryRefreshKind` with every refresh set to `false`.
- `fn everything() -> Self` - Creates a new `MemoryRefreshKind` with every refresh set to `true`.
- `fn ram(self: &Self) -> bool` - Returns the value of the "ram" refresh kind.
- `fn with_ram(self: Self) -> Self` - Sets the value of the "ram" refresh kind to `true`.
- `fn without_ram(self: Self) -> Self` - Sets the value of the "ram" refresh kind to `false`.
- `fn swap(self: &Self) -> bool` - Returns the value of the "swap" refresh kind.
- `fn with_swap(self: Self) -> Self` - Sets the value of the "swap" refresh kind to `true`.
- `fn without_swap(self: Self) -> Self` - Sets the value of the "swap" refresh kind to `false`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## sysinfo::common::system::Motherboard

*Struct*

This type allows to retrieve motherboard-related information.

⚠️ Not implemented on NetBSD.

```
use sysinfo::Motherboard;

if let Some(m) = Motherboard::new() {
    println!("{m:?}");
}
```

**Methods:**

- `fn new() -> Option<Self>` - Creates a new instance of the `Motherboard` type.
- `fn name(self: &Self) -> Option<String>` - Returns the motherboard name.
- `fn vendor_name(self: &Self) -> Option<String>` - Returns the motherboard vendor name.
- `fn version(self: &Self) -> Option<String>` - Returns the motherboard version.
- `fn serial_number(self: &Self) -> Option<String>` - Returns the motherboard serial number.
- `fn asset_tag(self: &Self) -> Option<String>` - Returns the motherboard asset tag.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## sysinfo::common::system::Pid

*Struct*

Process ID.

Can be used as an integer type by simple casting. For example:

```
use sysinfo::Pid;

// 0's type will be different depending on the platform!
let p = Pid::from(0);

// For something more "general":
let p = Pid::from_u32(0);
let i: u32 = p.as_u32();
```

On glibc systems this is a glibc [`pid_t`](https://www.gnu.org/software/libc/manual/html_node/Process-Identification.html).

On Windows systems this is a [`usize` and represents a windows process identifier](https://learn.microsoft.com/en-us/windows/win32/procthread/process-handles-and-identifiers).

On unsupported systems, this is also a `usize`.

**Tuple Struct**: `()`

**Methods:**

- `fn as_u32(self: Self) -> u32` - Allows to convert [`Pid`][crate::Pid] into [`u32`].
- `fn from_u32(v: u32) -> Self` - Allows to convert a [`u32`] into [`Pid`][crate::Pid].

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(v: usize) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## sysinfo::common::system::Process

*Struct*

Struct containing information of a process.

## iOS

This information cannot be retrieved on iOS due to sandboxing.

## Apple app store

If you are building a macOS Apple app store, it won't be able
to retrieve this information.

```no_run
use sysinfo::{Pid, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    println!("{:?}", process.name());
}
```

**Methods:**

- `fn kill(self: &Self) -> bool` - Sends [`Signal::Kill`] to the process (which is the only signal supported on all supported
- `fn kill_with(self: &Self, signal: Signal) -> Option<bool>` - Sends the given `signal` to the process. If the signal doesn't exist on this platform,
- `fn kill_and_wait(self: &Self) -> Result<Option<ExitStatus>, KillError>` - Sends [`Signal::Kill`] to the process then waits for its termination.
- `fn kill_with_and_wait(self: &Self, signal: Signal) -> Result<Option<ExitStatus>, KillError>` - Sends the given `signal` to the process.then waits for its termination.
- `fn wait(self: &Self) -> Option<ExitStatus>` - Waits for process termination and returns its [`ExitStatus`] if it could be retrieved,
- `fn name(self: &Self) -> &OsStr` - Returns the name of the process.
- `fn cmd(self: &Self) -> &[OsString]` - Returns the command line.
- `fn exe(self: &Self) -> Option<&Path>` - Returns the path to the process.
- `fn pid(self: &Self) -> Pid` - Returns the PID of the process.
- `fn cgroup_limits(self: &Self) -> Option<CGroupLimits>` - Retrieves the limits for the process cgroup (if any), otherwise it returns `None`.
- `fn environ(self: &Self) -> &[OsString]` - Returns the environment variables of the process.
- `fn cwd(self: &Self) -> Option<&Path>` - Returns the current working directory.
- `fn root(self: &Self) -> Option<&Path>` - Returns the path of the root directory.
- `fn memory(self: &Self) -> u64` - Returns the memory usage (in bytes).
- `fn virtual_memory(self: &Self) -> u64` - Returns the virtual memory usage (in bytes).
- `fn parent(self: &Self) -> Option<Pid>` - Returns the parent PID.
- `fn status(self: &Self) -> ProcessStatus` - Returns the status of the process.
- `fn start_time(self: &Self) -> u64` - Returns the time where the process was started (in seconds) from epoch.
- `fn run_time(self: &Self) -> u64` - Returns for how much time the process has been running (in seconds).
- `fn cpu_usage(self: &Self) -> f32` - Returns the total CPU usage (in %). Notice that it might be bigger than
- `fn accumulated_cpu_time(self: &Self) -> u64` - Returns the total accumulated CPU usage (in CPU-milliseconds). Note
- `fn disk_usage(self: &Self) -> DiskUsage` - Returns number of bytes read and written to disk.
- `fn user_id(self: &Self) -> Option<&Uid>` - Returns the ID of the owner user of this process or `None` if this
- `fn effective_user_id(self: &Self) -> Option<&Uid>` - Returns the user ID of the effective owner of this process or `None` if
- `fn group_id(self: &Self) -> Option<Gid>` - Returns the process group ID of the process.
- `fn effective_group_id(self: &Self) -> Option<Gid>` - Returns the effective group ID of the process.
- `fn session_id(self: &Self) -> Option<Pid>` - Returns the session ID for the current process or `None` if it couldn't
- `fn tasks(self: &Self) -> Option<&HashSet<Pid>>` - Tasks run by this process. If there are none, returns `None`.
- `fn thread_kind(self: &Self) -> Option<ThreadKind>` - If the process is a thread, it'll return `Some` with the kind of thread it is. Returns
- `fn exists(self: &Self) -> bool` - Returns `true` if the process doesn't exist anymore but was not yet removed from
- `fn open_files(self: &Self) -> Option<usize>` - Returns the number of open files in the current process.
- `fn open_files_limit(self: &Self) -> Option<usize>` - Returns the maximum number of open files for the current process.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## sysinfo::common::system::ProcessRefreshKind

*Struct*

Used to determine what you want to refresh specifically on the [`Process`] type.

When all refresh are ruled out, a [`Process`] will still retrieve the following information:
 * Process ID ([`Pid`])
 * Parent process ID (on Windows it never changes though)
 * Process name
 * Start time

⚠️ Just like all other refresh types, ruling out a refresh doesn't assure you that
the information won't be retrieved if the information is accessible without needing
extra computation.

⚠️ ** Linux Specific ** ⚠️
When using `ProcessRefreshKind::everything()`, in linux we will fetch all relevant
information from `/proc/<pid>/` as well as all the information from `/proc/<pid>/task/<tid>/`
folders. This makes the refresh mechanism a lot slower depending on the number of tasks
each process has.
  
If you don't care about tasks information, use `ProcessRefreshKind::everything().without_tasks()`
as much as possible.

```
use sysinfo::{ProcessesToUpdate, ProcessRefreshKind, System};

let mut system = System::new();

// We don't want to update the CPU information.
system.refresh_processes_specifics(
    ProcessesToUpdate::All,
    true,
    ProcessRefreshKind::everything().without_cpu(),
);

for (_, proc_) in system.processes() {
    // We use a `==` comparison on float only because we know it's set to 0 here.
    assert_eq!(proc_.cpu_usage(), 0.);
}
```

[`Process`]: crate::Process

**Methods:**

- `fn nothing() -> Self` - Creates a new `ProcessRefreshKind` with every refresh set to `false`, except for `tasks`.
- `fn everything() -> Self` - Creates a new `ProcessRefreshKind` with every refresh set to `true` or
- `fn cpu(self: &Self) -> bool` - Returns the value of the "cpu" refresh kind.
- `fn with_cpu(self: Self) -> Self` - Sets the value of the "cpu" refresh kind to `true`.
- `fn without_cpu(self: Self) -> Self` - Sets the value of the "cpu" refresh kind to `false`.
- `fn disk_usage(self: &Self) -> bool` - Returns the value of the "disk_usage" refresh kind.
- `fn with_disk_usage(self: Self) -> Self` - Sets the value of the "disk_usage" refresh kind to `true`.
- `fn without_disk_usage(self: Self) -> Self` - Sets the value of the "disk_usage" refresh kind to `false`.
- `fn user(self: &Self) -> UpdateKind` - Returns the value of the "user" refresh kind.
- `fn with_user(self: Self, kind: UpdateKind) -> Self` - Sets the value of the "user" refresh kind.
- `fn without_user(self: Self) -> Self` - Sets the value of the "user" refresh kind to `UpdateKind::Never`.
- `fn memory(self: &Self) -> bool` - Returns the value of the "memory" refresh kind.
- `fn with_memory(self: Self) -> Self` - Sets the value of the "memory" refresh kind to `true`.
- `fn without_memory(self: Self) -> Self` - Sets the value of the "memory" refresh kind to `false`.
- `fn cwd(self: &Self) -> UpdateKind` - Returns the value of the "cwd" refresh kind.
- `fn with_cwd(self: Self, kind: UpdateKind) -> Self` - Sets the value of the "cwd" refresh kind.
- `fn without_cwd(self: Self) -> Self` - Sets the value of the "cwd" refresh kind to `UpdateKind::Never`.
- `fn root(self: &Self) -> UpdateKind` - Returns the value of the "root" refresh kind.
- `fn with_root(self: Self, kind: UpdateKind) -> Self` - Sets the value of the "root" refresh kind.
- `fn without_root(self: Self) -> Self` - Sets the value of the "root" refresh kind to `UpdateKind::Never`.
- `fn environ(self: &Self) -> UpdateKind` - Returns the value of the "environ" refresh kind.
- `fn with_environ(self: Self, kind: UpdateKind) -> Self` - Sets the value of the "environ" refresh kind.
- `fn without_environ(self: Self) -> Self` - Sets the value of the "environ" refresh kind to `UpdateKind::Never`.
- `fn cmd(self: &Self) -> UpdateKind` - Returns the value of the "cmd" refresh kind.
- `fn with_cmd(self: Self, kind: UpdateKind) -> Self` - Sets the value of the "cmd" refresh kind.
- `fn without_cmd(self: Self) -> Self` - Sets the value of the "cmd" refresh kind to `UpdateKind::Never`.
- `fn exe(self: &Self) -> UpdateKind` - Returns the value of the "exe" refresh kind.
- `fn with_exe(self: Self, kind: UpdateKind) -> Self` - Sets the value of the "exe" refresh kind.
- `fn without_exe(self: Self) -> Self` - Sets the value of the "exe" refresh kind to `UpdateKind::Never`.
- `fn tasks(self: &Self) -> bool` - Returns the value of the "tasks" refresh kind.
- `fn with_tasks(self: Self) -> Self` - Sets the value of the "tasks" refresh kind to `true`.
- `fn without_tasks(self: Self) -> Self` - Sets the value of the "tasks" refresh kind to `false`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## sysinfo::common::system::ProcessStatus

*Enum*

Enum describing the different status of a process.

**Variants:**
- `Idle` - ## Linux
- `Run` - Running.
- `Sleep` - ## Linux
- `Stop` - ## Linux
- `Zombie` - ## Linux/FreeBSD/macOS
- `Tracing` - ## Linux
- `Dead` - ## Linux
- `Wakekill` - ## Linux
- `Waking` - ## Linux
- `Parked` - ## Linux
- `LockBlocked` - ## FreeBSD
- `UninterruptibleDiskSleep` - ## Linux
- `Suspended` - ## NetBSD
- `Unknown(u32)` - Unknown.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## sysinfo::common::system::ProcessesToUpdate

*Enum*

This enum allows you to specify if you want all processes to be updated or just
some of them.

Example:

```no_run
use sysinfo::{ProcessesToUpdate, System, get_current_pid};

let mut system = System::new();
// To refresh all processes:
system.refresh_processes(ProcessesToUpdate::All, true);

// To refresh only the current one:
system.refresh_processes(
    ProcessesToUpdate::Some(&[get_current_pid().unwrap()]),
    true,
);
```

**Generic Parameters:**
- 'a

**Variants:**
- `All` - To refresh all processes.
- `Some(&'a [Pid])` - To refresh only the processes with the listed [`Pid`].

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## sysinfo::common::system::Product

*Struct*

This type allows to retrieve product-related information.

⚠️ Not implemented on NetBSD.

```
use sysinfo::Product;

println!("{:?}", Product);
```

**Unit Struct**

**Methods:**

- `fn name() -> Option<String>` - Returns the product name.
- `fn family() -> Option<String>` - Returns the product family identifier.
- `fn serial_number() -> Option<String>` - Returns the product serial number.
- `fn stock_keeping_unit() -> Option<String>` - Returns the product Stock Keeping Unit (SKU).
- `fn uuid() -> Option<String>` - Returns the product UUID.
- `fn version() -> Option<String>` - Returns the product version.
- `fn vendor_name() -> Option<String>` - Returns the product vendor name.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## sysinfo::common::system::RefreshKind

*Struct*

Used to determine what you want to refresh specifically on the [`System`][crate::System] type.

⚠️ Just like all other refresh types, ruling out a refresh doesn't assure you that
the information won't be retrieved if the information is accessible without needing
extra computation.

```
use sysinfo::{RefreshKind, System};

// We want everything except memory.
let mut system = System::new_with_specifics(RefreshKind::everything().without_memory());

assert_eq!(system.total_memory(), 0);
# if sysinfo::IS_SUPPORTED_SYSTEM && !cfg!(feature = "apple-sandbox") {
assert!(system.processes().len() > 0);
# }
```

**Methods:**

- `fn nothing() -> Self` - Creates a new `RefreshKind` with every refresh set to `false`/`None`.
- `fn everything() -> Self` - Creates a new `RefreshKind` with every refresh set to `true`/`Some(...)`.
- `fn processes(self: &Self) -> Option<ProcessRefreshKind>` - Returns the value of the "processes" refresh kind.
- `fn with_processes(self: Self, kind: ProcessRefreshKind) -> Self` - Sets the value of the "processes" refresh kind to `Some(...)`.
- `fn without_processes(self: Self) -> Self` - Sets the value of the "processes" refresh kind to `None`.
- `fn memory(self: &Self) -> Option<MemoryRefreshKind>` - Returns the value of the "memory" refresh kind.
- `fn with_memory(self: Self, kind: MemoryRefreshKind) -> Self` - Sets the value of the "memory" refresh kind to `Some(...)`.
- `fn without_memory(self: Self) -> Self` - Sets the value of the "memory" refresh kind to `None`.
- `fn cpu(self: &Self) -> Option<CpuRefreshKind>` - Returns the value of the "cpu" refresh kind.
- `fn with_cpu(self: Self, kind: CpuRefreshKind) -> Self` - Sets the value of the "cpu" refresh kind to `Some(...)`.
- `fn without_cpu(self: Self) -> Self` - Sets the value of the "cpu" refresh kind to `None`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## sysinfo::common::system::Signal

*Enum*

An enum representing signals on UNIX-like systems.

On non-unix systems, this enum is mostly useless and is only there to keep coherency between
the different OSes.

If you want the list of the supported signals on the current system, use
[`SUPPORTED_SIGNALS`][crate::SUPPORTED_SIGNALS].

**Variants:**
- `Hangup` - Hangup detected on controlling terminal or death of controlling process.
- `Interrupt` - Interrupt from keyboard.
- `Quit` - Quit from keyboard.
- `Illegal` - Illegal instruction.
- `Trap` - Trace/breakpoint trap.
- `Abort` - Abort signal from C abort function.
- `IOT` - IOT trap. A synonym for SIGABRT.
- `Bus` - Bus error (bad memory access).
- `FloatingPointException` - Floating point exception.
- `Kill` - Kill signal.
- `User1` - User-defined signal 1.
- `Segv` - Invalid memory reference.
- `User2` - User-defined signal 2.
- `Pipe` - Broken pipe: write to pipe with no readers.
- `Alarm` - Timer signal from C alarm function.
- `Term` - Termination signal.
- `Child` - Child stopped or terminated.
- `Continue` - Continue if stopped.
- `Stop` - Stop process.
- `TSTP` - Stop typed at terminal.
- `TTIN` - Terminal input for background process.
- `TTOU` - Terminal output for background process.
- `Urgent` - Urgent condition on socket.
- `XCPU` - CPU time limit exceeded.
- `XFSZ` - File size limit exceeded.
- `VirtualAlarm` - Virtual alarm clock.
- `Profiling` - Profiling time expired.
- `Winch` - Windows resize signal.
- `IO` - I/O now possible.
- `Poll` - Pollable event (Sys V). Synonym for IO
- `Power` - Power failure (System V).
- `Sys` - Bad argument to routine (SVr4).

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## sysinfo::common::system::System

*Struct*

Type containing system's information such as processes, memory and CPU.

⚠️ On newer Android versions, there are restrictions on which system information
a non-system application has access to. So CPU information might not be available.

```
use sysinfo::System;

if sysinfo::IS_SUPPORTED_SYSTEM {
    println!("System: {:?}", System::new_all());
} else {
    println!("This OS isn't supported (yet?).");
}
```

**Methods:**

- `fn new() -> Self` - Creates a new [`System`] instance with nothing loaded.
- `fn new_all() -> Self` - Creates a new [`System`] instance with everything loaded.
- `fn new_with_specifics(refreshes: RefreshKind) -> Self` - Creates a new [`System`] instance and refresh the data corresponding to the
- `fn refresh_specifics(self: & mut Self, refreshes: RefreshKind)` - Refreshes according to the given [`RefreshKind`]. It calls the corresponding
- `fn refresh_all(self: & mut Self)` - Refreshes all system and processes information.
- `fn refresh_memory(self: & mut Self)` - Refreshes RAM and SWAP usage.
- `fn refresh_memory_specifics(self: & mut Self, refresh_kind: MemoryRefreshKind)` - Refreshes system memory specific information.
- `fn refresh_cpu_usage(self: & mut Self)` - Refreshes CPUs usage.
- `fn refresh_cpu_frequency(self: & mut Self)` - Refreshes CPUs frequency information.
- `fn refresh_cpu_list(self: & mut Self, refresh_kind: CpuRefreshKind)` - Refreshes the list of CPU.
- `fn refresh_cpu_all(self: & mut Self)` - Refreshes all information related to CPUs information. It does not refresh the CPU list.
- `fn refresh_cpu_specifics(self: & mut Self, refresh_kind: CpuRefreshKind)` - Refreshes CPUs specific information. It does not refresh the CPU list.
- `fn refresh_processes(self: & mut Self, processes_to_update: ProcessesToUpdate, remove_dead_processes: bool) -> usize` - Gets all processes and updates their information, along with all the tasks each process has.
- `fn refresh_processes_specifics(self: & mut Self, processes_to_update: ProcessesToUpdate, remove_dead_processes: bool, refresh_kind: ProcessRefreshKind) -> usize` - Gets all processes and updates the specified information.
- `fn processes(self: &Self) -> &HashMap<Pid, Process>` - Returns the process list.
- `fn process(self: &Self, pid: Pid) -> Option<&Process>` - Returns the process corresponding to the given `pid` or `None` if no such process exists.
- `fn processes_by_name<'a, 'b>(self: &'a Self, name: &'b OsStr) -> impl Trait` - Returns an iterator of process containing the given `name`.
- `fn processes_by_exact_name<'a, 'b>(self: &'a Self, name: &'b OsStr) -> impl Trait` - Returns an iterator of processes with exactly the given `name`.
- `fn global_cpu_usage(self: &Self) -> f32` - Returns "global" CPUs usage (aka the addition of all the CPUs).
- `fn cpus(self: &Self) -> &[Cpu]` - Returns the list of the CPUs.
- `fn total_memory(self: &Self) -> u64` - Returns the RAM size in bytes.
- `fn free_memory(self: &Self) -> u64` - Returns the amount of free RAM in bytes.
- `fn available_memory(self: &Self) -> u64` - Returns the amount of available RAM in bytes.
- `fn used_memory(self: &Self) -> u64` - Returns the amount of used RAM in bytes.
- `fn total_swap(self: &Self) -> u64` - Returns the SWAP size in bytes.
- `fn free_swap(self: &Self) -> u64` - Returns the amount of free SWAP in bytes.
- `fn used_swap(self: &Self) -> u64` - Returns the amount of used SWAP in bytes.
- `fn cgroup_limits(self: &Self) -> Option<CGroupLimits>` - Retrieves the limits for the root cgroup (if any), otherwise it returns `None`.
- `fn uptime() -> u64` - Returns system uptime (in seconds).
- `fn boot_time() -> u64` - Returns the time (in seconds) when the system booted since UNIX epoch.
- `fn load_average() -> LoadAvg` - Returns the system load average value.
- `fn name() -> Option<String>` - Returns the system name.
- `fn kernel_version() -> Option<String>` - Returns the system's kernel version.
- `fn os_version() -> Option<String>` - Returns the system version (e.g. for macOS this will return 15.1 rather than the kernel
- `fn long_os_version() -> Option<String>` - Returns the system long os version.
- `fn distribution_id() -> String` - Returns the distribution id as defined by os-release,
- `fn distribution_id_like() -> Vec<String>` - Returns the distribution ids of operating systems that are closely
- `fn kernel_long_version() -> String` - Provides kernel version following this string format:
- `fn host_name() -> Option<String>` - Returns the system hostname based off DNS.
- `fn cpu_arch() -> String` - Returns the CPU architecture (eg. x86, amd64, aarch64, ...).
- `fn physical_core_count() -> Option<usize>` - Returns the number of physical cores on the CPU or `None` if it couldn't get it.
- `fn open_files_limit() -> Option<usize>` - Returns the (default) maximum number of open files for a process.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Default**
  - `fn default() -> System`



## sysinfo::common::system::ThreadKind

*Enum*

Enum describing the different kind of threads.

**Variants:**
- `Kernel` - Kernel thread.
- `Userland` - User thread.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## sysinfo::common::system::UpdateKind

*Enum*

This enum allows you to specify when you want the related information to be updated.

For example if you only want the [`Process::exe()`] information to be refreshed only if it's not
already set:

```no_run
use sysinfo::{ProcessesToUpdate, ProcessRefreshKind, System, UpdateKind};

let mut system = System::new();
system.refresh_processes_specifics(
    ProcessesToUpdate::All,
    true,
    ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
);
```

**Variants:**
- `Never` - Never update the related information.
- `Always` - Always update the related information.
- `OnlyIfNotSet` - Only update the related information if it was not already set at least once.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## sysinfo::common::system::get_current_pid

*Function*

Returns the pid for the current process.

`Err` is returned in case the platform isn't supported.

```no_run
use sysinfo::get_current_pid;

match get_current_pid() {
    Ok(pid) => {
        println!("current pid: {}", pid);
    }
    Err(e) => {
        println!("failed to get current pid: {}", e);
    }
}
```

```rust
fn get_current_pid() -> Result<Pid, &'static str>
```



