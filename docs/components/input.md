# Input

Use a labelled field for an editable value. Keep the draft in application state so validation can change without replacing what the person typed.

## In a view

```blood
namespace demo

pub enum Msg { Edit(str) }

pub fn draw(mut v: ui.View<Msg>, name: str, tried: bool, p: plasma.Palette) {
    let note = if tried && name.trim().len == 0 {
        plasma.FieldNote.Error("Enter a project name.")
    } else { plasma.FieldNote.Help("Shown in the project list.") }
    plasma.field(mut v, "name", "Project name", name, note, p,
        { move value => .Edit(move value) })
}
```

## API and states

`field` takes a key, label, value, `FieldNote`, palette and message builder. Store the string from `.Edit` on each change. Use `.None` to omit the note, `.Help` for guidance and `.Error` for a correction. The helper has no read-only, disabled or clear option. `Labels.field` uses your localized error prefix.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Enter or leave the field. |
| Text keys | Edit the draft through the SDK field. |

## Accessibility

Blood 0.0.25 has no separate described-by slot. Plasma extends the field name with the note where supported by the declaration layout. The visible note remains even if this fails. Check the actual bridge before depending on spoken errors.

**Use** a stable label and a specific correction. **Avoid** putting the error in the editable value.

[Field source](../../plasma/forms.blood) · [Semantics](../semantics.md)
