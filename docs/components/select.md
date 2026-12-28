# Select

Use Select for one choice from a short list. Keep the selected index separate from the option being explored.

## In a view

```blood
namespace demo

pub enum Msg { Output(plasma.SelectEvent) }

pub fn draw(mut v: ui.View<Msg>, selected: u64, open: bool, p: plasma.Palette) {
    plasma.select(mut v, "output", "Audio output", ["Desk", "Headphones"],
        selected, open, p, { event => .Output(event) })
}
```

## API and states

`select` receives a key, label, source items, selected index, open flag, palette and event mapper. Empty lists disable the trigger. An invalid index shows a prompt. Focus the first option in that case. This inline picker has no anchored panel, grouped disabled options or typeahead. Handle `.Open` by expanding and focusing the selected item with `select_item_id`. Route `.Focus(i)` to focus only. Commit `.Pick(i)` and collapse. On `.Close`, collapse without changing the choice. Return focus with `select_trigger_id` in both cases.

## Keyboard

| Key | Result |
| --- | --- |
| Enter / Space | Activate the trigger or pick a focused option. |
| Up / Down on the trigger | Open the list. |
| Up / Down on an option | Request the previous or next option, wrapping at either end. |
| Home / End | Request the first or last option. |
| Escape | Request close while expanded. |

## Accessibility

Use the same source indices for accessible option identities and selection. Keep the trigger label meaningful even before a choice is available.

**Use** a searchable picker for long inventories. **Avoid** saving every arrow movement as a preference.

[Select source](../../plasma/selection.blood) · [Filtering](../filtering.md)
