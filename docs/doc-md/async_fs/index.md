# async_fs

Async filesystem primitives.

This crate is an async version of [`std::fs`].

# Implementation

This crate uses [`blocking`] to offload blocking I/O onto a thread pool.

[`blocking`]: https://docs.rs/blocking

# Examples

Create a new file and write some bytes to it:

```no_run
use async_fs::File;
use futures_lite::io::AsyncWriteExt;

# futures_lite::future::block_on(async {
let mut file = File::create("a.txt").await?;
file.write_all(b"Hello, world!").await?;
file.flush().await?;
# std::io::Result::Ok(()) });
```

## Modules

### [`async_fs`](async_fs.md)

*1 module, 17 functions, 5 structs*

### [`DirBuilder`](DirBuilder.md)

*1 function*

### [`File`](File.md)

*2 functions*

### [`OpenOptions`](OpenOptions.md)

*7 functions*

### [`windows`](windows.md)

*1 trait, 2 functions*

