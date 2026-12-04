**bevy_asset > processor > log**

# Module: processor::log

## Contents

**Structs**

- [`FileTransactionLogFactory`](#filetransactionlogfactory) - A transaction log factory that uses a file as its storage.

**Enums**

- [`LogEntry`](#logentry) - An in-memory representation of a single [`ProcessorTransactionLog`] entry.
- [`LogEntryError`](#logentryerror) - An error that occurs when validating individual [`ProcessorTransactionLog`] entries.
- [`ReadLogError`](#readlogerror) - An error that occurs when reading from the [`ProcessorTransactionLog`] fails.
- [`ValidateLogError`](#validatelogerror) - An error that occurs when validating the [`ProcessorTransactionLog`] fails.

**Traits**

- [`ProcessorTransactionLog`](#processortransactionlog) - A "write ahead" logger that helps ensure asset importing is transactional.
- [`ProcessorTransactionLogFactory`](#processortransactionlogfactory) - A factory of [`ProcessorTransactionLog`] that handles the state before the log has been started.

---

## bevy_asset::processor::log::FileTransactionLogFactory

*Struct*

A transaction log factory that uses a file as its storage.

**Fields:**
- `file_path: std::path::PathBuf` - The file path that the transaction log should write to.

**Trait Implementations:**

- **ProcessorTransactionLogFactory**
  - `fn read(self: &Self) -> BoxedFuture<Result<Vec<LogEntry>, BevyError>>`
  - `fn create_new_log(self: &Self) -> BoxedFuture<Result<Box<dyn ProcessorTransactionLog>, BevyError>>`
- **Default**
  - `fn default() -> Self`



## bevy_asset::processor::log::LogEntry

*Enum*

An in-memory representation of a single [`ProcessorTransactionLog`] entry.

**Variants:**
- `BeginProcessing(crate::AssetPath<'static>)`
- `EndProcessing(crate::AssetPath<'static>)`
- `UnrecoverableError`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::processor::log::LogEntryError

*Enum*

An error that occurs when validating individual [`ProcessorTransactionLog`] entries.

**Variants:**
- `DuplicateTransaction(crate::AssetPath<'static>)` - A duplicate process asset transaction occurred for the given asset path.
- `EndedMissingTransaction(crate::AssetPath<'static>)` - A transaction was ended that never started for the given asset path.
- `UnfinishedTransaction(crate::AssetPath<'static>)` - An asset started processing but never finished at the given asset path.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_asset::processor::log::ProcessorTransactionLog

*Trait*

A "write ahead" logger that helps ensure asset importing is transactional.

Prior to processing an asset, we write to the log to indicate it has started. After processing
an asset, we write to the log to indicate it has finished. On startup, the log can be read
through [`ProcessorTransactionLogFactory`] to determine if any transactions were incomplete.

**Methods:**

- `begin_processing`: Logs the start of an asset being processed.
- `end_processing`: Logs the end of an asset being successfully processed. See
- `unrecoverable`: Logs an unrecoverable error.



## bevy_asset::processor::log::ProcessorTransactionLogFactory

*Trait*

A factory of [`ProcessorTransactionLog`] that handles the state before the log has been started.

This trait also assists in recovering from partial processing by fetching the previous state of
the transaction log.

**Methods:**

- `read`: Reads all entries in a previous transaction log if present.
- `create_new_log`: Creates a new transaction log to write to.



## bevy_asset::processor::log::ReadLogError

*Enum*

An error that occurs when reading from the [`ProcessorTransactionLog`] fails.

**Variants:**
- `InvalidLine(alloc::String)` - An invalid log line was encountered, consisting of the contained string.
- `Io(futures_io::Error)` - A file-system-based error occurred while reading the log file.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: futures_io::Error) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_asset::processor::log::ValidateLogError

*Enum*

An error that occurs when validating the [`ProcessorTransactionLog`] fails.

**Variants:**
- `UnrecoverableError` - An error that could not be recovered from. All assets will be reprocessed.
- `ReadLogError(bevy_ecs::error::BevyError)` - A [`ReadLogError`].
- `EntryErrors(alloc::vec::Vec<LogEntryError>)` - Duplicated process asset transactions occurred.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



