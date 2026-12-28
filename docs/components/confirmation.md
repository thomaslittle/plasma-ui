# Confirmation

Ask a short question before an action that is hard to reverse. Render the panel last in a viewport-sized stack.

## In a view

```blood
namespace demo

@derive(Copy) pub enum Msg { Cancel, Discard }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    let spec = plasma.Confirmation {
        title: "Discard edits?", detail: "The saved copy will stay.",
        action: "Discard", button: plasma.ButtonSpec { kind: .Danger }
    }
    plasma.confirmation(mut v, "discard", spec, p, .Cancel, .Discard)
}
```

## API and states

`Confirmation` requires `title`, `detail` and `action`. The optional `button` defaults to a primary `ButtonSpec`. Messages must implement `std.Clone`. Pass separate cancel and accept messages to `confirmation`. The host owns visibility and handles the result. The helper does not manage pending, failure or retry states.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Move between actions using SDK traversal. The helper adds no Tab bindings or outside-click handler. |
| Escape | Cancel. |
| Enter / Space | Activate the focused action. |

## Accessibility

Focus `confirmation_cancel_id` on open. Restore the opener on close. Name the consequence in the heading so it is clear without the danger color.

**Use** separate messages for each outcome. **Avoid** treating dismissal as acceptance.

[Confirmation source](../../plasma/selection.blood) · [Alert dialog](../alert-dialog.md)
