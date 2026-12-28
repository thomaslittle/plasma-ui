# Field

Keep the label, draft and validation message together. This field prompts for a useful name after a failed save.

## In a view

```blood
namespace demo

pub enum Msg { Rename(str) }

pub fn draw(mut v: ui.View<Msg>, draft: str, error: str, p: plasma.Palette) {
    let note = if error.len == 0 { plasma.FieldNote.None }
        else { plasma.FieldNote.Error(error.clone()) }
    plasma.field(mut v, "project", "Project name", draft, note, p,
        { move text => .Rename(move text) })
}
```

## API and states

`field` groups a visible name, single-line input and optional note under a stable key. Supply the label, draft, `FieldNote`, palette and a callback that takes ownership of the new text. `.Help` and `.Error` take strings. `.None` or an empty note omits the message. This helper has no disabled state, required marker or clear button. For disabled or required fields use `plasma.Field` with an `InputSpec`. The [input guide](../inputs.md) covers clearing. `Labels.field` lets you translate the error prefix.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Navigate the input as a single stop. |
| Text entry | Send a new draft without changing focus. |

## Accessibility

The editable target is the `input` child. The field attempts to include the note in its name on Blood 0.0.25. Verify spoken results through the bridge you ship.

**Use** a correction that explains what to enter. **Avoid** replacing the stable key when validation changes.

[Field source](../../plasma/forms.blood) · [Field with InputSpec](../../plasma/field.blood) · [Semantics](../semantics.md)
