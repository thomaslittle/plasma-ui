# Toast queue

Keep one `plasma.ToastQueue.new()` in application state per independent
notification area. The queue stores four entries inline, including the visible
head. The application keeps payloads under nonzero `u64` keys and owns drawing,
announcements, input and the host clock. The queue has no renderer or timer thread.

## Posting and dismissing

- `push(key, duration_ns, now)` returns true for a new entry or a refresh.
  The first entry becomes visible immediately. Later entries wait in FIFO order.
  A duplicate keeps its position and replaces its duration and token, even at
  capacity. Refreshing the head restarts its full lifetime. Refreshing a waiter
  leaves the head's deadline alone. Zero duration makes an entry sticky.
- A zero key or a fifth distinct key returns false without changing the queue.
  Handle rejection before retaining a new payload. Each accepted push consumes
  a fresh nonzero token. If the queue exhausts its `u64` token counter, further
  pushes fail to prevent reuse.
- `count()` includes the head. `key()` and `token()` return zero when empty.
  Capture the visible token in the action message when drawing the toast.
  `dismiss(token, now)` removes only the matching head and returns true on
  success. Reading the latest token when handling an old click would bypass
  this protection. Tokens belong to one queue instance.
- `clear()` drops every entry. Clearing or removing the last entry resets
  pause and clock state but preserves the token counter. Release application
  payloads separately.

## Deadlines and interaction

Use monotonic nanoseconds from the same clock as the host's `ui.Wakeup`.
Join `wakeup()` with the host's other wakeups after updates. It returns
`.Idle` when empty, paused or sticky, and `.At` with the absolute deadline
otherwise. Call `advance(now)` to expire a due head. It returns true only
when it removes an entry. Posting and pausing never implicitly expire one.

Both dismissal and expiry promote the next entry immediately. Its entire
duration starts at promotion, even if the host woke late. A single call to
`advance` removes at most one entry. For example, if a head due at 110 ns
is polled at 500 ns, a waiting 5 ns toast becomes due at 505 ns.

On each interaction change, call `pause(hovered || focus_within, now)`.
The first true saves the remaining time. Repeated true observations leave
it frozen, so leaving with the pointer while focus remains inside does
not resume expiry. The first false schedules the saved remainder from that
instant. Repeated false observations keep the deadline. Pausing at or past
the deadline saves zero, so the head is due immediately on resume.

Pause persists through refresh and promotion. A refreshed or promoted head
waits with its full duration until resume. Recompute hover and focus for
the replacement surface. Pausing an empty queue has no effect.

While populated, the queue clamps backwards time samples to the latest
observed time. Rejected pushes and stale dismissals have no effect on that
clock. Deadlines saturate at `std.u64.MAX` and are due at that value.

## Integration

The [API example](api.md#notifications) connects this state to a [Toast](toast.md).
See the [queue tests](../examples/gallery/toast_queue_tests.blood) for simulated
time, and the [gallery checks](toast.md#gallery-verification) for pointer,
keyboard and reader behavior. The Linux demo polls the earliest deadline
alongside other window events. It uses no periodic redraw loop.
