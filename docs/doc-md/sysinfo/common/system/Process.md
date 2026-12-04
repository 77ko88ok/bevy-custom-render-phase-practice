**sysinfo > common > system > Process**

# Module: common::system::Process

## Contents

**Functions**

- [`disk_usage`](#disk_usage) - Returns number of bytes read and written to disk.
- [`exe`](#exe) - Returns the path to the process.
- [`kill`](#kill) - Sends [`Signal::Kill`] to the process (which is the only signal supported on all supported
- [`kill_and_wait`](#kill_and_wait) - Sends [`Signal::Kill`] to the process then waits for its termination.
- [`kill_with`](#kill_with) - Sends the given `signal` to the process. If the signal doesn't exist on this platform,
- [`kill_with_and_wait`](#kill_with_and_wait) - Sends the given `signal` to the process.then waits for its termination.
- [`virtual_memory`](#virtual_memory) - Returns the virtual memory usage (in bytes).
- [`wait`](#wait) - Waits for process termination and returns its [`ExitStatus`] if it could be retrieved,

---

## sysinfo::common::system::Process::disk_usage

*Function*

Returns number of bytes read and written to disk.

⚠️ On Windows, this method actually returns **ALL** I/O read and
written bytes.

⚠️ Files might be cached in memory by your OS, meaning that reading/writing them might not
increase the `read_bytes`/`written_bytes` values. You can find more information about it
in the `proc_pid_io` manual (`man proc_pid_io` on unix platforms).

```no_run
use sysinfo::{Pid, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    let disk_usage = process.disk_usage();
    println!("read bytes   : new/total => {}/{}",
        disk_usage.read_bytes,
        disk_usage.total_read_bytes,
    );
    println!("written bytes: new/total => {}/{}",
        disk_usage.written_bytes,
        disk_usage.total_written_bytes,
    );
}
```

```rust
fn disk_usage(self: &Self) -> DiskUsage
```



## sysinfo::common::system::Process::exe

*Function*

Returns the path to the process.

```no_run
use sysinfo::{Pid, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    println!("{:?}", process.exe());
}
```

### Implementation notes

On Linux, this method will return an empty path if there
was an error trying to read `/proc/<pid>/exe`. This can
happen, for example, if the permission levels or UID namespaces
between the caller and target processes are different.

It is also the case that `cmd[0]` is _not_ usually a correct
replacement for this.
A process [may change its `cmd[0]` value](https://man7.org/linux/man-pages/man5/proc.5.html)
freely, making this an untrustworthy source of information.

```rust
fn exe(self: &Self) -> Option<&Path>
```



## sysinfo::common::system::Process::kill

*Function*

Sends [`Signal::Kill`] to the process (which is the only signal supported on all supported
platforms by this crate).

Returns `true` if the signal was sent successfully. If you want to wait for this process
to end, you can use [`Process::wait`] or directly [`Process::kill_and_wait`].

⚠️ Even if this function returns `true`, it doesn't necessarily mean that the process will
be killed. It just means that the signal was sent successfully.

⚠️ Please note that some processes might not be "killable", like if they run with higher
levels than the current process for example.

If you want to use another signal, take a look at [`Process::kill_with`].

To get the list of the supported signals on this system, use
[`SUPPORTED_SIGNALS`][crate::SUPPORTED_SIGNALS].

```no_run
use sysinfo::{Pid, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    process.kill();
}
```

```rust
fn kill(self: &Self) -> bool
```



## sysinfo::common::system::Process::kill_and_wait

*Function*

Sends [`Signal::Kill`] to the process then waits for its termination.

Internally, this method is calling [`Process::kill`] then [`Process::wait`].

⚠️ Please note that some processes might not be "killable", like if they run with higher
levels than the current process for example. In this case, this method could enter an
infinite loop.

```no_run
use sysinfo::{Pid, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    if let Err(error) = process.kill_and_wait() {
        println!("`kill_and_wait` failed: {error:?}");
    }
}
```

```rust
fn kill_and_wait(self: &Self) -> Result<Option<ExitStatus>, KillError>
```



## sysinfo::common::system::Process::kill_with

*Function*

Sends the given `signal` to the process. If the signal doesn't exist on this platform,
it'll do nothing and will return `None`. Otherwise it'll return `Some(bool)`. The boolean
value will depend on whether or not the signal was sent successfully.

If you just want to kill the process, use [`Process::kill`] directly. If you want to wait
for this process to end, you can use [`Process::wait`] or [`Process::kill_with_and_wait`].

⚠️ Please note that some processes might not be "killable", like if they run with higher
levels than the current process for example.

To get the list of the supported signals on this system, use
[`SUPPORTED_SIGNALS`][crate::SUPPORTED_SIGNALS].

```no_run
use sysinfo::{Pid, Signal, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    if process.kill_with(Signal::Kill).is_none() {
        println!("This signal isn't supported on this platform");
    }
}
```

```rust
fn kill_with(self: &Self, signal: Signal) -> Option<bool>
```



## sysinfo::common::system::Process::kill_with_and_wait

*Function*

Sends the given `signal` to the process.then waits for its termination.

Internally, this method is calling [`Process::kill_with`] then [`Process::wait`].

⚠️ Please note that some processes might not be "killable", like if they run with higher
levels than the current process for example. In this case, this method could enter an
infinite loop.

To get the list of the supported signals on this system, use
[`SUPPORTED_SIGNALS`][crate::SUPPORTED_SIGNALS].

```no_run
use sysinfo::{Pid, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    if let Err(error) = process.kill_and_wait() {
        println!("`kill_and_wait` failed: {error:?}");
    }
}
```

```rust
fn kill_with_and_wait(self: &Self, signal: Signal) -> Result<Option<ExitStatus>, KillError>
```



## sysinfo::common::system::Process::virtual_memory

*Function*

Returns the virtual memory usage (in bytes).

This method returns the [size of virtual memory], that is, the amount of memory that the
process can access, whether it is currently mapped in physical RAM or not. It includes
physical RAM, allocated but not used regions, swapped-out regions, and even memory
associated with [memory-mapped files](https://en.wikipedia.org/wiki/Memory-mapped_file).

This value has limitations though. Depending on the operating system and type of process,
this value might be a good indicator of the total memory that the process will be using over
its lifetime. However, for example, in the version 14 of macOS this value is in the order of
the hundreds of gigabytes for every process, and thus not very informative. Moreover, if a
process maps into memory a very large file, this value will increase accordingly, even if
the process is not actively using the memory.

```no_run
use sysinfo::{Pid, System};

let s = System::new_all();
if let Some(process) = s.process(Pid::from(1337)) {
    println!("{} bytes", process.virtual_memory());
}
```

[size of virtual memory]: https://en.wikipedia.org/wiki/Virtual_memory

```rust
fn virtual_memory(self: &Self) -> u64
```



## sysinfo::common::system::Process::wait

*Function*

Waits for process termination and returns its [`ExitStatus`] if it could be retrieved,
returns `None` otherwise. It means that as long as the process is alive, this method will
not return.

⚠️ On **macOS** and **FreeBSD**, if the process died and a new one took its PID, unless
you refreshed, it will wait for the new process to end.

On **Windows**, as long as we have a (internal) handle, we can always retrieve the exit
status.

On **Linux**/**Android**, we check that the start time of the PID we're waiting is the same
as the current process'. If not it means the process died and a new one got its PID.

```no_run
use sysinfo::{Pid, System};

let mut s = System::new_all();

if let Some(process) = s.process(Pid::from(1337)) {
    println!("Waiting for pid 1337");
    let exit_status = process.wait();
    println!("Pid 1337 exited with: {exit_status:?}");
}
```

```rust
fn wait(self: &Self) -> Option<ExitStatus>
```



