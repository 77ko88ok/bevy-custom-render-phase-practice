# crossbeam_queue

Concurrent queues.

This crate provides concurrent queues that can be shared among threads:

* [`ArrayQueue`], a bounded MPMC queue that allocates a fixed-capacity buffer on construction.
* [`SegQueue`], an unbounded MPMC queue that allocates small buffers, segments, on demand.

## Modules

### [`array_queue`](array_queue.md)

*2 structs*

### [`array_queue::ArrayQueue`](array_queue/ArrayQueue.md)

*1 function*

### [`seg_queue`](seg_queue.md)

*2 structs*

