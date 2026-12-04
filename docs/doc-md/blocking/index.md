# blocking

A thread pool for isolating blocking I/O in async programs.

Sometimes there's no way to avoid blocking I/O. Consider files or stdin, which have weak async
support on modern operating systems. While [IOCP], [AIO], and [io_uring] are possible
solutions, they're not always available or ideal.

Since blocking is not allowed inside futures, we must move blocking I/O onto a special thread
pool provided by this crate. The pool dynamically spawns and stops threads depending on the
current number of running I/O jobs.

Note that there is a limit on the number of active threads. Once that limit is hit, a running
job has to finish before others get a chance to run. When a thread is idle, it waits for the
next job or shuts down after a certain timeout.

The default number of threads (set to 500) can be altered by setting `BLOCKING_MAX_THREADS` environment
variable with value between 1 and 10000. This can also be set, at runtime, via the
[`set_max_blocking_threads`] function.

[IOCP]: https://en.wikipedia.org/wiki/Input/output_completion_port
[AIO]: http://man7.org/linux/man-pages/man2/io_submit.2.html
[io_uring]: https://lwn.net/Articles/776703

# Examples

Read the contents of a file:

```no_run
use blocking::unblock;
use std::fs;

# futures_lite::future::block_on(async {
let contents = unblock(|| fs::read_to_string("file.txt")).await?;
println!("{}", contents);
# std::io::Result::Ok(()) });
```

Read a file and pipe its contents to stdout:

```no_run
use blocking::{unblock, Unblock};
use futures_lite::io;
use std::fs::File;

# futures_lite::future::block_on(async {
let input = unblock(|| File::open("file.txt")).await?;
let input = Unblock::new(input);
let mut output = Unblock::new(std::io::stdout());

io::copy(input, &mut output).await?;
# std::io::Result::Ok(()) });
```

Iterate over the contents of a directory:

```no_run
use blocking::Unblock;
use futures_lite::prelude::*;
use std::fs;

# futures_lite::future::block_on(async {
let mut dir = Unblock::new(fs::read_dir(".")?);
while let Some(item) = dir.next().await {
    println!("{}", item?.file_name().to_string_lossy());
}
# std::io::Result::Ok(()) });
```

Spawn a process:

```no_run
use blocking::unblock;
use std::process::Command;

# futures_lite::future::block_on(async {
let out = unblock(|| Command::new("dir").output()).await?;
# std::io::Result::Ok(()) });
```

## Modules

### [`blocking`](blocking.md)

*1 struct, 2 functions*

### [`Unblock`](Unblock.md)

*1 function*

