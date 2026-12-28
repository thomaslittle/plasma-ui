# Motion

Animate presentation while keeping focus and interaction tied to the logical state.

## In a view

```blood
namespace demo

pub fn sample(mut t: plasma.Transition, open: bool,
    pref: ui.MotionPref, now: u64) -> (f32, ui.Wakeup) {
    let _ = t.advance(open, .Panel, pref, now)
    (t.value(), t.wakeup())
}
```

## API and states

Initialize `Transition.rest(open)` once. Call `advance` with the target, `.Control` or `.Panel` timing, motion preference and monotonic nanoseconds. Full travel takes 125 ms for a control and 250 ms for a panel. `advance` reports a change in displayed position. `value()` returns eased progress. `cancel(open)` snaps to the target and disarms the deadline. A reversal continues from the current position.

## Keyboard

| Key | Result |
| --- | --- |
| Tab | Move through currently active controls, even during a transition. |
| Escape | Let the host close a panel immediately when allowed. |

## Accessibility

Preferences other than `.Full` finish immediately. Never wait for the last painted frame before moving focus or hiding closed controls from assistive technology.

**Use** the returned wakeup even when progress is unchanged. **Avoid** polling after `.Idle`.

[Motion guide](../motion.md) · [Transition source](../../plasma/transition.blood)
