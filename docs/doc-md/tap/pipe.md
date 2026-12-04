**tap > pipe**

# Module: pipe

## Contents

**Traits**

- [`Pipe`](#pipe) -  Provides universal suffix-position call syntax for any function.

---

## tap::pipe::Pipe

*Trait*

 Provides universal suffix-position call syntax for any function.

This trait provides methods that allow any closure or free function to be placed
as a suffix-position call, by writing them as

```rust
# use tap::pipe::Pipe;
# let receiver = 5;
fn not_a_method(x: i32) -> u8 { x as u8 }
receiver.pipe(not_a_method);
```

Piping into functions that take more than one argument still requires writing a
closure with ordinary function-call syntax. This is after all only a library,
not a syntax transformation:

```rust
use tap::pipe::Pipe;
fn add(x: i32, y: i32) -> i32 { x + y }

let out = 5.pipe(|x| add(x, 10));
assert_eq!(out, 15);
```

Like tapping, piping is useful for cases where you want to write a sequence of
processing steps without introducing many intermediate bindings, and your steps
contain functions which are not eligible for dot-call syntax.

The main difference between piping and tapping is that tapping always returns
the value that was passed into the tap, while piping forwards the value into the
effect function, and returns the output of evaluating the effect function with
the value. Piping is a transformation, not merely an inspection or modification.

**Methods:**

- `pipe`: Pipes by value. This is generally the method you want to use.
- `pipe_ref`: Borrows `self` and passes that borrow into the pipe function.
- `pipe_ref_mut`: Mutably borrows `self` and passes that borrow into the pipe function.
- `pipe_borrow`: Borrows `self`, then passes `self.borrow()` into the pipe function.
- `pipe_borrow_mut`: Mutably borrows `self`, then passes `self.borrow_mut()` into the pipe
- `pipe_as_ref`: Borrows `self`, then passes `self.as_ref()` into the pipe function.
- `pipe_as_mut`: Mutably borrows `self`, then passes `self.as_mut()` into the pipe
- `pipe_deref`: Borrows `self`, then passes `self.deref()` into the pipe function.
- `pipe_deref_mut`: Mutably borrows `self`, then passes `self.deref_mut()` into the pipe



