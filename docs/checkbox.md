# Checkbox

Use `plasma.checkbox` for a boolean choice. Use [`checkbox_with`](../plasma/controls.blood) for a disabled choice or a parent that can show a mixed state. The application owns the values and decides how to handle each activation.

## Select all

Build a snapshot of [`CheckItem`](../plasma/check_selection.blood) values in child order. Each item requires `checked` and defaults to `disabled: false`. Pass `plasma.check_summary(items)` as the parent's `CheckboxSpec.state`. Set the parent's `disabled` flag separately when there are no enabled children.

| Enabled children | Parent state | Enabled children after activation |
| --- | --- | --- |
| None | Unchecked | No change |
| All clear | Unchecked | All checked |
| Some checked | Mixed | All checked |
| All checked | Checked | All clear |

On parent activation, read every result from the **same pre-activation snapshot**. Updating the snapshot while iterating can change the summary midway through a clear operation.

```blood
let items = [
    plasma.CheckItem { checked: s.voice },
    plasma.CheckItem { checked: s.music },
    plasma.CheckItem { checked: s.monitor, disabled: true }
]
s.voice = plasma.check_all(items,0)
s.music = plasma.check_all(items,1)
s.monitor = plasma.check_all(items,2)
```

`check_all(items,at)` returns the existing value for a disabled item and false for an out-of-range position. For large lists, compute `!(plasma.check_summary(items) is .Checked)` once and assign it only to enabled children. Calling `check_all` for every position can scan the slice repeatedly.

## Focus and activation

Pass the checkbox's own root ID to `plasma.checkbox_id(root)` to target its `control` child. Keep the key and label stable across state changes. Tab focuses an enabled checkbox. Space, Enter, a click anywhere in the wrapped row and accessible activation dispatch the same application message. Disabled rows skip focus and reject activation.

The Blood scene exposes a switch with the full label. Checked uses the checked flag, mixed uses the value `mixed`, and unchecked uses the configured unchecked wording. The visible indicator and wrapped label are decorative. The [bulk selection fixture](../examples/gallery/check_selection_tests.blood) covers scene dispatch in both densities. The [individual checkbox fixture](../examples/gallery/checkbox_tests.blood) covers Enter and disabled controls. See the [routing checks](choices.md) for Linux host behavior.
