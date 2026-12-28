# Focus trap

Keep a short task inside one keyboard region and return to the control that opened it.

## In a view

```blood
namespace demo

@derive(Copy) pub enum Msg { Close, Apply }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    plasma.focus_trap(mut v, "filter", "Filter results", p, .Close,
        { mut v =>
            plasma.button(mut v, "apply", "Apply filter", .Primary, p, .Apply)
        })
}
```

## API and states

Store `FocusTrap.new()` in application state. `enter` needs commands and live opener and initial IDs. It rejects empty IDs and duplicate entry. It cannot tell if a nonempty ID is still mounted. `leave` restores the opener. `focus_trap` requires `Msg: std.Clone` and draws a titled panel with a Close button, dismissal message and body.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Keep traversal inside the active region. |
| Escape | Send the dismissal message. |
| Enter / Space | Activate the focused action. |

## Accessibility

Choose an enabled initial target. `focus_close_id` identifies the close button if the body has no available actions. For inline regions bind `focus_stop` immediately after each enabled leaf.

**Use** live IDs in visual order. **Avoid** keeping a stale opener when its control can disappear. See focus management for fallback targets.

[Focus trap](../focus.md) · [Focus management](../management.md)
