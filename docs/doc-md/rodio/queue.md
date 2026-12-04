**rodio > queue**

# Module: queue

## Contents

**Structs**

- [`SourcesQueueInput`](#sourcesqueueinput) - The input of the queue.
- [`SourcesQueueOutput`](#sourcesqueueoutput) - The output of the queue. Implements `Source`.

**Functions**

- [`queue`](#queue) - Builds a new queue. It consists of an input and an output.

---

## rodio::queue::SourcesQueueInput

*Struct*

The input of the queue.

**Methods:**

- `fn append<T>(self: &Self, source: T)` - Adds a new source to the end of the queue.
- `fn append_with_signal<T>(self: &Self, source: T) -> Receiver<()>` - Adds a new source to the end of the queue.
- `fn set_keep_alive_if_empty(self: &Self, keep_alive_if_empty: bool)` - Sets whether the queue stays alive if there's no more sound to play.
- `fn clear(self: &Self) -> usize` - Removes all the sounds from the queue. Returns the number of sounds cleared.



## rodio::queue::SourcesQueueOutput

*Struct*

The output of the queue. Implements `Source`.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Source**
  - `fn current_span_len(self: &Self) -> Option<usize>`
  - `fn channels(self: &Self) -> ChannelCount`
  - `fn sample_rate(self: &Self) -> SampleRate`
  - `fn total_duration(self: &Self) -> Option<Duration>`
  - `fn try_seek(self: & mut Self, pos: Duration) -> Result<(), SeekError>` - Only seeks within the current source.



## rodio::queue::queue

*Function*

Builds a new queue. It consists of an input and an output.

The input can be used to add sounds to the end of the queue, while the output implements
`Source` and plays the sounds.

The parameter indicates how the queue should behave if the queue becomes empty:

- If you pass `true`, then the queue is infinite and will play a silence instead until you add
  a new sound.
- If you pass `false`, then the queue will report that it has finished playing.


```rust
fn queue(keep_alive_if_empty: bool) -> (std::sync::Arc<SourcesQueueInput>, SourcesQueueOutput)
```



