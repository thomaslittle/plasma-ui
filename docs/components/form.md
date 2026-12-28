# Form

Combine editable fields and an action row when the person needs to review a draft before saving.

## In a view

```blood
namespace demo

pub enum Msg { Edit(str), Cancel, Save }

pub fn draw(mut v: ui.View<Msg>, name: str, saving: bool, p: plasma.Palette) {
    plasma.field(mut v, "name", "Name", name, .None, p,
        { move text => .Edit(move text) })
    let spec = plasma.ButtonSpec {
        kind: .Primary, disabled: saving || name.trim().len == 0
    }
    plasma.actions(mut v, "actions", "Save", spec, p, .Cancel, .Save)
}
```

## API and states

`actions` accepts a key, confirm label, `ButtonSpec`, palette, cancel message and confirm message in that order. Cancel comes first and sends its own message. The spec controls only the confirm button. `Labels.actions` supplies the translated cancel label. Keep draft, saved value, validation and pending state in your handler.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Move through fields and available buttons. |
| Enter / Space on an action | Send the corresponding message. |

## Accessibility

A disabled Save leaves Cancel available. These helpers do not submit, reset or move focus for you. `plasma.Form` tracks the editing, invalid, pending, saved and failed phases, and its `submit` focuses the first invalid control recorded in `FormErrors`. Describe the correction beside that input.

**Use** the handler to recheck the draft before saving. **Avoid** clearing the draft on failure.

[Form helpers](../../plasma/forms.blood) · [Form state](../../plasma/form.blood) · [Field](field.md)
