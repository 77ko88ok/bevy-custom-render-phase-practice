**rodio > source > zero > Zero**

# Module: source::zero::Zero

## Contents

**Functions**

- [`new`](#new) - Create a new source that never ends and produces total silence.
- [`new_samples`](#new_samples) - Create a new source that never ends and produces total silence.

---

## rodio::source::zero::Zero::new

*Function*

Create a new source that never ends and produces total silence.

```rust
fn new(channels: ChannelCount, sample_rate: SampleRate) -> Self
```



## rodio::source::zero::Zero::new_samples

*Function*

Create a new source that never ends and produces total silence.

```rust
fn new_samples(channels: ChannelCount, sample_rate: SampleRate, num_samples: usize) -> Self
```



