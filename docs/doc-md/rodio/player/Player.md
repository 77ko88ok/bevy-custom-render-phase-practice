**rodio > player > Player**

# Module: player::Player

## Contents

**Functions**

- [`append`](#append) - Appends a sound to the queue of sounds to play.
- [`get_pos`](#get_pos) - Returns the position of the sound that's being played.
- [`set_speed`](#set_speed) - Changes the play speed of the sound. Does not adjust the samples, only the playback speed.

---

## rodio::player::Player::append

*Function*

Appends a sound to the queue of sounds to play.

```rust
fn append<S>(self: &Self, source: S)
```



## rodio::player::Player::get_pos

*Function*

Returns the position of the sound that's being played.

This takes into account any speedup or delay applied.

Example: if you apply a speedup of *2* to an mp3 decoder source and
[`get_pos()`](Player::get_pos) returns *5s* then the position in the mp3
recording is *10s* from its start.

```rust
fn get_pos(self: &Self) -> Duration
```



## rodio::player::Player::set_speed

*Function*

Changes the play speed of the sound. Does not adjust the samples, only the playback speed.

# Note:
1. **Increasing the speed will increase the pitch by the same factor**
- If you set the speed to 0.5 this will halve the frequency of the sound
  lowering its pitch.
- If you set the speed to 2 the frequency will double raising the
  pitch of the sound.
2. **Change in the speed affect the total duration inversely**
- If you set the speed to 0.5, the total duration will be twice as long.
- If you set the speed to 2 the total duration will be halve of what it
  was.


```rust
fn set_speed(self: &Self, value: f32)
```



