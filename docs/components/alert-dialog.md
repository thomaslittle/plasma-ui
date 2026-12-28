# Alert dialog

Use a focused decision when an operation can take time or fail. The dialog keeps Cancel available while the operation runs.

## In a view

```blood
namespace demo

pub enum Msg { Decision(plasma.AlertRequest) }

pub fn draw(mut v: ui.View<Msg>, root: plasma.RootView,
    portal: plasma.Portal, state: plasma.AlertState, p: plasma.Palette) -> bool {
    let dialog = plasma.AlertDialog {
        title: "Delete draft?", description: "This cannot be undone.",
        action: "Delete", destructive: true, pending: "Deleting draft"
    }
    dialog.render(state, mut v, root, portal, "delete",
        p, plasma.Labels {}, { request => .Decision(request) })
}
```

## API and states

Set `title`, `description` and `action`. `destructive` and `disabled` default to false. Customize `pending`, `failure` and `retry` for the operation. All six strings require non-whitespace text, including the failure and retry labels. Keep `AlertState.new()` in the host. `open` establishes the owner. `handle` can start work with a ticket. Pass that ticket to `finish` on completion.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Wrap through enabled actions. |
| Enter / Space | Activate once. Filter held activation events with alert_repeat. |
| Escape | Cancel and handle a Stop effect when busy. |

## Accessibility

Call `AlertState.host` before ordinary input. A true result consumes the event. It protects Cancel focus on outside presses, handles page keys and filters repeats. Focus starts on Cancel. Ready, Busy and Failed are distinct phases. Keep the result tied to the original attempt so a late reply cannot close a newer panel.

**Use** a short question and a specific action. **Avoid** starting the operation on draw or ignoring a cancellation effect.

[Alert dialog contract](../alert-dialog.md) · [Source](../../plasma/alert.blood)
