**windows_future > bindings**

# Module: bindings

## Contents

**Structs**

- [`AsyncActionCompletedHandler`](#asyncactioncompletedhandler)
- [`AsyncActionProgressHandler`](#asyncactionprogresshandler)
- [`AsyncActionWithProgressCompletedHandler`](#asyncactionwithprogresscompletedhandler)
- [`AsyncOperationCompletedHandler`](#asyncoperationcompletedhandler)
- [`AsyncOperationProgressHandler`](#asyncoperationprogresshandler)
- [`AsyncOperationWithProgressCompletedHandler`](#asyncoperationwithprogresscompletedhandler)
- [`AsyncStatus`](#asyncstatus)
- [`IAsyncAction`](#iasyncaction)
- [`IAsyncActionWithProgress`](#iasyncactionwithprogress)
- [`IAsyncInfo`](#iasyncinfo)
- [`IAsyncOperation`](#iasyncoperation)
- [`IAsyncOperationWithProgress`](#iasyncoperationwithprogress)

**Traits**

- [`IAsyncActionWithProgress_Impl`](#iasyncactionwithprogress_impl)
- [`IAsyncAction_Impl`](#iasyncaction_impl)
- [`IAsyncInfo_Impl`](#iasyncinfo_impl)
- [`IAsyncOperationWithProgress_Impl`](#iasyncoperationwithprogress_impl)
- [`IAsyncOperation_Impl`](#iasyncoperation_impl)

---

## windows_future::bindings::AsyncActionCompletedHandler

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn new<F>(invoke: F) -> Self`
- `fn Invoke<P0>(self: &Self, asyncinfo: P0, asyncstatus: AsyncStatus) -> windows_core::Result<()>`

**Traits:** Interface, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## windows_future::bindings::AsyncActionProgressHandler

*Struct*

**Generic Parameters:**
- TProgress

**Tuple Struct**: `()`

**Methods:**

- `fn new<F>(invoke: F) -> Self`
- `fn Invoke<P0, P1>(self: &Self, asyncinfo: P0, progressinfo: P1) -> windows_core::Result<()>`

**Traits:** Eq, Interface

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## windows_future::bindings::AsyncActionWithProgressCompletedHandler

*Struct*

**Generic Parameters:**
- TProgress

**Tuple Struct**: `()`

**Methods:**

- `fn new<F>(invoke: F) -> Self`
- `fn Invoke<P0>(self: &Self, asyncinfo: P0, asyncstatus: AsyncStatus) -> windows_core::Result<()>`

**Traits:** Interface, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_future::bindings::AsyncOperationCompletedHandler

*Struct*

**Generic Parameters:**
- TResult

**Tuple Struct**: `()`

**Methods:**

- `fn new<F>(invoke: F) -> Self`
- `fn Invoke<P0>(self: &Self, asyncinfo: P0, asyncstatus: AsyncStatus) -> windows_core::Result<()>`

**Traits:** Interface, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_future::bindings::AsyncOperationProgressHandler

*Struct*

**Generic Parameters:**
- TResult
- TProgress

**Tuple Struct**: `()`

**Methods:**

- `fn new<F>(invoke: F) -> Self`
- `fn Invoke<P0, P1>(self: &Self, asyncinfo: P0, progressinfo: P1) -> windows_core::Result<()>`

**Traits:** Interface, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_future::bindings::AsyncOperationWithProgressCompletedHandler

*Struct*

**Generic Parameters:**
- TResult
- TProgress

**Tuple Struct**: `()`

**Methods:**

- `fn new<F>(invoke: F) -> Self`
- `fn Invoke<P0>(self: &Self, asyncinfo: P0, asyncstatus: AsyncStatus) -> windows_core::Result<()>`

**Traits:** Interface, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_future::bindings::AsyncStatus

*Struct*

**Tuple Struct**: `(i32)`

**Methods:**


**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## windows_future::bindings::IAsyncAction

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn spawn<F>(f: F) -> Self` - Creates an `IAsyncAction` that waits for the closure to execute on the Windows thread pool.
- `fn ready(result: Result<()>) -> Self` - Creates an `IAsyncAction` that is immediately ready with a value.
- `fn when<F>(self: &Self, op: F) -> Result<()>` - Calls `op(result)` when the `IAsyncAction` completes.
- `fn join(self: &Self) -> Result<()>` - Waits for the `IAsyncAction` to finish.
- `fn SetCompleted<P0>(self: &Self, handler: P0) -> windows_core::Result<()>`
- `fn Completed(self: &Self) -> windows_core::Result<AsyncActionCompletedHandler>`
- `fn GetResults(self: &Self) -> windows_core::Result<()>`
- `fn Id(self: &Self) -> windows_core::Result<u32>`
- `fn Status(self: &Self) -> windows_core::Result<AsyncStatus>`
- `fn ErrorCode(self: &Self) -> windows_core::Result<windows_core::HRESULT>`
- `fn Cancel(self: &Self) -> windows_core::Result<()>`
- `fn Close(self: &Self) -> windows_core::Result<()>`

**Traits:** CanInto, Sync, CanInto, Interface, Eq, Send, CanInto

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::core::fmt::Formatter) -> core::fmt::Result`
- **IntoFuture**
  - `fn into_future(self: Self) -> <Self as >::IntoFuture`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_future::bindings::IAsyncActionWithProgress

*Struct*

**Generic Parameters:**
- TProgress

**Tuple Struct**: `()`

**Methods:**

- `fn spawn<F>(f: F) -> Self` - Creates an `IAsyncActionWithProgress<P>` that waits for the closure to execute on the Windows thread pool.
- `fn ready(result: Result<()>) -> Self` - Creates an `IAsyncActionWithProgress<P>` that is immediately ready with a value.
- `fn when<F>(self: &Self, op: F) -> Result<()>` - Calls `op(result)` when the `IAsyncActionWithProgress<P>` completes.
- `fn join(self: &Self) -> Result<()>` - Waits for the `IAsyncActionWithProgress<P>` to finish.
- `fn SetProgress<P0>(self: &Self, handler: P0) -> windows_core::Result<()>`
- `fn Progress(self: &Self) -> windows_core::Result<AsyncActionProgressHandler<TProgress>>`
- `fn SetCompleted<P0>(self: &Self, handler: P0) -> windows_core::Result<()>`
- `fn Completed(self: &Self) -> windows_core::Result<AsyncActionWithProgressCompletedHandler<TProgress>>`
- `fn GetResults(self: &Self) -> windows_core::Result<()>`
- `fn Id(self: &Self) -> windows_core::Result<u32>`
- `fn Status(self: &Self) -> windows_core::Result<AsyncStatus>`
- `fn ErrorCode(self: &Self) -> windows_core::Result<windows_core::HRESULT>`
- `fn Cancel(self: &Self) -> windows_core::Result<()>`
- `fn Close(self: &Self) -> windows_core::Result<()>`

**Traits:** CanInto, Eq, Sync, CanInto, Interface, CanInto, Send

**Trait Implementations:**

- **IntoFuture**
  - `fn into_future(self: Self) -> <Self as >::IntoFuture`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_future::bindings::IAsyncActionWithProgress_Impl

*Trait*

**Methods:**

- `SetProgress`
- `Progress`
- `SetCompleted`
- `Completed`
- `GetResults`



## windows_future::bindings::IAsyncAction_Impl

*Trait*

**Methods:**

- `SetCompleted`
- `Completed`
- `GetResults`



## windows_future::bindings::IAsyncInfo

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Id(self: &Self) -> windows_core::Result<u32>`
- `fn Status(self: &Self) -> windows_core::Result<AsyncStatus>`
- `fn ErrorCode(self: &Self) -> windows_core::Result<windows_core::HRESULT>`
- `fn Cancel(self: &Self) -> windows_core::Result<()>`
- `fn Close(self: &Self) -> windows_core::Result<()>`

**Traits:** Interface, Eq, CanInto, CanInto

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut ::core::fmt::Formatter) -> core::fmt::Result`



## windows_future::bindings::IAsyncInfo_Impl

*Trait*

**Methods:**

- `Id`
- `Status`
- `ErrorCode`
- `Cancel`
- `Close`



## windows_future::bindings::IAsyncOperation

*Struct*

**Generic Parameters:**
- TResult

**Tuple Struct**: `()`

**Methods:**

- `fn spawn<F>(f: F) -> Self` - Creates an `IAsyncOperation<T>` that waits for the closure to execute on the Windows thread pool.
- `fn ready(result: Result<T>) -> Self` - Creates an `IAsyncOperation<T>` that is immediately ready with a value.
- `fn when<F>(self: &Self, op: F) -> Result<()>` - Calls `op(result)` when the `IAsyncOperation<T>` completes.
- `fn join(self: &Self) -> Result<T>` - Waits for the `IAsyncOperation<T>` to finish.
- `fn SetCompleted<P0>(self: &Self, handler: P0) -> windows_core::Result<()>`
- `fn Completed(self: &Self) -> windows_core::Result<AsyncOperationCompletedHandler<TResult>>`
- `fn GetResults(self: &Self) -> windows_core::Result<TResult>`
- `fn Id(self: &Self) -> windows_core::Result<u32>`
- `fn Status(self: &Self) -> windows_core::Result<AsyncStatus>`
- `fn ErrorCode(self: &Self) -> windows_core::Result<windows_core::HRESULT>`
- `fn Cancel(self: &Self) -> windows_core::Result<()>`
- `fn Close(self: &Self) -> windows_core::Result<()>`

**Traits:** Sync, Interface, CanInto, Send, CanInto, CanInto, Eq

**Trait Implementations:**

- **IntoFuture**
  - `fn into_future(self: Self) -> <Self as >::IntoFuture`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_future::bindings::IAsyncOperationWithProgress

*Struct*

**Generic Parameters:**
- TResult
- TProgress

**Tuple Struct**: `()`

**Methods:**

- `fn spawn<F>(f: F) -> Self` - Creates an `IAsyncOperationWithProgress<T, P>` that waits for the closure to execute on the Windows thread pool.
- `fn ready(result: Result<T>) -> Self` - Creates an `IAsyncOperationWithProgress<T, P>` that is immediately ready with a value.
- `fn when<F>(self: &Self, op: F) -> Result<()>` - Calls `op(result)` when the `IAsyncOperationWithProgress<T, P>` completes.
- `fn join(self: &Self) -> Result<T>` - Waits for the `IAsyncOperationWithProgress<T, P>` to finish.
- `fn SetProgress<P0>(self: &Self, handler: P0) -> windows_core::Result<()>`
- `fn Progress(self: &Self) -> windows_core::Result<AsyncOperationProgressHandler<TResult, TProgress>>`
- `fn SetCompleted<P0>(self: &Self, handler: P0) -> windows_core::Result<()>`
- `fn Completed(self: &Self) -> windows_core::Result<AsyncOperationWithProgressCompletedHandler<TResult, TProgress>>`
- `fn GetResults(self: &Self) -> windows_core::Result<TResult>`
- `fn Id(self: &Self) -> windows_core::Result<u32>`
- `fn Status(self: &Self) -> windows_core::Result<AsyncStatus>`
- `fn ErrorCode(self: &Self) -> windows_core::Result<windows_core::HRESULT>`
- `fn Cancel(self: &Self) -> windows_core::Result<()>`
- `fn Close(self: &Self) -> windows_core::Result<()>`

**Traits:** CanInto, Send, CanInto, Eq, CanInto, Sync, Interface

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoFuture**
  - `fn into_future(self: Self) -> <Self as >::IntoFuture`



## windows_future::bindings::IAsyncOperationWithProgress_Impl

*Trait*

**Methods:**

- `SetProgress`
- `Progress`
- `SetCompleted`
- `Completed`
- `GetResults`



## windows_future::bindings::IAsyncOperation_Impl

*Trait*

**Methods:**

- `SetCompleted`
- `Completed`
- `GetResults`



