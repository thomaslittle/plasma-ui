# Combobox

Use the searchable select when a list is too long to scan. Keep the trigger, search field and result window together.

## In a view

```blood
namespace demo

pub enum Msg { Pick(plasma.SelectEvent), Filter(str) }

pub fn draw(mut v: ui.View<Msg>, items: [str], selected: u64,
    open: bool, search: plasma.Search, p: plasma.Palette) {
    let words = plasma.Labels { filter: "Filter files" }
    words.search_select(mut v, "file", "Open file", items,
        selected, open, search, p, { e => .Pick(e) },
        { move query => .Filter(move query) })
}
```

## API and states

Call `Search.prepare` when the source list changes and `Search.filter` with each new query. Pass `search_select` the key, label, same ordered items, selected source index, open flag, search state, palette and two message builders. The default label is “Filter devices”. This example replaces it. Empty inventories disable the trigger. Long lists show four rows. Use the wheel to move the window, Tab to enter it and Shift+Tab on its first visible option to return to the filter. No matches and a closed picker are different states.

## Keyboard

| Key | Result |
| --- | --- |
| Typing | Filter names without committing a choice. |
| Up / Down | Request focus on a result. Reveal its source index with `Search.reveal` before focusing it. |
| Enter in the filter | Pick the first visible result. |
| Page Up / Page Down on a result | Move by four matches in a long list. |
| Home / End on a result | Move to the first or last match. |
| Enter on a result / Escape | Pick the option or request close. |

## Accessibility

Focus `select_filter_id` on opening and `select_trigger_id` on close. Results use source indices. Check the actual field and button announcements before relying on a native combobox role.

**Use** the index carried by `.Pick`. **Avoid** interpreting it as a position in the filtered window.

[Selection source](../../plasma/selection.blood) · [Filtering](../filtering.md)
