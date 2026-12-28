# History

Retain undo and redo for an editable search query. The history belongs to the SDK field, separate from the chosen result.

## In a view

```blood
namespace demo

pub fn begin() -> ui.TextField {
    plasma.filter_editor()
}

pub fn edit(mut search: plasma.Search, mut editor: ui.TextField,
    change: ui.FieldChange) {
    search.apply_edit(mut editor, change)
}
```

## API and states

`filter_editor` creates a `ui.TextField` and reserves space for the SDK’s 64-entry history. Pass the same field and search state through edits. `apply_edit` applies a `FieldChange` and filters from the new value only when it changed.

## Keyboard

| Key | Result |
| --- | --- |
| Undo in the focused field | Restore a previous query. |
| Redo in the focused field | Reapply an undone edit when available. |

## Accessibility

Keep the search field focused as results change. Leave native editing shortcuts with the SDK. The helper supplies no application-wide command history.

**Use** a fresh editor for a new search session. **Avoid** allocating one on every draw.

[Selection source](../../plasma/selection.blood) · [Filtering](../filtering.md)
