# Radio buttons

Use [radio_group](../plasma/radio.blood) when the user chooses one option from a short list. The application stores one selected button ID. Keep item keys stable across translation and reordering. For a custom layout, `radio(mut v,key,label,RadioSpec { checked,disabled },p,move msg)` renders one controlled option. Its message requests selection, including when already checked. The application owns mutual exclusion and keyboard grouping for custom layouts.

## Group wiring

1. Pass a nonempty group key and visible name. Supply a nonempty slice of `RadioItem` values with unique nonempty keys and nonempty labels. Invalid input suppresses the group. Omit neighboring entry bindings when the group is absent.
2. Derive the group root from the parent scope and group key. Use `radio_group_id(root,item.key)` for the selection and each `FocusTarget.id`. Match the current item order and disabled flags. A missing root or empty item key yields `ui.Id.none()`.
3. Call `group_entry(mut v,g,send)` immediately after each neighboring focusable leaf. Use their IDs for `g.before` and `g.after`. Render `radio_group(mut v,key,name,items,selected,g,p,send)` between them.
4. Route each event through `radio_handle(mut cmds,g,order,selected,event)`. Store the ID returned by `.Some(id)`. Leave selection unchanged on `.None`. The [scene fixture](../examples/gallery/radio_tests.blood) builds the order with a fixed array.

Tab and Shift+Tab enter at the selected enabled option, falling back to the first enabled option. Entry leaves selection unchanged even if `g.activate_on_focus` is true. A disabled selection remains checked. A missing selection leaves every option unchecked. To require an initial selection, initialize the model with an enabled ID. With no enabled options, entry passes through to the opposite neighbor.

Horizontal groups use Left and Right with RTL mirroring. Vertical groups use Up and Down. Keep the slice in logical order for both directions. Arrows skip disabled items and respect `g.wrap`. Home and End select the first and last enabled options. Successful moves focus and select together. Space, Enter, pointer and accessibility activation use the native button action. Activating the selected option returns its ID again. Tab and Shift+Tab exit without changing selection.

## Accessibility and IDs

The first child of the group is visible heading text at `root.child("title")` with the supplied group name and `describe_heading()`. The second child is the options row or column at `root.child("options")`. Each option stack is a child of that container keyed by the item key.

For either a standalone or grouped stack, `radio_id(stack)` returns `stack.child("control")`. This native button carries the full option label, checked state and disabled flag. The ring contains a dot only when checked.

Both paths use Blood 0.0.25’s `v.describe_radio(checked)` to expose the native radio button role. The group name remains available as a visible heading. The optional Linux bridge links each grouped option to this heading with `DESCRIBED_BY`. Standalone radios have no group link. Blood does not expose a separate group role. See the [routing checks](choices.md).
