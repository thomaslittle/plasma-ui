# Dialog

Use a dialog for a task that needs its own focus order. This example draws a short reference panel in an already open modal portal.

## In a view

```blood
namespace demo

pub enum Msg { Dismiss(plasma.DismissRequest) }

pub fn draw(mut v: ui.View<Msg>, root: plasma.RootView,
    portal: plasma.Portal, p: plasma.Palette) -> bool {
    let panel = plasma.Dialog {
        title: "Keyboard shortcuts",
        description: "Press Ctrl+K to search commands."
    }
    panel.render(mut v, root, portal, "shortcuts", p, plasma.Labels {},
        { request => .Dismiss(request) }, { mut _body => () })
}
```

## API and states

`Dialog` requires a title. `description` defaults to empty, `width` to 368, `max_height` to the available space and `outside` and `escape` to true. `render` returns false for a blank title or an unsuitable portal. Render at the host stack after the origin, with a live modal owner matching `portal.id(key)`. Include `focus_close_id` in the enabled order. Outside clicks require host routing through [DismissGesture](../layer.md). Pass the original request to `Dialog.dismiss` with the current root, commands and parent targets.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Route through dialog_tab to wrap within enabled targets, including Close. |
| Page Up / Page Down | Route to dialog_page when the focused child does not consume the key. |
| Escape | Request dismissal, subject to the current policy. |

## Accessibility

The modal barrier hides the parent from input and the accessibility tree. The heading supplies the name. Enter at an enabled action or Close and return focus to a surviving parent target on dismissal.

**Use** explicit Close even when the body is empty. **Avoid** closing a newly opened dialog in response to an old request.

[Dialog contract](../dialog.md) · [Gallery host](../../examples/gallery/focus.blood) · [Controller tests](../../examples/gallery/dialog_tests.blood)
