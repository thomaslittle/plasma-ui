# Button group

Use `plasma.button_group` for related commands such as Cut, Copy and Paste.
Each item is a native button with its own accessible name. The rail has no
selected value. An action can fire again while its button retains focus.

## Declaring a strip

Pass a stable group key and short, localized labels. The group fills its
parent's width. A horizontal row shares that width equally. A vertical column
gives each button the full inner width. The rail's padding and gaps expose
the same outline color between actions and around the edge.

```blood
let items = [
    plasma.ButtonItem { key: "cut", label: "Cut" },
    plasma.ButtonItem { key: "copy", label: "Copy", disabled: true },
    plasma.ButtonItem { key: "paste", label: "Paste" }
]
plasma.button_group(mut v,"actions",items,g,p,navigate)
```

Reserve at least `plasma.MIN_TARGET` per button plus space for seams on
both ends and between items. Allow more for the longest label. The group
does not wrap to another row. Switch to `.Vertical` when space is tight.
The `wrap` setting on `KeyGroup` controls keyboard movement only.

## Focus and activation

1. Set `g.before` and `g.after` to the neighboring enabled leaves. Call
   `plasma.group_entry(mut v,g,navigate)` immediately after declaring each.
   Use the same `KeyGroup` for rendering and event handling.
2. Map each `plasma.NavEvent` to an application message in `navigate`.
   Keep one `plasma.RovingFocus` in application state per group.
3. Derive the group ID from the enclosing scope and the group key, for
   example `ui.key("editor").child("actions")`. For each item build a
   `plasma.FocusTarget` with `id: plasma.button_group_id(group,item.key)`
   and `disabled: item.disabled`. Keep the current logical order even in RTL.
4. Call `focus.handle(mut cmds,g,targets,event)`. Run the corresponding command
   only for a returned `.Some(id)`. Leave `activate_on_focus` false so Tab
   and arrows cannot execute commands.

Tab and Shift+Tab enter at the remembered enabled button and leave through
the adjacent controls. Left/Right follow the horizontal layout. Set `g.rtl`
to mirror both layout and navigation. Up/Down keep logical order in vertical
groups. Home and End find the first and last enabled commands. Pointer clicks,
Enter, Space and accessibility activation use the same button action.
Disabled buttons remain visible and skip navigation and activation.

## Keys and costs

An empty slice, empty group key, empty item key or duplicate item key suppresses
the entire strip. Supply an empty target list for an omitted group so Tab can
pass through. The ID helper returns `ui.Id.none()` for a missing parent or an
empty key. Labels and indices never enter the ID.

Validation compares pairs of keys in place, which suits short command lists.
Rendering uses borrowed items and existing keys. Keep target arrays and message
construction allocation-free in the host. See [gallery measurements](actions.md#cost) for warmed updates and native allocations.

See [the scene tests](../examples/gallery/button_group_tests.blood) for a
complete pair of adjacent leaves and a roving focus handler.
