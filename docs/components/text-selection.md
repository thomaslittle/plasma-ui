# Text selection

Keep an SDK editor when someone may select and replace part of a search term. Rebuilding it from the query alone loses the selection.

## In a view

```blood
namespace demo

pub enum Msg { Select(plasma.SelectEvent), Field(ui.FieldChange) }

pub fn draw(mut v: ui.View<Msg>, items: [str], search: plasma.Search,
    editor: ui.TextField, p: plasma.Palette) {
    plasma.search_select_editor(mut v, "files", "File", items, 0,
        true, search, editor, p, { e => .Select(e) },
        { move change => .Field(move change) })
}
```

## API and states

Create `filter_editor()` once per editing session. `search_select_editor` accepts the normal search state, editor, palette and separate selection and edit mappers. Retain the editor through `.Field` messages and pass their payload to `Search.apply_edit`. A caret move alone need not refilter the list.

## Keyboard

| Key | Result |
| --- | --- |
| Shift + Left / Right | Extend the selection in the focused editor. |
| Typing | Replace selected text. |
| Escape | Request that the picker close. |

## Accessibility

The filter has its own focus identity. Keep focus there while editing. This pattern does not make surrounding labels or text runs selectable.

**Use** a stable editor per open picker. **Avoid** sharing one selection between unrelated fields.

[Selection source](../../plasma/selection.blood) · [Filtering](../filtering.md)
