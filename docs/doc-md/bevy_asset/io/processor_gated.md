**bevy_asset > io > processor_gated**

# Module: io::processor_gated

## Contents

**Structs**

- [`TransactionLockedReader`](#transactionlockedreader) - An [`AsyncRead`] impl that will hold its asset's transaction lock until [`TransactionLockedReader`] is dropped.

---

## bevy_asset::io::processor_gated::TransactionLockedReader

*Struct*

An [`AsyncRead`] impl that will hold its asset's transaction lock until [`TransactionLockedReader`] is dropped.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **AsyncRead**
  - `fn poll_read(self: Pin<& mut Self>, cx: & mut core::task::Context, buf: & mut [u8]) -> Poll<futures_io::Result<usize>>`
- **Reader**
  - `fn read_to_end<'a>(self: &'a  mut Self, buf: &'a  mut Vec<u8>) -> stackfuture::StackFuture<'a, std::io::Result<usize>, { super::STACK_FUTURE_SIZE }>`
  - `fn seekable(self: & mut Self) -> Result<& mut dyn SeekableReader, ReaderNotSeekableError>`



