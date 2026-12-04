**libc > windows**

# Module: windows

## Contents

**Structs**

- [`FILE`](#file) - This is an extern type ("opaque" or "incomplete" type in C).
- [`fpos_t`](#fpos_t) - This is an extern type ("opaque" or "incomplete" type in C).
- [`sockaddr`](#sockaddr)
- [`stat`](#stat)
- [`timespec`](#timespec)
- [`timeval`](#timeval)
- [`timezone`](#timezone) - This is an extern type ("opaque" or "incomplete" type in C).
- [`tm`](#tm)
- [`utimbuf`](#utimbuf)

**Functions**

- [`_exit`](#_exit)
- [`_msize`](#_msize)
- [`abort`](#abort)
- [`abs`](#abs)
- [`accept`](#accept)
- [`access`](#access)
- [`aligned_free`](#aligned_free)
- [`aligned_malloc`](#aligned_malloc)
- [`aligned_realloc`](#aligned_realloc)
- [`atexit`](#atexit)
- [`atof`](#atof)
- [`atoi`](#atoi)
- [`atol`](#atol)
- [`atoll`](#atoll)
- [`bind`](#bind)
- [`calloc`](#calloc)
- [`chdir`](#chdir)
- [`chmod`](#chmod)
- [`clock`](#clock)
- [`close`](#close)
- [`commit`](#commit)
- [`connect`](#connect)
- [`creat`](#creat)
- [`ctime`](#ctime)
- [`difftime`](#difftime)
- [`dup`](#dup)
- [`dup2`](#dup2)
- [`execl`](#execl)
- [`execle`](#execle)
- [`execlp`](#execlp)
- [`execlpe`](#execlpe)
- [`execv`](#execv)
- [`execve`](#execve)
- [`execvp`](#execvp)
- [`execvpe`](#execvpe)
- [`exit`](#exit)
- [`fclose`](#fclose)
- [`fdopen`](#fdopen)
- [`feof`](#feof)
- [`ferror`](#ferror)
- [`fflush`](#fflush)
- [`fgetc`](#fgetc)
- [`fgetpos`](#fgetpos)
- [`fgets`](#fgets)
- [`fileno`](#fileno)
- [`fopen`](#fopen)
- [`fprintf`](#fprintf)
- [`fputc`](#fputc)
- [`fputs`](#fputs)
- [`fread`](#fread)
- [`free`](#free)
- [`freopen`](#freopen)
- [`fscanf`](#fscanf)
- [`fseek`](#fseek)
- [`fsetpos`](#fsetpos)
- [`fstat`](#fstat)
- [`ftell`](#ftell)
- [`fwrite`](#fwrite)
- [`get_daylight`](#get_daylight)
- [`get_dstbias`](#get_dstbias)
- [`get_osfhandle`](#get_osfhandle)
- [`get_timezone`](#get_timezone)
- [`get_tzname`](#get_tzname)
- [`getchar`](#getchar)
- [`getcwd`](#getcwd)
- [`getenv`](#getenv)
- [`getpeername`](#getpeername)
- [`getpid`](#getpid)
- [`getsockname`](#getsockname)
- [`getsockopt`](#getsockopt)
- [`gmtime_s`](#gmtime_s)
- [`isalnum`](#isalnum)
- [`isalpha`](#isalpha)
- [`isatty`](#isatty)
- [`isblank`](#isblank)
- [`iscntrl`](#iscntrl)
- [`isdigit`](#isdigit)
- [`isgraph`](#isgraph)
- [`islower`](#islower)
- [`isprint`](#isprint)
- [`ispunct`](#ispunct)
- [`isspace`](#isspace)
- [`isupper`](#isupper)
- [`isxdigit`](#isxdigit)
- [`labs`](#labs)
- [`listen`](#listen)
- [`localtime_s`](#localtime_s)
- [`lseek`](#lseek)
- [`lseek64`](#lseek64)
- [`malloc`](#malloc)
- [`memchr`](#memchr)
- [`memcmp`](#memcmp)
- [`memcpy`](#memcpy)
- [`memmove`](#memmove)
- [`memset`](#memset)
- [`mkdir`](#mkdir)
- [`open`](#open)
- [`open_osfhandle`](#open_osfhandle)
- [`pclose`](#pclose)
- [`perror`](#perror)
- [`pipe`](#pipe)
- [`popen`](#popen)
- [`printf`](#printf)
- [`putchar`](#putchar)
- [`putenv`](#putenv)
- [`putenv_s`](#putenv_s)
- [`puts`](#puts)
- [`qsort`](#qsort)
- [`qsort_s`](#qsort_s)
- [`raise`](#raise)
- [`rand`](#rand)
- [`read`](#read)
- [`realloc`](#realloc)
- [`recvfrom`](#recvfrom)
- [`remove`](#remove)
- [`rename`](#rename)
- [`rewind`](#rewind)
- [`rmdir`](#rmdir)
- [`scanf`](#scanf)
- [`sendto`](#sendto)
- [`setbuf`](#setbuf)
- [`setlocale`](#setlocale)
- [`setsockopt`](#setsockopt)
- [`setvbuf`](#setvbuf)
- [`signal`](#signal)
- [`snprintf`](#snprintf)
- [`socket`](#socket)
- [`sprintf`](#sprintf)
- [`srand`](#srand)
- [`sscanf`](#sscanf)
- [`stat`](#stat)
- [`strcat`](#strcat)
- [`strchr`](#strchr)
- [`strcmp`](#strcmp)
- [`strcoll`](#strcoll)
- [`strcpy`](#strcpy)
- [`strcspn`](#strcspn)
- [`strdup`](#strdup)
- [`strerror`](#strerror)
- [`strlen`](#strlen)
- [`strncat`](#strncat)
- [`strncmp`](#strncmp)
- [`strncpy`](#strncpy)
- [`strnlen`](#strnlen)
- [`strpbrk`](#strpbrk)
- [`strrchr`](#strrchr)
- [`strspn`](#strspn)
- [`strstr`](#strstr)
- [`strtod`](#strtod)
- [`strtof`](#strtof)
- [`strtok`](#strtok)
- [`strtol`](#strtol)
- [`strtoll`](#strtoll)
- [`strtoul`](#strtoul)
- [`strtoull`](#strtoull)
- [`strxfrm`](#strxfrm)
- [`system`](#system)
- [`time`](#time)
- [`tmpfile`](#tmpfile)
- [`tolower`](#tolower)
- [`toupper`](#toupper)
- [`tzset`](#tzset)
- [`ungetc`](#ungetc)
- [`unlink`](#unlink)
- [`wchmod`](#wchmod)
- [`wcslen`](#wcslen)
- [`wcsnlen`](#wcsnlen)
- [`wcstombs`](#wcstombs)
- [`wexecl`](#wexecl)
- [`wexecle`](#wexecle)
- [`wexeclp`](#wexeclp)
- [`wexeclpe`](#wexeclpe)
- [`wexecv`](#wexecv)
- [`wexecve`](#wexecve)
- [`wexecvp`](#wexecvp)
- [`wexecvpe`](#wexecvpe)
- [`wopen`](#wopen)
- [`wputenv`](#wputenv)
- [`wputenv_s`](#wputenv_s)
- [`write`](#write)
- [`wrmdir`](#wrmdir)
- [`wsetlocale`](#wsetlocale)
- [`wstat`](#wstat)
- [`wutime`](#wutime)

**Constants**

- [`BUFSIZ`](#bufsiz)
- [`E2BIG`](#e2big)
- [`EACCES`](#eacces)
- [`EADDRINUSE`](#eaddrinuse)
- [`EADDRNOTAVAIL`](#eaddrnotavail)
- [`EAFNOSUPPORT`](#eafnosupport)
- [`EAGAIN`](#eagain)
- [`EALREADY`](#ealready)
- [`EBADF`](#ebadf)
- [`EBADMSG`](#ebadmsg)
- [`EBUSY`](#ebusy)
- [`ECANCELED`](#ecanceled)
- [`ECHILD`](#echild)
- [`ECONNABORTED`](#econnaborted)
- [`ECONNREFUSED`](#econnrefused)
- [`ECONNRESET`](#econnreset)
- [`EDEADLK`](#edeadlk)
- [`EDEADLOCK`](#edeadlock)
- [`EDESTADDRREQ`](#edestaddrreq)
- [`EDOM`](#edom)
- [`EEXIST`](#eexist)
- [`EFAULT`](#efault)
- [`EFBIG`](#efbig)
- [`EHOSTUNREACH`](#ehostunreach)
- [`EIDRM`](#eidrm)
- [`EILSEQ`](#eilseq)
- [`EINPROGRESS`](#einprogress)
- [`EINTR`](#eintr)
- [`EINVAL`](#einval)
- [`EIO`](#eio)
- [`EISCONN`](#eisconn)
- [`EISDIR`](#eisdir)
- [`ELOOP`](#eloop)
- [`EMFILE`](#emfile)
- [`EMLINK`](#emlink)
- [`EMSGSIZE`](#emsgsize)
- [`ENAMETOOLONG`](#enametoolong)
- [`ENETDOWN`](#enetdown)
- [`ENETRESET`](#enetreset)
- [`ENETUNREACH`](#enetunreach)
- [`ENFILE`](#enfile)
- [`ENOBUFS`](#enobufs)
- [`ENODATA`](#enodata)
- [`ENODEV`](#enodev)
- [`ENOENT`](#enoent)
- [`ENOEXEC`](#enoexec)
- [`ENOLCK`](#enolck)
- [`ENOLINK`](#enolink)
- [`ENOMEM`](#enomem)
- [`ENOMSG`](#enomsg)
- [`ENOPROTOOPT`](#enoprotoopt)
- [`ENOSPC`](#enospc)
- [`ENOSR`](#enosr)
- [`ENOSTR`](#enostr)
- [`ENOSYS`](#enosys)
- [`ENOTCONN`](#enotconn)
- [`ENOTDIR`](#enotdir)
- [`ENOTEMPTY`](#enotempty)
- [`ENOTRECOVERABLE`](#enotrecoverable)
- [`ENOTSOCK`](#enotsock)
- [`ENOTSUP`](#enotsup)
- [`ENOTTY`](#enotty)
- [`ENXIO`](#enxio)
- [`EOF`](#eof)
- [`EOPNOTSUPP`](#eopnotsupp)
- [`EOVERFLOW`](#eoverflow)
- [`EOWNERDEAD`](#eownerdead)
- [`EPERM`](#eperm)
- [`EPIPE`](#epipe)
- [`EPROTO`](#eproto)
- [`EPROTONOSUPPORT`](#eprotonosupport)
- [`EPROTOTYPE`](#eprototype)
- [`ERANGE`](#erange)
- [`EROFS`](#erofs)
- [`ESPIPE`](#espipe)
- [`ESRCH`](#esrch)
- [`ETIME`](#etime)
- [`ETIMEDOUT`](#etimedout)
- [`ETXTBSY`](#etxtbsy)
- [`EWOULDBLOCK`](#ewouldblock)
- [`EXDEV`](#exdev)
- [`EXIT_FAILURE`](#exit_failure)
- [`EXIT_SUCCESS`](#exit_success)
- [`FILENAME_MAX`](#filename_max)
- [`FOPEN_MAX`](#fopen_max)
- [`INT_MAX`](#int_max)
- [`INT_MIN`](#int_min)
- [`LC_ALL`](#lc_all)
- [`LC_COLLATE`](#lc_collate)
- [`LC_CTYPE`](#lc_ctype)
- [`LC_MONETARY`](#lc_monetary)
- [`LC_NUMERIC`](#lc_numeric)
- [`LC_TIME`](#lc_time)
- [`L_tmpnam`](#l_tmpnam)
- [`NSIG`](#nsig)
- [`O_APPEND`](#o_append)
- [`O_BINARY`](#o_binary)
- [`O_CREAT`](#o_creat)
- [`O_EXCL`](#o_excl)
- [`O_NOINHERIT`](#o_noinherit)
- [`O_RANDOM`](#o_random)
- [`O_RAW`](#o_raw)
- [`O_RDONLY`](#o_rdonly)
- [`O_RDWR`](#o_rdwr)
- [`O_SEQUENTIAL`](#o_sequential)
- [`O_TEMPORARY`](#o_temporary)
- [`O_TEXT`](#o_text)
- [`O_TRUNC`](#o_trunc)
- [`O_WRONLY`](#o_wronly)
- [`RAND_MAX`](#rand_max)
- [`SEEK_CUR`](#seek_cur)
- [`SEEK_END`](#seek_end)
- [`SEEK_SET`](#seek_set)
- [`SIGABRT`](#sigabrt)
- [`SIGFPE`](#sigfpe)
- [`SIGILL`](#sigill)
- [`SIGINT`](#sigint)
- [`SIGSEGV`](#sigsegv)
- [`SIGTERM`](#sigterm)
- [`SIG_ACK`](#sig_ack)
- [`SIG_DFL`](#sig_dfl)
- [`SIG_ERR`](#sig_err)
- [`SIG_GET`](#sig_get)
- [`SIG_IGN`](#sig_ign)
- [`SIG_SGE`](#sig_sge)
- [`STRUNCATE`](#struncate)
- [`S_IEXEC`](#s_iexec)
- [`S_IFCHR`](#s_ifchr)
- [`S_IFDIR`](#s_ifdir)
- [`S_IFMT`](#s_ifmt)
- [`S_IFREG`](#s_ifreg)
- [`S_IREAD`](#s_iread)
- [`S_IWRITE`](#s_iwrite)
- [`TMP_MAX`](#tmp_max)
- [`_IOFBF`](#_iofbf)
- [`_IOLBF`](#_iolbf)
- [`_IONBF`](#_ionbf)
- [`_O_OBTAIN_DIR`](#_o_obtain_dir)
- [`_O_SHORT_LIVED`](#_o_short_lived)
- [`_O_U16TEXT`](#_o_u16text)
- [`_O_U8TEXT`](#_o_u8text)
- [`_O_WTEXT`](#_o_wtext)

**Type Aliases**

- [`SOCKET`](#socket)
- [`clock_t`](#clock_t)
- [`dev_t`](#dev_t)
- [`errno_t`](#errno_t)
- [`ino_t`](#ino_t)
- [`intmax_t`](#intmax_t)
- [`intptr_t`](#intptr_t)
- [`off_t`](#off_t)
- [`ptrdiff_t`](#ptrdiff_t)
- [`sighandler_t`](#sighandler_t)
- [`size_t`](#size_t)
- [`ssize_t`](#ssize_t)
- [`time64_t`](#time64_t)
- [`time_t`](#time_t)
- [`uintmax_t`](#uintmax_t)
- [`uintptr_t`](#uintptr_t)
- [`wchar_t`](#wchar_t)

---

## libc::windows::BUFSIZ

*Constant*: `c_uint`



## libc::windows::E2BIG

*Constant*: `c_int`



## libc::windows::EACCES

*Constant*: `c_int`



## libc::windows::EADDRINUSE

*Constant*: `c_int`



## libc::windows::EADDRNOTAVAIL

*Constant*: `c_int`



## libc::windows::EAFNOSUPPORT

*Constant*: `c_int`



## libc::windows::EAGAIN

*Constant*: `c_int`



## libc::windows::EALREADY

*Constant*: `c_int`



## libc::windows::EBADF

*Constant*: `c_int`



## libc::windows::EBADMSG

*Constant*: `c_int`



## libc::windows::EBUSY

*Constant*: `c_int`



## libc::windows::ECANCELED

*Constant*: `c_int`



## libc::windows::ECHILD

*Constant*: `c_int`



## libc::windows::ECONNABORTED

*Constant*: `c_int`



## libc::windows::ECONNREFUSED

*Constant*: `c_int`



## libc::windows::ECONNRESET

*Constant*: `c_int`



## libc::windows::EDEADLK

*Constant*: `c_int`



## libc::windows::EDEADLOCK

*Constant*: `c_int`



## libc::windows::EDESTADDRREQ

*Constant*: `c_int`



## libc::windows::EDOM

*Constant*: `c_int`



## libc::windows::EEXIST

*Constant*: `c_int`



## libc::windows::EFAULT

*Constant*: `c_int`



## libc::windows::EFBIG

*Constant*: `c_int`



## libc::windows::EHOSTUNREACH

*Constant*: `c_int`



## libc::windows::EIDRM

*Constant*: `c_int`



## libc::windows::EILSEQ

*Constant*: `c_int`



## libc::windows::EINPROGRESS

*Constant*: `c_int`



## libc::windows::EINTR

*Constant*: `c_int`



## libc::windows::EINVAL

*Constant*: `c_int`



## libc::windows::EIO

*Constant*: `c_int`



## libc::windows::EISCONN

*Constant*: `c_int`



## libc::windows::EISDIR

*Constant*: `c_int`



## libc::windows::ELOOP

*Constant*: `c_int`



## libc::windows::EMFILE

*Constant*: `c_int`



## libc::windows::EMLINK

*Constant*: `c_int`



## libc::windows::EMSGSIZE

*Constant*: `c_int`



## libc::windows::ENAMETOOLONG

*Constant*: `c_int`



## libc::windows::ENETDOWN

*Constant*: `c_int`



## libc::windows::ENETRESET

*Constant*: `c_int`



## libc::windows::ENETUNREACH

*Constant*: `c_int`



## libc::windows::ENFILE

*Constant*: `c_int`



## libc::windows::ENOBUFS

*Constant*: `c_int`



## libc::windows::ENODATA

*Constant*: `c_int`



## libc::windows::ENODEV

*Constant*: `c_int`



## libc::windows::ENOENT

*Constant*: `c_int`



## libc::windows::ENOEXEC

*Constant*: `c_int`



## libc::windows::ENOLCK

*Constant*: `c_int`



## libc::windows::ENOLINK

*Constant*: `c_int`



## libc::windows::ENOMEM

*Constant*: `c_int`



## libc::windows::ENOMSG

*Constant*: `c_int`



## libc::windows::ENOPROTOOPT

*Constant*: `c_int`



## libc::windows::ENOSPC

*Constant*: `c_int`



## libc::windows::ENOSR

*Constant*: `c_int`



## libc::windows::ENOSTR

*Constant*: `c_int`



## libc::windows::ENOSYS

*Constant*: `c_int`



## libc::windows::ENOTCONN

*Constant*: `c_int`



## libc::windows::ENOTDIR

*Constant*: `c_int`



## libc::windows::ENOTEMPTY

*Constant*: `c_int`



## libc::windows::ENOTRECOVERABLE

*Constant*: `c_int`



## libc::windows::ENOTSOCK

*Constant*: `c_int`



## libc::windows::ENOTSUP

*Constant*: `c_int`



## libc::windows::ENOTTY

*Constant*: `c_int`



## libc::windows::ENXIO

*Constant*: `c_int`



## libc::windows::EOF

*Constant*: `c_int`



## libc::windows::EOPNOTSUPP

*Constant*: `c_int`



## libc::windows::EOVERFLOW

*Constant*: `c_int`



## libc::windows::EOWNERDEAD

*Constant*: `c_int`



## libc::windows::EPERM

*Constant*: `c_int`



## libc::windows::EPIPE

*Constant*: `c_int`



## libc::windows::EPROTO

*Constant*: `c_int`



## libc::windows::EPROTONOSUPPORT

*Constant*: `c_int`



## libc::windows::EPROTOTYPE

*Constant*: `c_int`



## libc::windows::ERANGE

*Constant*: `c_int`



## libc::windows::EROFS

*Constant*: `c_int`



## libc::windows::ESPIPE

*Constant*: `c_int`



## libc::windows::ESRCH

*Constant*: `c_int`



## libc::windows::ETIME

*Constant*: `c_int`



## libc::windows::ETIMEDOUT

*Constant*: `c_int`



## libc::windows::ETXTBSY

*Constant*: `c_int`



## libc::windows::EWOULDBLOCK

*Constant*: `c_int`



## libc::windows::EXDEV

*Constant*: `c_int`



## libc::windows::EXIT_FAILURE

*Constant*: `c_int`



## libc::windows::EXIT_SUCCESS

*Constant*: `c_int`



## libc::windows::FILE

*Struct*

This is an extern type ("opaque" or "incomplete" type in C).

<div class="warning">
This type's current representation allows inspecting some properties, such as via
<code>size_of</code>, and it is technically possible to construct the type within
<code>MaybeUninit</code>, However, this <strong>MUST NOT</strong> be relied upon
because a future version of <code>libc</code> may switch to a proper
<a href="https://rust-lang.github.io/rfcs/1861-extern-types.html">extern type</a>
representation when available.
</div>

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## libc::windows::FILENAME_MAX

*Constant*: `c_uint`



## libc::windows::FOPEN_MAX

*Constant*: `c_uint`



## libc::windows::INT_MAX

*Constant*: `c_int`



## libc::windows::INT_MIN

*Constant*: `c_int`



## libc::windows::LC_ALL

*Constant*: `c_int`



## libc::windows::LC_COLLATE

*Constant*: `c_int`



## libc::windows::LC_CTYPE

*Constant*: `c_int`



## libc::windows::LC_MONETARY

*Constant*: `c_int`



## libc::windows::LC_NUMERIC

*Constant*: `c_int`



## libc::windows::LC_TIME

*Constant*: `c_int`



## libc::windows::L_tmpnam

*Constant*: `c_uint`



## libc::windows::NSIG

*Constant*: `c_int`



## libc::windows::O_APPEND

*Constant*: `c_int`



## libc::windows::O_BINARY

*Constant*: `c_int`



## libc::windows::O_CREAT

*Constant*: `c_int`



## libc::windows::O_EXCL

*Constant*: `c_int`



## libc::windows::O_NOINHERIT

*Constant*: `c_int`



## libc::windows::O_RANDOM

*Constant*: `c_int`



## libc::windows::O_RAW

*Constant*: `c_int`



## libc::windows::O_RDONLY

*Constant*: `c_int`



## libc::windows::O_RDWR

*Constant*: `c_int`



## libc::windows::O_SEQUENTIAL

*Constant*: `c_int`



## libc::windows::O_TEMPORARY

*Constant*: `c_int`



## libc::windows::O_TEXT

*Constant*: `c_int`



## libc::windows::O_TRUNC

*Constant*: `c_int`



## libc::windows::O_WRONLY

*Constant*: `c_int`



## libc::windows::RAND_MAX

*Constant*: `c_int`



## libc::windows::SEEK_CUR

*Constant*: `c_int`



## libc::windows::SEEK_END

*Constant*: `c_int`



## libc::windows::SEEK_SET

*Constant*: `c_int`



## libc::windows::SIGABRT

*Constant*: `c_int`



## libc::windows::SIGFPE

*Constant*: `c_int`



## libc::windows::SIGILL

*Constant*: `c_int`



## libc::windows::SIGINT

*Constant*: `c_int`



## libc::windows::SIGSEGV

*Constant*: `c_int`



## libc::windows::SIGTERM

*Constant*: `c_int`



## libc::windows::SIG_ACK

*Constant*: `crate::sighandler_t`



## libc::windows::SIG_DFL

*Constant*: `crate::sighandler_t`



## libc::windows::SIG_ERR

*Constant*: `c_int`



## libc::windows::SIG_GET

*Constant*: `crate::sighandler_t`



## libc::windows::SIG_IGN

*Constant*: `crate::sighandler_t`



## libc::windows::SIG_SGE

*Constant*: `crate::sighandler_t`



## libc::windows::SOCKET

*Type Alias*: `crate::uintptr_t`



## libc::windows::STRUNCATE

*Constant*: `c_int`



## libc::windows::S_IEXEC

*Constant*: `c_int`



## libc::windows::S_IFCHR

*Constant*: `c_int`



## libc::windows::S_IFDIR

*Constant*: `c_int`



## libc::windows::S_IFMT

*Constant*: `c_int`



## libc::windows::S_IFREG

*Constant*: `c_int`



## libc::windows::S_IREAD

*Constant*: `c_int`



## libc::windows::S_IWRITE

*Constant*: `c_int`



## libc::windows::TMP_MAX

*Constant*: `c_uint`



## libc::windows::_IOFBF

*Constant*: `c_int`



## libc::windows::_IOLBF

*Constant*: `c_int`



## libc::windows::_IONBF

*Constant*: `c_int`



## libc::windows::_O_OBTAIN_DIR

*Constant*: `c_int`



## libc::windows::_O_SHORT_LIVED

*Constant*: `c_int`



## libc::windows::_O_U16TEXT

*Constant*: `c_int`



## libc::windows::_O_U8TEXT

*Constant*: `c_int`



## libc::windows::_O_WTEXT

*Constant*: `c_int`



## libc::windows::_exit

*Function*

```rust
fn _exit(status: c_int) -> never
```



## libc::windows::_msize

*Function*

```rust
fn _msize(p: *mut c_void) -> size_t
```



## libc::windows::abort

*Function*

```rust
fn abort() -> never
```



## libc::windows::abs

*Function*

```rust
fn abs(i: c_int) -> c_int
```



## libc::windows::accept

*Function*

```rust
fn accept(s: SOCKET, addr: *mut crate::sockaddr, addrlen: *mut c_int) -> SOCKET
```



## libc::windows::access

*Function*

```rust
fn access(path: *const c_char, amode: c_int) -> c_int
```



## libc::windows::aligned_free

*Function*

```rust
fn aligned_free(ptr: *mut c_void)
```



## libc::windows::aligned_malloc

*Function*

```rust
fn aligned_malloc(size: size_t, alignment: size_t) -> *mut c_void
```



## libc::windows::aligned_realloc

*Function*

```rust
fn aligned_realloc(memblock: *mut c_void, size: size_t, alignment: size_t) -> *mut c_void
```



## libc::windows::atexit

*Function*

```rust
fn atexit(cb: fn(...)) -> c_int
```



## libc::windows::atof

*Function*

```rust
fn atof(s: *const c_char) -> c_double
```



## libc::windows::atoi

*Function*

```rust
fn atoi(s: *const c_char) -> c_int
```



## libc::windows::atol

*Function*

```rust
fn atol(s: *const c_char) -> c_long
```



## libc::windows::atoll

*Function*

```rust
fn atoll(s: *const c_char) -> c_longlong
```



## libc::windows::bind

*Function*

```rust
fn bind(s: SOCKET, name: *const crate::sockaddr, namelen: c_int) -> c_int
```



## libc::windows::calloc

*Function*

```rust
fn calloc(nobj: size_t, size: size_t) -> *mut c_void
```



## libc::windows::chdir

*Function*

```rust
fn chdir(dir: *const c_char) -> c_int
```



## libc::windows::chmod

*Function*

```rust
fn chmod(path: *const c_char, mode: c_int) -> c_int
```



## libc::windows::clock

*Function*

```rust
fn clock() -> clock_t
```



## libc::windows::clock_t

*Type Alias*: `i32`



## libc::windows::close

*Function*

```rust
fn close(fd: c_int) -> c_int
```



## libc::windows::commit

*Function*

```rust
fn commit(fd: c_int) -> c_int
```



## libc::windows::connect

*Function*

```rust
fn connect(s: SOCKET, name: *const crate::sockaddr, namelen: c_int) -> c_int
```



## libc::windows::creat

*Function*

```rust
fn creat(path: *const c_char, mode: c_int) -> c_int
```



## libc::windows::ctime

*Function*

```rust
fn ctime(sourceTime: *const time_t) -> *mut c_char
```



## libc::windows::dev_t

*Type Alias*: `u32`



## libc::windows::difftime

*Function*

```rust
fn difftime(timeEnd: time_t, timeStart: time_t) -> c_double
```



## libc::windows::dup

*Function*

```rust
fn dup(fd: c_int) -> c_int
```



## libc::windows::dup2

*Function*

```rust
fn dup2(src: c_int, dst: c_int) -> c_int
```



## libc::windows::errno_t

*Type Alias*: `c_int`



## libc::windows::execl

*Function*

```rust
fn execl(path: *const c_char, arg0: *const c_char) -> intptr_t
```



## libc::windows::execle

*Function*

```rust
fn execle(path: *const c_char, arg0: *const c_char) -> intptr_t
```



## libc::windows::execlp

*Function*

```rust
fn execlp(path: *const c_char, arg0: *const c_char) -> intptr_t
```



## libc::windows::execlpe

*Function*

```rust
fn execlpe(path: *const c_char, arg0: *const c_char) -> intptr_t
```



## libc::windows::execv

*Function*

```rust
fn execv(prog: *const c_char, argv: *const *const c_char) -> intptr_t
```



## libc::windows::execve

*Function*

```rust
fn execve(prog: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> c_int
```



## libc::windows::execvp

*Function*

```rust
fn execvp(c: *const c_char, argv: *const *const c_char) -> c_int
```



## libc::windows::execvpe

*Function*

```rust
fn execvpe(c: *const c_char, argv: *const *const c_char, envp: *const *const c_char) -> c_int
```



## libc::windows::exit

*Function*

```rust
fn exit(status: c_int) -> never
```



## libc::windows::fclose

*Function*

```rust
fn fclose(file: *mut FILE) -> c_int
```



## libc::windows::fdopen

*Function*

```rust
fn fdopen(fd: c_int, mode: *const c_char) -> *mut crate::FILE
```



## libc::windows::feof

*Function*

```rust
fn feof(stream: *mut FILE) -> c_int
```



## libc::windows::ferror

*Function*

```rust
fn ferror(stream: *mut FILE) -> c_int
```



## libc::windows::fflush

*Function*

```rust
fn fflush(file: *mut FILE) -> c_int
```



## libc::windows::fgetc

*Function*

```rust
fn fgetc(stream: *mut FILE) -> c_int
```



## libc::windows::fgetpos

*Function*

```rust
fn fgetpos(stream: *mut FILE, ptr: *mut fpos_t) -> c_int
```



## libc::windows::fgets

*Function*

```rust
fn fgets(buf: *mut c_char, n: c_int, stream: *mut FILE) -> *mut c_char
```



## libc::windows::fileno

*Function*

```rust
fn fileno(stream: *mut crate::FILE) -> c_int
```



## libc::windows::fopen

*Function*

```rust
fn fopen(filename: *const c_char, mode: *const c_char) -> *mut FILE
```



## libc::windows::fpos_t

*Struct*

This is an extern type ("opaque" or "incomplete" type in C).

<div class="warning">
This type's current representation allows inspecting some properties, such as via
<code>size_of</code>, and it is technically possible to construct the type within
<code>MaybeUninit</code>, However, this <strong>MUST NOT</strong> be relied upon
because a future version of <code>libc</code> may switch to a proper
<a href="https://rust-lang.github.io/rfcs/1861-extern-types.html">extern type</a>
representation when available.
</div>

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## libc::windows::fprintf

*Function*

```rust
fn fprintf(stream: *mut FILE, format: *const c_char) -> c_int
```



## libc::windows::fputc

*Function*

```rust
fn fputc(c: c_int, stream: *mut FILE) -> c_int
```



## libc::windows::fputs

*Function*

```rust
fn fputs(s: *const c_char, stream: *mut FILE) -> c_int
```



## libc::windows::fread

*Function*

```rust
fn fread(ptr: *mut c_void, size: size_t, nobj: size_t, stream: *mut FILE) -> size_t
```



## libc::windows::free

*Function*

```rust
fn free(p: *mut c_void)
```



## libc::windows::freopen

*Function*

```rust
fn freopen(filename: *const c_char, mode: *const c_char, file: *mut FILE) -> *mut FILE
```



## libc::windows::fscanf

*Function*

```rust
fn fscanf(stream: *mut FILE, format: *const c_char) -> c_int
```



## libc::windows::fseek

*Function*

```rust
fn fseek(stream: *mut FILE, offset: c_long, whence: c_int) -> c_int
```



## libc::windows::fsetpos

*Function*

```rust
fn fsetpos(stream: *mut FILE, ptr: *const fpos_t) -> c_int
```



## libc::windows::fstat

*Function*

```rust
fn fstat(fildes: c_int, buf: *mut stat) -> c_int
```



## libc::windows::ftell

*Function*

```rust
fn ftell(stream: *mut FILE) -> c_long
```



## libc::windows::fwrite

*Function*

```rust
fn fwrite(ptr: *const c_void, size: size_t, nobj: size_t, stream: *mut FILE) -> size_t
```



## libc::windows::get_daylight

*Function*

```rust
fn get_daylight(hours: *mut c_int) -> errno_t
```



## libc::windows::get_dstbias

*Function*

```rust
fn get_dstbias(seconds: *mut c_long) -> errno_t
```



## libc::windows::get_osfhandle

*Function*

```rust
fn get_osfhandle(fd: c_int) -> intptr_t
```



## libc::windows::get_timezone

*Function*

```rust
fn get_timezone(seconds: *mut c_long) -> errno_t
```



## libc::windows::get_tzname

*Function*

```rust
fn get_tzname(p_return_value: *mut size_t, time_zone_name: *mut c_char, size_in_bytes: size_t, index: c_int) -> errno_t
```



## libc::windows::getchar

*Function*

```rust
fn getchar() -> c_int
```



## libc::windows::getcwd

*Function*

```rust
fn getcwd(buf: *mut c_char, size: c_int) -> *mut c_char
```



## libc::windows::getenv

*Function*

```rust
fn getenv(s: *const c_char) -> *mut c_char
```



## libc::windows::getpeername

*Function*

```rust
fn getpeername(s: SOCKET, name: *mut crate::sockaddr, nameln: *mut c_int) -> c_int
```



## libc::windows::getpid

*Function*

```rust
fn getpid() -> c_int
```



## libc::windows::getsockname

*Function*

```rust
fn getsockname(s: SOCKET, name: *mut crate::sockaddr, nameln: *mut c_int) -> c_int
```



## libc::windows::getsockopt

*Function*

```rust
fn getsockopt(s: SOCKET, level: c_int, optname: c_int, optval: *mut c_char, optlen: *mut c_int) -> c_int
```



## libc::windows::gmtime_s

*Function*

```rust
fn gmtime_s(destTime: *mut tm, srcTime: *const time_t) -> c_int
```



## libc::windows::ino_t

*Type Alias*: `u16`



## libc::windows::intmax_t

*Type Alias*: `i64`



## libc::windows::intptr_t

*Type Alias*: `isize`



## libc::windows::isalnum

*Function*

```rust
fn isalnum(c: c_int) -> c_int
```



## libc::windows::isalpha

*Function*

```rust
fn isalpha(c: c_int) -> c_int
```



## libc::windows::isatty

*Function*

```rust
fn isatty(fd: c_int) -> c_int
```



## libc::windows::isblank

*Function*

```rust
fn isblank(c: c_int) -> c_int
```



## libc::windows::iscntrl

*Function*

```rust
fn iscntrl(c: c_int) -> c_int
```



## libc::windows::isdigit

*Function*

```rust
fn isdigit(c: c_int) -> c_int
```



## libc::windows::isgraph

*Function*

```rust
fn isgraph(c: c_int) -> c_int
```



## libc::windows::islower

*Function*

```rust
fn islower(c: c_int) -> c_int
```



## libc::windows::isprint

*Function*

```rust
fn isprint(c: c_int) -> c_int
```



## libc::windows::ispunct

*Function*

```rust
fn ispunct(c: c_int) -> c_int
```



## libc::windows::isspace

*Function*

```rust
fn isspace(c: c_int) -> c_int
```



## libc::windows::isupper

*Function*

```rust
fn isupper(c: c_int) -> c_int
```



## libc::windows::isxdigit

*Function*

```rust
fn isxdigit(c: c_int) -> c_int
```



## libc::windows::labs

*Function*

```rust
fn labs(i: c_long) -> c_long
```



## libc::windows::listen

*Function*

```rust
fn listen(s: SOCKET, backlog: c_int) -> c_int
```



## libc::windows::localtime_s

*Function*

```rust
fn localtime_s(tmDest: *mut tm, sourceTime: *const time_t) -> crate::errno_t
```



## libc::windows::lseek

*Function*

```rust
fn lseek(fd: c_int, offset: c_long, origin: c_int) -> c_long
```



## libc::windows::lseek64

*Function*

```rust
fn lseek64(fd: c_int, offset: c_longlong, origin: c_int) -> c_longlong
```



## libc::windows::malloc

*Function*

```rust
fn malloc(size: size_t) -> *mut c_void
```



## libc::windows::memchr

*Function*

```rust
fn memchr(cx: *const c_void, c: c_int, n: size_t) -> *mut c_void
```



## libc::windows::memcmp

*Function*

```rust
fn memcmp(cx: *const c_void, ct: *const c_void, n: size_t) -> c_int
```



## libc::windows::memcpy

*Function*

```rust
fn memcpy(dest: *mut c_void, src: *const c_void, n: size_t) -> *mut c_void
```



## libc::windows::memmove

*Function*

```rust
fn memmove(dest: *mut c_void, src: *const c_void, n: size_t) -> *mut c_void
```



## libc::windows::memset

*Function*

```rust
fn memset(dest: *mut c_void, c: c_int, n: size_t) -> *mut c_void
```



## libc::windows::mkdir

*Function*

```rust
fn mkdir(path: *const c_char) -> c_int
```



## libc::windows::off_t

*Type Alias*: `i32`



## libc::windows::open

*Function*

```rust
fn open(path: *const c_char, oflag: c_int) -> c_int
```



## libc::windows::open_osfhandle

*Function*

```rust
fn open_osfhandle(osfhandle: intptr_t, flags: c_int) -> c_int
```



## libc::windows::pclose

*Function*

```rust
fn pclose(stream: *mut crate::FILE) -> c_int
```



## libc::windows::perror

*Function*

```rust
fn perror(s: *const c_char)
```



## libc::windows::pipe

*Function*

```rust
fn pipe(fds: *mut c_int, psize: c_uint, textmode: c_int) -> c_int
```



## libc::windows::popen

*Function*

```rust
fn popen(command: *const c_char, mode: *const c_char) -> *mut crate::FILE
```



## libc::windows::printf

*Function*

```rust
fn printf(format: *const c_char) -> c_int
```



## libc::windows::ptrdiff_t

*Type Alias*: `isize`



## libc::windows::putchar

*Function*

```rust
fn putchar(c: c_int) -> c_int
```



## libc::windows::putenv

*Function*

```rust
fn putenv(envstring: *const c_char) -> c_int
```



## libc::windows::putenv_s

*Function*

```rust
fn putenv_s(envstring: *const c_char, value_string: *const c_char) -> crate::errno_t
```



## libc::windows::puts

*Function*

```rust
fn puts(s: *const c_char) -> c_int
```



## libc::windows::qsort

*Function*

```rust
fn qsort(base: *mut c_void, num: size_t, size: size_t, compar: Option<fn(...)>)
```



## libc::windows::qsort_s

*Function*

```rust
fn qsort_s(base: *mut c_void, num: size_t, size: size_t, compar: Option<fn(...)>, arg: *mut c_void)
```



## libc::windows::raise

*Function*

```rust
fn raise(signum: c_int) -> c_int
```



## libc::windows::rand

*Function*

```rust
fn rand() -> c_int
```



## libc::windows::read

*Function*

```rust
fn read(fd: c_int, buf: *mut c_void, count: c_uint) -> c_int
```



## libc::windows::realloc

*Function*

```rust
fn realloc(p: *mut c_void, size: size_t) -> *mut c_void
```



## libc::windows::recvfrom

*Function*

```rust
fn recvfrom(s: SOCKET, buf: *mut c_char, len: c_int, flags: c_int, from: *mut crate::sockaddr, fromlen: *mut c_int) -> c_int
```



## libc::windows::remove

*Function*

```rust
fn remove(filename: *const c_char) -> c_int
```



## libc::windows::rename

*Function*

```rust
fn rename(oldname: *const c_char, newname: *const c_char) -> c_int
```



## libc::windows::rewind

*Function*

```rust
fn rewind(stream: *mut FILE)
```



## libc::windows::rmdir

*Function*

```rust
fn rmdir(path: *const c_char) -> c_int
```



## libc::windows::scanf

*Function*

```rust
fn scanf(format: *const c_char) -> c_int
```



## libc::windows::sendto

*Function*

```rust
fn sendto(s: SOCKET, buf: *const c_char, len: c_int, flags: c_int, to: *const crate::sockaddr, tolen: c_int) -> c_int
```



## libc::windows::setbuf

*Function*

```rust
fn setbuf(stream: *mut FILE, buf: *mut c_char)
```



## libc::windows::setlocale

*Function*

```rust
fn setlocale(category: c_int, locale: *const c_char) -> *mut c_char
```



## libc::windows::setsockopt

*Function*

```rust
fn setsockopt(s: SOCKET, level: c_int, optname: c_int, optval: *const c_char, optlen: c_int) -> c_int
```



## libc::windows::setvbuf

*Function*

```rust
fn setvbuf(stream: *mut FILE, buffer: *mut c_char, mode: c_int, size: size_t) -> c_int
```



## libc::windows::sighandler_t

*Type Alias*: `usize`



## libc::windows::signal

*Function*

```rust
fn signal(signum: c_int, handler: sighandler_t) -> sighandler_t
```



## libc::windows::size_t

*Type Alias*: `usize`



## libc::windows::snprintf

*Function*

```rust
fn snprintf(buffer: *mut c_char, count: size_t, format: *const c_char) -> c_int
```



## libc::windows::sockaddr

*Struct*

**Fields:**
- `sa_family: c_ushort`
- `sa_data: [c_char; 14]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## libc::windows::socket

*Function*

```rust
fn socket(af: c_int, socket_type: c_int, protocol: c_int) -> SOCKET
```



## libc::windows::sprintf

*Function*

```rust
fn sprintf(buffer: *mut c_char, format: *const c_char) -> c_int
```



## libc::windows::srand

*Function*

```rust
fn srand(seed: c_uint)
```



## libc::windows::sscanf

*Function*

```rust
fn sscanf(buffer: *const c_char, format: *const c_char) -> c_int
```



## libc::windows::ssize_t

*Type Alias*: `isize`



## libc::windows::stat

*Function*

```rust
fn stat(path: *const c_char, buf: *mut stat) -> c_int
```



## libc::windows::stat

*Struct*

**Fields:**
- `st_dev: dev_t`
- `st_ino: ino_t`
- `st_mode: u16`
- `st_nlink: c_short`
- `st_uid: c_short`
- `st_gid: c_short`
- `st_rdev: dev_t`
- `st_size: i64`
- `st_atime: time64_t`
- `st_mtime: time64_t`
- `st_ctime: time64_t`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## libc::windows::strcat

*Function*

```rust
fn strcat(s: *mut c_char, ct: *const c_char) -> *mut c_char
```



## libc::windows::strchr

*Function*

```rust
fn strchr(cs: *const c_char, c: c_int) -> *mut c_char
```



## libc::windows::strcmp

*Function*

```rust
fn strcmp(cs: *const c_char, ct: *const c_char) -> c_int
```



## libc::windows::strcoll

*Function*

```rust
fn strcoll(cs: *const c_char, ct: *const c_char) -> c_int
```



## libc::windows::strcpy

*Function*

```rust
fn strcpy(dst: *mut c_char, src: *const c_char) -> *mut c_char
```



## libc::windows::strcspn

*Function*

```rust
fn strcspn(cs: *const c_char, ct: *const c_char) -> size_t
```



## libc::windows::strdup

*Function*

```rust
fn strdup(cs: *const c_char) -> *mut c_char
```



## libc::windows::strerror

*Function*

```rust
fn strerror(n: c_int) -> *mut c_char
```



## libc::windows::strlen

*Function*

```rust
fn strlen(cs: *const c_char) -> size_t
```



## libc::windows::strncat

*Function*

```rust
fn strncat(s: *mut c_char, ct: *const c_char, n: size_t) -> *mut c_char
```



## libc::windows::strncmp

*Function*

```rust
fn strncmp(cs: *const c_char, ct: *const c_char, n: size_t) -> c_int
```



## libc::windows::strncpy

*Function*

```rust
fn strncpy(dst: *mut c_char, src: *const c_char, n: size_t) -> *mut c_char
```



## libc::windows::strnlen

*Function*

```rust
fn strnlen(cs: *const c_char, maxlen: size_t) -> size_t
```



## libc::windows::strpbrk

*Function*

```rust
fn strpbrk(cs: *const c_char, ct: *const c_char) -> *mut c_char
```



## libc::windows::strrchr

*Function*

```rust
fn strrchr(cs: *const c_char, c: c_int) -> *mut c_char
```



## libc::windows::strspn

*Function*

```rust
fn strspn(cs: *const c_char, ct: *const c_char) -> size_t
```



## libc::windows::strstr

*Function*

```rust
fn strstr(cs: *const c_char, ct: *const c_char) -> *mut c_char
```



## libc::windows::strtod

*Function*

```rust
fn strtod(s: *const c_char, endp: *mut *mut c_char) -> c_double
```



## libc::windows::strtof

*Function*

```rust
fn strtof(s: *const c_char, endp: *mut *mut c_char) -> c_float
```



## libc::windows::strtok

*Function*

```rust
fn strtok(s: *mut c_char, t: *const c_char) -> *mut c_char
```



## libc::windows::strtol

*Function*

```rust
fn strtol(s: *const c_char, endp: *mut *mut c_char, base: c_int) -> c_long
```



## libc::windows::strtoll

*Function*

```rust
fn strtoll(s: *const c_char, endp: *mut *mut c_char, base: c_int) -> c_longlong
```



## libc::windows::strtoul

*Function*

```rust
fn strtoul(s: *const c_char, endp: *mut *mut c_char, base: c_int) -> c_ulong
```



## libc::windows::strtoull

*Function*

```rust
fn strtoull(s: *const c_char, endp: *mut *mut c_char, base: c_int) -> c_ulonglong
```



## libc::windows::strxfrm

*Function*

```rust
fn strxfrm(s: *mut c_char, ct: *const c_char, n: size_t) -> size_t
```



## libc::windows::system

*Function*

```rust
fn system(s: *const c_char) -> c_int
```



## libc::windows::time

*Function*

```rust
fn time(destTime: *mut time_t) -> time_t
```



## libc::windows::time64_t

*Type Alias*: `i64`



## libc::windows::time_t

*Type Alias*: `i64`



## libc::windows::timespec

*Struct*

**Fields:**
- `tv_sec: time_t`
- `tv_nsec: c_long`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## libc::windows::timeval

*Struct*

**Fields:**
- `tv_sec: c_long`
- `tv_usec: c_long`

**Traits:** Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## libc::windows::timezone

*Struct*

This is an extern type ("opaque" or "incomplete" type in C).

<div class="warning">
This type's current representation allows inspecting some properties, such as via
<code>size_of</code>, and it is technically possible to construct the type within
<code>MaybeUninit</code>, However, this <strong>MUST NOT</strong> be relied upon
because a future version of <code>libc</code> may switch to a proper
<a href="https://rust-lang.github.io/rfcs/1861-extern-types.html">extern type</a>
representation when available.
</div>

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## libc::windows::tm

*Struct*

**Fields:**
- `tm_sec: c_int`
- `tm_min: c_int`
- `tm_hour: c_int`
- `tm_mday: c_int`
- `tm_mon: c_int`
- `tm_year: c_int`
- `tm_wday: c_int`
- `tm_yday: c_int`
- `tm_isdst: c_int`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## libc::windows::tmpfile

*Function*

```rust
fn tmpfile() -> *mut FILE
```



## libc::windows::tolower

*Function*

```rust
fn tolower(c: c_int) -> c_int
```



## libc::windows::toupper

*Function*

```rust
fn toupper(c: c_int) -> c_int
```



## libc::windows::tzset

*Function*

```rust
fn tzset()
```



## libc::windows::uintmax_t

*Type Alias*: `u64`



## libc::windows::uintptr_t

*Type Alias*: `usize`



## libc::windows::ungetc

*Function*

```rust
fn ungetc(c: c_int, stream: *mut FILE) -> c_int
```



## libc::windows::unlink

*Function*

```rust
fn unlink(c: *const c_char) -> c_int
```



## libc::windows::utimbuf

*Struct*

**Fields:**
- `actime: time64_t`
- `modtime: time64_t`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## libc::windows::wchar_t

*Type Alias*: `u16`



## libc::windows::wchmod

*Function*

```rust
fn wchmod(path: *const wchar_t, mode: c_int) -> c_int
```



## libc::windows::wcslen

*Function*

```rust
fn wcslen(buf: *const wchar_t) -> size_t
```



## libc::windows::wcsnlen

*Function*

```rust
fn wcsnlen(str: *const wchar_t, numberOfElements: size_t) -> size_t
```



## libc::windows::wcstombs

*Function*

```rust
fn wcstombs(dest: *mut c_char, src: *const wchar_t, n: size_t) -> size_t
```



## libc::windows::wexecl

*Function*

```rust
fn wexecl(path: *const wchar_t, arg0: *const wchar_t) -> intptr_t
```



## libc::windows::wexecle

*Function*

```rust
fn wexecle(path: *const wchar_t, arg0: *const wchar_t) -> intptr_t
```



## libc::windows::wexeclp

*Function*

```rust
fn wexeclp(path: *const wchar_t, arg0: *const wchar_t) -> intptr_t
```



## libc::windows::wexeclpe

*Function*

```rust
fn wexeclpe(path: *const wchar_t, arg0: *const wchar_t) -> intptr_t
```



## libc::windows::wexecv

*Function*

```rust
fn wexecv(prog: *const wchar_t, argv: *const *const wchar_t) -> intptr_t
```



## libc::windows::wexecve

*Function*

```rust
fn wexecve(prog: *const wchar_t, argv: *const *const wchar_t, envp: *const *const wchar_t) -> intptr_t
```



## libc::windows::wexecvp

*Function*

```rust
fn wexecvp(c: *const wchar_t, argv: *const *const wchar_t) -> intptr_t
```



## libc::windows::wexecvpe

*Function*

```rust
fn wexecvpe(c: *const wchar_t, argv: *const *const wchar_t, envp: *const *const wchar_t) -> intptr_t
```



## libc::windows::wopen

*Function*

```rust
fn wopen(path: *const wchar_t, oflag: c_int) -> c_int
```



## libc::windows::wputenv

*Function*

```rust
fn wputenv(envstring: *const crate::wchar_t) -> c_int
```



## libc::windows::wputenv_s

*Function*

```rust
fn wputenv_s(envstring: *const crate::wchar_t, value_string: *const crate::wchar_t) -> crate::errno_t
```



## libc::windows::write

*Function*

```rust
fn write(fd: c_int, buf: *const c_void, count: c_uint) -> c_int
```



## libc::windows::wrmdir

*Function*

```rust
fn wrmdir(path: *const wchar_t) -> c_int
```



## libc::windows::wsetlocale

*Function*

```rust
fn wsetlocale(category: c_int, locale: *const wchar_t) -> *mut wchar_t
```



## libc::windows::wstat

*Function*

```rust
fn wstat(path: *const wchar_t, buf: *mut stat) -> c_int
```



## libc::windows::wutime

*Function*

```rust
fn wutime(file: *const wchar_t, buf: *mut utimbuf) -> c_int
```



