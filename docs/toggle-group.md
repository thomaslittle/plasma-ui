# Toggle Group

Use [Toggle Group](../plasma/toggle_group.blood) for related on/off buttons such as Voice, Music and Game. The application owns the pressed values, selection policy and remembered focus. Keep each item's key stable across translations and reordering. Supply a short, nonempty label that names the same action in both states.

## Applying an activation

Build the current item slice once. For every output position `at`, assign the result of `plasma.toggle_change(mode,items,index,at)` from that same snapshot. Here `index` is the activated item's current position.

| Mode | Activate an unpressed item | Activate a pressed item |
| --- | --- | --- |
| Required | Select it alone | Keep it selected alone |
| Optional | Select it alone | Clear the group |
| Multiple | Press it independently | Release it independently |

Single-selection modes clear other choices, including disabled ones. Multiple preserves every other choice, including disabled ones. A disabled or out-of-range activation leaves each existing value unchanged. An out-of-range output returns false. On initialization or mode changes, the application chooses a valid starting selection. Rendering never repairs state.

## Focus and identity

- Pass the group's own ID to `plasma.toggle_group_id(group,key)`. It returns the native button at `group.child(key).child("control")`. A missing group ID or empty item key returns `ui.Id.none()`.
- Build ordered `FocusTarget` values with those IDs and matching disabled flags. Use the same logical order for both directions. An empty group key, empty slice, empty item key or duplicate item key suppresses the whole strip. Omit entry bindings when the strip is absent.
- Call `plasma.group_entry` immediately after each neighboring leaf. Pass the same `KeyGroup` and current targets to `RovingFocus.handle`. Resolve a returned ID against that order before applying the change.
- Tab and Shift+Tab cross the group as one stop. Entry restores the remembered enabled button or falls back to the first enabled item. With all items disabled, focus passes through to the opposite neighbor.
- Horizontal arrows follow the physical layout, including RTL. Vertical groups use Up and Down. Home and End reach the first and last enabled items. Wrapping follows `g.wrap`. Leave `activate_on_focus` false for independent toggles so navigation alone cannot flip a value.
- Space, Enter, pointer and accessibility activation use the native button action. Blood exposes a checked button with an unchecked fallback. The decorative `plasma-toggle-face` sibling preserves the [Linux toggle mapping](toggle.md) in both states.

The strip shares available width between horizontal buttons. Use short labels or switch to vertical layout for longer names. The [scene fixture](../examples/gallery/toggle_group_tests.blood) exercises a 280-point surface, disabled navigation, keyboard activation and focus restoration. The [Studio Mix checks](actions.md#private-checks) cover Orca speech and native allocation measurements.
