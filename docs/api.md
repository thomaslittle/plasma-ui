# Plasma 0.2.0 API

This guide targets [Plasma 0.2.0 on Blood 0.0.25](consumer.md#verified-git-dependency). Input Overlay uses an [earlier local snapshot](consumer.md#next-pin-for-input-overlay) of 0.2.0. Check the file hashes before relying on this workspace's newer APIs. Its last Git pin was 0.1.0.

| Library area | Source files |
| --- | --- |
| Appearance | [aspect ratio](../plasma/aspect_ratio.blood), [button](../plasma/button.blood), [button group](../plasma/button_group.blood), [card](../plasma/card.blood), [controls](../plasma/controls.blood), [density](../plasma/density.blood), [direction](../plasma/direction.blood), [group box](../plasma/group_box.blood), [icon](../plasma/icon.blood), [layout](../plasma/layout.blood), [separator](../plasma/separator.blood), [theme](../plasma/theme.blood), [tokens](../plasma/tokens.blood), [transition](../plasma/transition.blood), [typography](../plasma/typography.blood), [visually hidden](../plasma/visually_hidden.blood) |
| Content and inputs | [activity](../plasma/activity.blood), [avatar](../plasma/avatar.blood), [badge](../plasma/badge.blood), [calendar](../plasma/calendar.blood), [check selection](../plasma/check_selection.blood), [date](../plasma/date.blood), [description list](../plasma/description_list.blood), [drag](../plasma/drag.blood), [editable](../plasma/editable.blood), [empty](../plasma/empty.blood), [field](../plasma/field.blood), [form](../plasma/form.blood), [forms](../plasma/forms.blood), [image](../plasma/image.blood), [inline alert](../plasma/inline_alert.blood), [input](../plasma/input.blood), [input group](../plasma/input_group.blood), [item](../plasma/item.blood), [kbd](../plasma/kbd.blood), [keyboard drag](../plasma/keyboard_drag.blood), [label](../plasma/label.blood), [level](../plasma/level.blood), [link](../plasma/link.blood), [loading clock](../plasma/loading_clock.blood), [localization](../plasma/localization.blood), [number input](../plasma/number_input.blood), [progress](../plasma/progress.blood), [radio](../plasma/radio.blood), [selection](../plasma/selection.blood), [settings row](../plasma/settings_row.blood), [shimmer](../plasma/shimmer.blood), [skeleton](../plasma/skeleton.blood), [slider](../plasma/slider.blood), [spinner](../plasma/spinner.blood), [switch](../plasma/switch.blood), [table](../plasma/table.blood), [tag](../plasma/tag.blood), [textarea](../plasma/textarea.blood), [toggle](../plasma/toggle.blood), [toggle group](../plasma/toggle_group.blood) |
| Focus and host | [announcements](../plasma/announcements.blood), [focus](../plasma/focus.blood), [keyboard](../plasma/keyboard.blood), [root](../plasma/root.blood), [schedule](../plasma/schedule.blood), [scopes](../plasma/scopes.blood), [slot](../plasma/slot.blood) |
| Layers | [alert](../plasma/alert.blood), [command](../plasma/command.blood), [dialog](../plasma/dialog.blood), [dialog surface](../plasma/dialog_surface.blood), [drawer](../plasma/drawer.blood), [hover card](../plasma/hover_card.blood), [layer](../plasma/layer.blood), [menu](../plasma/menu.blood), [placement](../plasma/placement.blood), [popover](../plasma/popover.blood), [popup](../plasma/popup.blood), [portal](../plasma/portal.blood), [sheet](../plasma/sheet.blood), [shortcut sheet](../plasma/shortcut_sheet.blood), [stack](../plasma/stack.blood), [toast](../plasma/toast.blood), [toast queue](../plasma/toast_queue.blood), [tooltip](../plasma/tooltip.blood) |

The package has no entry point, declares `caps: []` and exports no native callbacks.

## Optional Wayland host

The [activation adapter](activation.md) adds `Window.can_activate_wayland()` and `Window.request_wayland_activation(mut bytes)` to a staged Blood 0.0.25 Linux host. Applications can forward a one-use launcher token to an existing or newly mapped window. The standard Plasma package and gallery use the unmodified SDK.

## Theme and size

The local workspace adds [`plasma.Theme`](../plasma/theme.blood) for applications that change appearance at runtime. It resolves to the same `Palette` accepted by existing controls. A subtree can inherit the parent, override one property, or select System inside a fixed theme.

```blood
let saved = plasma.Theme { mode: .System, accent: .Mint, density: .Compact }
let system = plasma.SystemAppearance { scheme: .Light }
let page = saved.palette(system)
let preview = saved.scoped(plasma.ThemeOverride { mode: .Some(.Dark) })
let local = preview.palette(system)
```

Here the page is light, the preview is dark, and both use Mint and Compact. Pass the appropriate palette to each control. No global theme stack or teardown is needed. `ThemeOverride` accepts optional `mode`, `accent` and `density`. Recompute the scoped value from the current parent when drawing. The [gallery example](../examples/gallery/view.blood) uses this for its Local preview row.

| Setting | Values |
| --- | --- |
| `ThemeMode` | Dark, Light, HighContrast, System |
| `Accent` | Lilac, Blue, Mint, Amber, Rose |
| `Density` | Regular, Compact |
| `SystemAppearance` | `scheme` is Unspecified, Dark or Light. `high_contrast` takes precedence in System mode. |

For persisted choices use `t.encode()` and `plasma.Theme.decode(code) ?? plasma.Theme {}`. The version-one unsigned decimal code is four digits in order of format version, mode index, accent index and density index. Indices start at zero in the order above. `1300` means System, Lilac and Regular. Unavailable desktop information resolves to dark. Explicit modes ignore the desktop. `SystemAppearance.from_portal(scheme,contrast)` accepts the two unsigned desktop values. Save only the requested preferences. The [Linux example](theme.md#linux-gallery) owns change notifications and persistence. Existing Git consumers need a later revision for these APIs.

### Theme tokens

In the working tree, `Palette.tokens` holds a [shared scale](tokens.md#inventory) for type, spacing, corners, elevation and interaction. Pass the palette to controls as usual. To style a subtree, start with the current values so outer overrides survive.

```blood
let t = p.tokens.clone()
t.corners.control = 9.0
t.space.inline_gap = 10.0
let local = p.with_tokens(t)
plasma.actions(mut v,"publish","Save",plasma.ButtonSpec { kind: .Primary },local,.Cancel,.Save)
```

| Token group | Public values |
| --- | --- |
| `type_scale` · `TypeScale` | `caption`, `body`, `label`, `title`, `heading`, `display` |
| `space` · `Spacing` | `seam`, `mini`, `tight`, `stack`, `row`, `related`, `icon`, `inline_gap`, `inset`, `group`, `block`, `panel` |
| `corners` · `Corners` | `mark`, `stripe`, `row`, `control`, `panel`, `code`, `dialog` |
| `elevation` · `Elevation` | `card` and `dialog` each take a `Shadow` with `blur`, `dy` and `alpha`. Use `shadow.apply(style)` for custom surfaces. `scrim` sets the modal backdrop opacity. |
| `interaction` · `Interaction` | `stroke`, `hover_mix`, `selected_mix`, `notice_mix`, optional `disabled_text` |

`p.disabled_ink()` falls back to `p.muted`. `p.selected_fill()`, `p.notice_fill(color)` and `p.filled_hover(fill,fg)` blend the current palette into Blood colors. Neutral hover and keyboard focus still use `p.hover` and `p.focus`. Supplying tokens to a control preserves its ID, input behavior and enabled state. [Appearance → Tokens](tokens.md#interactive-comparison) exercises inheritance, isolated overrides and reset. Height, line wrapping and fixed geometry still constrain custom type sizes. Check your layout at the smallest supported window.

### Density

In the working tree, use `p.metrics()` to align your own rows with Plasma. Resolve it from the same palette as the controls. The [density guide](density.md#shared-measurements) lists the fields and the defaults for each mode.

```blood
let m = p.metrics()
v.row("tools",ui.Box { gap: m.gap, align: .Center }) { mut v =>
    plasma.button(mut v,"add","Add",.Primary,p,.Add)
    plasma.toggle(mut v,"pin","Pin",plasma.ToggleSpec { pressed: s.pinned },p,.Pin)
}
```

Standard control height is 28 points in Regular and 24 in Compact. `plasma.MIN_TARGET` is 24 points. Wrapped labels can grow the row. Keep explicit widths wide enough for short button and segment labels. Sliders retain their end inset and travel. When memoizing a layout, include density or the derived dimensions in its revision. Density can change with keyboard focus in place.

### Palette fields

Start with `plasma.Palette {}`, `plasma.Palette.light()` or `plasma.Palette.contrast()`. The last is a high-contrast dark theme. Set `p.density = .Compact` for shorter controls, or use the default `.Regular`. Set fields on a palette before drawing and pass it by borrow. For an independent copy, use `p.clone()`. Colors are opaque `u32` values in `0xRRGGBB` form.

| Fields | Purpose |
| --- | --- |
| `background`, `surface`, `control`, `hover` | Window, panel, interactive surface and hover fill |
| `border`, `outline` | Dividers and the outlines of panels and cards |
| `field_edge` | The edge of text fields and select triggers, 3:1 or better against the page, surfaces and the control fill; a disabled select trigger keeps the quieter `outline` edge |
| `focus` | Focus and pressed outlines on neutral controls, independent of accent |
| `text`, `muted` | Primary and secondary labels |
| `accent`, `active_thumb` | Selected fill and its foreground |
| `track`, `thumb` | Off switch rail and knob |
| `success`, `warning`, `error` | Semantic foregrounds |
| `danger_fill`, `danger_text`, `warning_text` | Action colors. Warning buttons use `warning` as their fill. |

`p.tone(tone)` accepts `plasma.Tone.Info`, `.Success`, `.Warning` or `.Error`. Info uses the accent. `plasma.ink(color)` returns a Blood `ui.Color`. Keep foregrounds legible when overriding the palette. The gallery tests use `ui.tokens.contrast_ratio` to check selected color pairs across the three built-in themes and five gallery accents. They do not certify custom themes or a particular screen reader. [Boundary tests](../examples/gallery/boundary_tests.blood) also hold the danger fill to 3:1 against background, surface and control, the accent and warning fills to 3:1 against control, and level segments to 3:1 against their track in dark and light.

Switches and checkboxes use an inset outline on the full keyboard target. The same `pressed_border` appears during a press. Keep `focus` legible on all surrounding surfaces, including hovered rows. The gallery uses a contrasting inner border on colored swatches.

## Adaptive layout

The local [container API](../plasma/layout.blood) uses the width a parent can give the group, in logical points. Blood's `v.width()` is the viewport width even inside a sidebar, card or scroll view. Subtract fixed siblings, dividers and parent padding before passing the offer to a child.

```blood
let pane = plasma.Container.new(offered,ui.Insets.xy(12.0,4.0))
let flow = plasma.Adaptive {
    row_min: 448.0, row_gap: 12.0, column_gap: 8.0
}
pane.adaptive(mut v,"devices",flow) { mut v,axis =>
    let stacked = axis is .Vertical
    v.col("primary",ui.Box {}) { mut v =>
        plasma.setting(mut v,"keyboard","Keyboard",s.keyboard,p,.DemoInput)
    }
    let side: ui.Sizing = if stacked { .Fill } else { .Fixed(156.0) }
    v.col("secondary",ui.Box { w: side }) { mut v =>
        plasma.setting(mut v,"mouse","Mouse",s.mouse,p,.DemoMouse)
    }
}
```

The same control keys and declaration order keep the Tab sequence and accessible identity stable. The example reserves 280 points for the first column, 156 for the second and 12 for their gap. With 12 points of padding on each side the row first fits at an outer offer of 472. Give interactive children enough room for the [minimum target](#density). The container cannot shrink an oversized fixed child or decide which children to hide.

- `Container.new(offered, padding)` accepts optional `ui.Insets`, defaulting to zero. Invalid, negative and non-finite lengths contribute zero. The left inset is capped to the offer and the right to the remainder.
- `width()` returns the inner width. `padding()` returns the resolved insets for a custom box. `adaptive` already applies that padding. When nesting, start the next container with that child's actual share and its own padding.
- `fits(minimum)` tests the unrounded inner width, inclusively. A nonpositive or non-finite minimum stacks. `adaptive` opens one full-width group with the same key and calls its body once with `.Horizontal` or `.Vertical`.
- `edge(offset, scale, origin)` aligns an interior offset in points to the nearest device pixel. The optional origin is the absolute content start in logical points, defaulting to zero. Reuse the result on both sides of a seam. Endpoints stay exact and outside offsets clamp. An invalid scale or origin disables alignment. The host supplies the effective scale.

[Device picker and session preview](../examples/gallery/examples.blood) use different thresholds. [Resize tests and measurements](layout.md) cover target bounds, the keyboard, the external reader and application scaling. This API is in the working tree only.

## Testing a control

The [component test guide](profiling.md#add-a-component) documents the reusable native input and profiling helpers. The comparison replays the same interaction with and without the Linux accessibility bridge. Test dependencies stay outside the Plasma library.

## Slot

Use [`plasma.slot`](../plasma/slot.blood) to give a single control an accessible value and extra behavior. It renders the child once in the original scope. It adds no node, style or Tab stop. Search the gallery for **Slot** to try the [workspace actions](../examples/gallery/management.blood).

```blood
let trigger = plasma.slot(mut v,names[i],disabled) { mut v =>
    plasma.button_with(mut v,"manage","Manage",plasma.ButtonSpec { disabled },p,.Manage(owner,.Open(i)))
}
let _ = trigger.on_key(mut v,.Delete,ui.Mods {},.Manage(owner,.Delete(i)))
```

- Supply one leaf or one balanced container. A row with descendants is one child. The returned `SlotRef.state` is `.Attached`, `.Empty` or `.Multiple`. Invalid counts leave all emitted nodes alone, return a missing ID and reject bindings.
- Keep `trigger.id` for focus, anchor geometry or restoration. It belongs to the child itself. Register events on the returned reference immediately, in the same draw and scope, before adding another node. Only the ID is a persistent reference.
- The second argument is a fallback accessible value. Pass `""` to omit it. A child value takes precedence. A field always keeps its editor value, including an empty string. Either side can disable the child. Pass the same disabled state into the child's visual style. Slot leaves the palette, density and role with the control.
- `on_click(mut v,move msg)` supplies a missing press action. Use this on a passive, visibly named target. An existing press wins. A text field or scroll surface cannot accept the fallback.
- `map_click(mut v) { child => ... }` reads the existing press message and constructs one replacement application message. Nested mappings run from inside to outside. Construct messages during drawing and apply effects in the application's update handler. For a cancellable action, let that handler evaluate the child decision before doing the parent work.
- `on_key(mut v,key,mods,move msg)` adds a focus-owned shortcut. The child's exact chord wins. Slot reserves Tab and Shift+Tab for traversal and unmodified Enter and Space for buttons. On fields, only function keys and hotkeys are eligible. All three methods return whether they registered a binding.

The [tests and measurements](slot.md) cover input delivery, nested references, rejected bindings, disabled states and scene cost. Slot is local until a revision containing it is approved.

## Portal

A [Portal](../plasma/portal.blood) declares content once, as a sibling of the scrolling workspace in the window's root stack. The caller controls visibility, focus changes and cleanup. Search the gallery for **Portal** to try [Show tip and Open shortcuts](../examples/gallery/focus.blood).

```blood
let portal = plasma.Portal { host: ui.key("shell"), origin, owner: root.current() }
let layout = plasma.PortalLayout { align: .End, justify: .Start, pad: ui.Insets.all(12.0) }
let shown = portal.render(mut v,root,"help",layout) { mut v =>
    plasma.button(mut v,"dismiss","Dismiss",.Normal,p,.Dismiss)
}
```

- Pass the root stack's ID as `host`. The `origin` must be an existing ID in that window's base content. Use a stable ID per logical source and a fresh ID if the source is replaced. The detached destination is `portal.id("help")`. Its Dismiss button has the ID `portal.id("help").child("dismiss")`. The source and destination share no scroll clip.
- Supply the `FocusScope` for the surface being drawn. Capture the original token in actions and check it with `root.owns` before applying late work. A window lifetime needs its own Root View. An app that queues multiple nonmodal requests in the same scope must also check its own request ID.
- For nonmodal surfaces, call `render` last in the Content plane, after declaring the workspace. The full-window column passes through input. Give its panel bounds, style and actions. Default placement centers the children. `align`, `justify` and `pad` position them inside the window. Nonmodal controls follow the workspace in reader and Tab order. The caller can request focus on open and restore it on close.
- For a modal, first use `root.enter` with `portal.id(key)` as the requested layer ID. In the Layer plane use `portal.trap(mut v,root,key,title,p,move dismiss)` with the active owner. This reuses [Focus Trap](#focus-trap) and its Close action. A nested surface keeps the stable base origin, while the focus stack remembers the particular button to return to in the parent. Handle dismissal with `root.leave`.
- Both methods return false without invoking the body for a missing origin, wrong host or owner, duplicate key or wrong layer. If the app retires a source, clear its request and unmount dependent focus scopes in the same model update. Rendering never changes application state.

[Tests and measurements](portal.md) cover the boundary. Use [Dismissable Layer](#dismissable-layer) for outside gestures. Use the [window stack](#overlay-and-dialog-stack) for priority among independent overlays. Use [Placement](#placement-and-collision) for trigger-relative geometry. Portal stays within one native window.

## Placement and collision

Try **Focus trap → Placement**. Activate **Anchor**. Use the arrow keys or **Move** to visit each corner. Change the preferred edge, alignment or reading direction. Escape on the card returns to Anchor. Press it again there to return to Placement.

```blood
let policy = plasma.Placement {
    edge: .Below, align: .Start, direction: direction, scale: scale,
    gap: 6.0, inset: ui.Insets.all(12.0)
}
let result = policy.at(scene,trigger,ui.Size { w: 216.0,h: 132.0 })
```

Read the [committed trigger](placement.md#coordinate-contract) after the scene steps. On a missing result, hide the panel and retire its interaction state. Pass the resolved direction of the trigger and the current pixels per point. Use logical point dimensions. When declaring the next frame, use `out.layout()` on the left-to-right root [Portal](#portal) and give its body `.Fixed(out.rect.w)` and `.Fixed(out.rect.h)`. Recompute when the trigger or viewport changes. Supply physical insets to exclude chrome and clipped regions.

When the parent already knows its next layout, call `policy.place(anchor,viewport,size)` directly. The [gallery](../examples/gallery/placement.blood) uses the same local coordinate space for its controlled trigger and card, so both move in one frame. A trigger owned by a different subtree can use the [committed portal path](../examples/gallery/placement_tests.blood).

- `.Above` and `.Below` use logical horizontal alignment. The inline edges `.Start` and `.End` mirror in RTL and align vertically. All four accept `.Start`, `.Center` and `.End` alignment.
- `Placed.edge` reports the resolved logical side. `flipped` means the preferred side lacked room and the opposite had more. `shifted` means the cross-axis origin needed correction. `shrunk` means the caller must reflow, scroll or decline the smaller offer.
- Geometry is independent of open state and focus. The gallery delegates both to [Popup](#popup). See [interaction and performance evidence](placement.md).

### Absolute placement

When the caller already has a rectangle, `policy.absolute(request,viewport)` fits it inside the inset viewport. The [gallery](../examples/gallery/placement.blood) uses this to keep the movable button inside the board, then places a popup relative to that button.

```blood
let requested = ui.Rect.new(if demo.right { width-84.0 } else { 0.0 },
    if demo.bottom { board.h-m.control } else { 0.0 },84.0,m.control)
let .Some(origin) = spec.absolute(requested,board) else { return }
let anchor = origin.rect
```

Coordinates are physical left and top offsets in logical points. Fractional positions survive. Only the insets apply. Direction, alignment, gap and scale do not change the rectangle. The result keeps the policy edge as metadata and never flips. Check `shifted` for a changed origin and `shrunk` for smaller dimensions. Invalid rectangles or an exhausted viewport return `.None`. Use one coordinate space for both arguments. The caller chooses whether to reflow or reject a smaller offer.

## Popup

Open **Focus trap → Placement → Anchor**. The [interactive example](../examples/gallery/placement.blood) uses one [Popup](../plasma/popup.blood) in the board's own coordinate space. Choose the window stack as the host to put the same control outside a scrolling container.

```blood
let popup = plasma.Popup.new(host,trigger,"tools")
let panel = popup.panel()
let actions = [plasma.FocusTarget { id: panel.child("close") }]
let order = [plasma.FocusTarget { id: trigger }]
let request = popup.request(root)
```

Emit the open request from the closed trigger. Handle it in the update callback with current enabled targets and the available [placement](#placement-and-collision). Pass `.None` when the content cannot use the available dimensions. Mark the trigger `ui.EXPANDED` while the popup is visible. A trigger toggle while open should send the current layer's `.Close` request.

```blood
let opened = popup.open(mut root,mut cmds,request,offer,order,actions)
```

The initial child defaults to the first enabled target. Pass an explicit initial ID and an optional `plasma.OverlayPolicy` after the children to override it. Generate a fresh request when another peer opens. The root generation rejects delayed requests and a request issued while already open. Invalid requests send no focus command. Construct the same descriptor each draw, using the same host, trigger and destination key. The stack stores the lifetime. No second open flag or retained layout is needed.

```blood
let box = ui.Box { pad: ui.Insets.all(8.0) }
let shown = popup.render(mut v,root,"tools",offer,box) { mut v,move layer,move _placed =>
    plasma.button(mut v,"close","Close",.Normal,p,.Dismiss(layer.request(.Close)))
    v.on_key(.Escape,ui.Mods {},.Dismiss(layer.request(.Escape)))
}
```

- Draw after the trigger in the chosen stack. The positioned column passes input through. The panel owns the hit rectangle and takes its size from the current offer. Set padding, gap and appearance on the supplied box. Content can adapt to the resolved side and available size. Keep IDs stable across a flip, shift or resize.
- `popup.layer(root)` gives the visible peer, including when another nonmodal peer is above it. `popup.registered(root)` also finds a peer suspended behind a dialog. For delayed actions check the captured lifetime before applying effects.
- For native outside dismissal, call `popup.host(mut gesture,root,scene,event,branches)` before normal routing for the top peer. It exempts the trigger and supplied branch rectangles. Forward Pass, stop Consume and dispatch Request to the model. This optional filter also handles plain Escape. Keep it installed on the restored trigger to suppress key repeats until a fresh Escape. For an editor that needs Escape first, call [DismissGesture.host](#dismissable-layer) with the trigger among its branches and bind Escape at the controls.
- Accept a request with `popup.dismiss(mut root,mut cmds,request,order)`. Close, Escape and Outside return to the surviving opener or a fallback. To opt into dismissal on focus departure, enable the policy flag and use `layer.focus(root,scene,branches)` after a committed focus change. Include the trigger in those branches. FocusOutside preserves the new target.
- Before losing an anchor, call `popup.unmount(mut root,mut cmds,layer,scene,surviving)` with the last committed scene. Only the top peer with focus inside restores it. Use `root.forget_overlay(layer)` instead when navigation already supplies a target. Cancel the window's in-progress outside gesture when retiring its owner. A missing trigger or offer suppresses drawing without mutating the model.

See the [contract and checks](popup.md). Popup is nonmodal. Use the [window stack](#overlay-and-dialog-stack) for a modal owner.

## Popover

Open **Focus trap → Popover → View options**. [Popover](../plasma/popover.blood) adds a named interactive dialog, optional description and localized Close button to an anchored panel. The [gallery](../examples/gallery/popover.blood) uses the same two column toggles with ordinary traversal and with a modal barrier.

```blood
let pop = plasma.Popover.new(host,trigger,"columns","Visible columns",
    .Nonmodal,"Choose details for recent files.")
let first = plasma.toggle_id(pop.panel().child("dates"))
let children = [plasma.FocusTarget { id: first }]
let order = [plasma.FocusTarget { id: trigger,disabled: locked }]
```

- Use a stable trigger in the content plane. Declare it with `pop.trigger(mut v,root,"options","View options",spec,p,{ ev => .Columns(ev) })`. The button path must equal `trigger`. The helper handles disabled and expanded states. Give the panel a nonempty title. The description defaults to empty.
- On `PopoverEvent.Show(token)`, accept with `pop.open(mut root,mut cmds,token,offer,order,children,first)`. Supply a current [placement](#placement-and-collision) in logical window coordinates. The requested initial ID must be enabled. Omit it to start on Close. Missing or disabled initial actions also fall back to `pop.close_id()`. Disable a trigger in both the spec and the focus order.
- Render after content in the same window stack. Use the Content plane for `.Nonmodal` and the active Layer plane for `.Modal`. Recompute the offer when geometry changes. Include space for the header, description, padding and action rows. Return a usable size or retire the panel before losing the offer. Use the resolved dimensions to adapt the body.

```blood
let drawn = pop.render(mut v,root,"columns",offer,p,words,
    { ev => .Columns(ev) }) { mut v,move layer,move _placed =>
    plasma.toggle(mut v,"dates","Dates",plasma.ToggleSpec { pressed: dates },
        p,.ToggleDates(layer))
}
```

- Pass the captured layer with delayed actions. Compare it to the current top before applying edits. Accept `PopoverEvent.Dismiss(request)` with `pop.dismiss(mut root,mut cmds,request,order)`. Hosts can decline requests. Keep the same mode, key and opener until the registration is retired.
- Feed `pop.host(mut gesture,root,scene,event)` before ordinary window dispatch. Stop on Consume or Request and send requests to the same dismissal handler. Forward Pass. After routing input, use `pop.departure(root,scene)` to detect genuine nonmodal focus departures. A successful departure keeps the destination. Clear the gesture when closing. See [both hooks](../examples/gallery/popover.blood).
- Check `pop.registered(root)` before removing an opener. Call `pop.unmount(mut root,mut cmds,layer,scene,surviving)` with its lifetime and the last committed scene. A modal owner retires its descendants. A covered peer leaves the active dialog alone.

The Linux bridge exposes the title as the dialog name and the optional explanatory label through a DescribedBy relation. See [behavior and evidence](popover.md).

## Notifications

Use [ToastQueue](toast-queue.md) for order and time, and [Toast](toast.md) for the visible notification. Open **Status → Notifications** in the [gallery](../examples/gallery/notifications.blood). The sample stores a nonzero key for each kind of message and keeps application data outside the queue.

```blood
// Update. The clock uses monotonic nanoseconds.
let accepted = queue.push(1,5_000_000_000u64,now)
queue.pause(hovered || focused,now)
let changed = queue.advance(now)
let wake = queue.wakeup()

// Draw the visible item. Capture this exact generation for both buttons.
if queue.key() == 1 {
    let token = queue.token()
    let toast = plasma.Toast { title: "Mix saved",tone: .Success,action: "Undo" }
    toast.render(mut v,"toast",p,.Undo(token),.Dismiss(token))
}
```

When handling a button, call `queue.dismiss(token,now)` before applying the action. A false result means the displayed item has changed. Join the wakeup with the other window deadlines and use `Toast.priority()` for committed announcements. The [gallery checks](toast.md#gallery-verification) cover promotion, focus return and CPU use.

## Hover surfaces and side panels

Open **Button → Surfaces** in the [gallery](../examples/gallery/surfaces.blood). The application stores control state and joins pending deadlines with its window schedule. Rendering uses the window root and the active focus scope.

| Control | Entry points | Gallery interaction |
| --- | --- | --- |
| [Tooltip](tooltip.md) | `Tooltip.observe`, `wakeup`, `dismiss`, `Tooltip.describe`, `Tooltip.surface` | Hover over Save for 500 ms or focus it with Tab. Escape hides the hint. |
| [Hover Card](hover-card.md) | `HoverCard.new`, `pointer`, `focus`, `wake`, `render` | Move from Studio into the preview or press Enter to reach its action. |
| [Sheet](sheet.md) | `Sheet`, `RootView.enter`, `DismissableLayer` | Open Details, change a setting and press Escape to return. |
| [Drawer](drawer.md) | `Drawer.new`, `resize`, `drag`, `key`, `snap_to` | Open Activity. Drag the handle, press Up or Down, or jump to a stop with Home or End. |

[Private input checks and measurements](surfaces.md) cover all four controls.

## Menu

Open **Button → Menus**. [Menu](../plasma/menu.blood) covers a dropdown, the arrow half of a split button and a context menu with one list of entries. The [gallery](../examples/gallery/menus.blood) shares one `MenuState` between all three, since a window has one menu open at a time.

```blood
let entries: Vec<plasma.MenuEntry> = [
    plasma.MenuEntry { label: "Undo",hint: "Ctrl+Z" },
    plasma.MenuEntry { label: "Wrap lines",kind: .Check(wrap),stays: true },
    plasma.MenuEntry { label: "Move to",kind: .Submenu },
    plasma.MenuEntry { label: "Archive",depth: 1 },
    plasma.MenuEntry { kind: .Rule },
    plasma.MenuEntry { label: "Delete",danger: true },
]
let menu = plasma.Menu.new(host,trigger,"edit-menu","Edit")
menu.trigger(mut v,s.menu,root,"edit","Edit",plasma.ButtonSpec {},p,{ ev => .Menu(ev) })
```

- Entries are one flat list in reading order. The entries of a submenu follow it with a `depth` one higher. Four levels are drawn. Kinds are `.Action`, `.Check(on)`, `.Radio(on)`, `.Submenu`, `.Heading` and `.Rule`. A `hint` shows a shortcut. It does not bind one. Set `stays` to keep the menu open after a choice.
- `menu.trigger` declares a button that opens the menu on a press, on Down at the first entry and on Up at the last. `menu.arrow` declares the narrow second half of a split button. Its button is `plasma.menu_arrow_id(id)`, so pass that ID as the trigger. Follow a list row with `menu.context(mut v,root,send)` to open at a right press, or below the row with Shift+F10.
- Handle every event with `menu.handle(mut s.menu,mut root,mut cmds,entries,ev,order,rtl,send)`. It returns the index of a chosen entry. `order` is the focus order that remains when the menu closes, with the trigger first.
- Render last in the window's root stack with `menu.render(mut v,s.menu,root,entries,p,words,send)`. The panel flips and shrinks to stay inside the window. A long menu scrolls to the focused entry. A right press outside closes it, and on another row with a menu it opens that one.
- Pass `menu.host(mut s.menu,root,scene,event)` each event before ordinary dispatch and stop on Consume or Request. After input and after each scene step call `menu.settle(mut s.menu,root,mut scene,entries)` and send its result back to `handle`. It places panels beside their opener and moves focus into them.
- Call `menu.unmount` before removing the opener or leaving its page.

| Key | Result |
|---|---|
| Down, Up | Next or previous entry in this level. Wraps, and skips disabled entries, headings and rules. |
| Home, End | First or last entry of this level. |
| Right, Left | Open or close a submenu. Swapped in a right-to-left layout. |
| Enter, Space | Choose the entry or open its submenu. |
| Letters | Move to the next entry that begins with them. A repeated letter steps through its entries. |
| Escape | Close one level, then the menu. Focus returns to the opener. |
| Tab | Close the menu and return to the opener. |

Moving the pointer toward an open submenu keeps it open while crossing other entries. Each entry announces its name, shortcut or submenu, position and state. Blood 0.0.25 has no menu role and no Menu key, so entries are exposed as buttons, switches and radios in a named group and the keyboard opens a context menu with Shift+F10 only. Menus cannot open inside a dialog yet.

## Dialog

### Custom modal surface

Use `Dialog.surface` for a panel with its own header or scrolling regions. The Navigation group in the [gallery](../examples/gallery/focus.blood) uses this layout.

```blood
let dialog = detail_dialog(false)
let layout = plasma.PortalLayout { pad: ui.Insets.all(p.tokens.space.group) }
let box = ui.Box { max_w: 368.0, max_h: 256.0, pad: ui.Insets.all(p.tokens.space.panel),
    gap: p.metrics().panel_gap, style: plasma.card_style(mut v,p) }
let _ = dialog.surface(mut v,root,portal,"detail",p,layout,box,
    { r => .Trap(.Dismiss(r)) }) { mut v,move active =>
    v.row("header",ui.Box { align: .Center }) { mut v =>
        let title = plasma.type_style(mut v,p.tokens.type_scale.heading,ui.FACE_SEMIBOLD,p.text)
        v.text("title",dialog.title,title)
        v.describe_heading()
        v.space()
        plasma.button(mut v,"close","Close",.Normal,p,.Trap(.Dismiss(active.request(.Close))))
    }
    v.scroll("body",ui.Box { h: .Fill, gap: p.metrics().panel_gap }) { mut v =>
        v.text_box("dialog-description",dialog.description,.Fill,.Hug,hint)
        bindings(mut v,p,["Next control","Previous control","Leave group"],["Tab","Shift Tab","Esc"])
        plasma.button(mut v,"pin",if pinned { "Unpin group" } else { "Pin group" },.Normal,p,.Trap(.ReviewPin(owner)))
    }
}
```

The title names the modal for accessibility. The callback draws all visible content, including the title and a reachable Close action. Supply focus targets when entering and apply dismissal requests through `Dialog.dismiss`. The two modal input barriers and Escape request remain in place. The box and portal layout control size and placement. This path does not create a description, header, scroll body or footer from the dialog fields. Use a scroll named `body` if you use the dialog reveal helpers. To expose a description through the [Linux screen reader bridge](semantics.md), draw it with the key `dialog-description`, either directly in the panel or directly in that `body` scroll.

### Standard dialog

`Dialog.body_padding` sets the scrollable content insets and defaults to three logical points on every edge. `Dialog.with_intro` accepts a callback before the body for controls that stay below the title as the content scrolls.

Search for **Dialog** in the gallery and open **Focus trap → Open shortcuts**. Try **Navigation** for a short dialog. In **Workspace**, Shift+Tab from Close reaches the last action. Page Down or the wheel scrolls the list under the fixed header. Workspace ignores an outside click. Escape or Close returns to the group list.

Use [Dialog](../plasma/dialog.blood) inside the current window's Layer plane. Keep the trigger in the base scene. Enter with `RootView.enter`, the [portal](#portal) destination as the entry key, and a snapshot of the live parent and child focus orders. Put `plasma.focus_close_id(entry.key)` first for a safe fallback. Set `entry.initial` to choose another enabled action.

```blood
let spec = plasma.Dialog { title: "Workspace", description: "Keyboard shortcuts",
    width: 424.0, max_height: 334.0, outside: false }
let portal = plasma.Portal { host: ui.key("shell"), origin: open, owner: root.current() }
let shown = spec.render(mut v,root,portal,"detail",p,words,
    { request => .Dismiss(request) }) { mut v =>
    plasma.button(mut v,"pin","Pin group",.Normal,p,.Pin)
}
```

- Use a short, nonempty title. The heading and localized Close button stay above the body. A short, optional description stays visible with the header. Put longer explanation in the scrolling body. The Linux accessibility bridge exposes its relationship through DescribedBy. Keep the title short enough for the smallest intended host.
- The preferred width defaults to 368 logical points. A zero height limit uses the available viewport. Short content fits naturally. The size limits leave the theme's outer gap. The viewport wins over the preferred minimum of 216 × 144 points. Provide room for a readable heading and at least one action.
- Bind actions relative to `plasma.dialog_body(entry.key)`. If the body can overflow, call `plasma.dialog_tab(mut scene,root,owner,order,reverse)` before native Tab routing. Include Close, every body action in reading order and current disabled flags. Dispatch the returned ID to `cmds.focus` in the same event. Recheck the owner before accepting a delayed message. Use `dialog_page(mut scene,root,owner,up)` for page keys the body can claim. The return value tells you whether the offset changed.
- After a resize or custom initial focus, call `plasma.dialog_reveal(mut scene,root,owner)` once against the updated layout. Calling it on every redraw would fight wheel scrolling. These helpers handle one scroll body. Nested scroll areas and virtualized children need their own navigation.
- Intercept [outside gestures](#dismissable-layer) against the top layer. Pass requests to `spec.dismiss(mut root,mut cmds,request,parent)` with the current policy. Both `outside` and `escape` default to true. Setting either to false vetoes that reason. Explicit Close stays available. Unmount a disappearing owner with `root.unmount` and the surviving parent order.

See the [working gallery](../examples/gallery/focus.blood), [checks](dialog.md) and [captures](screenshots/README.md#dialog).

### Pinned footer

Use `Dialog.with_footer` with the same arguments as `Dialog.render`, followed by a second view callback for the footer. The header and footer stay visible as the body scrolls. Keep the footer short enough to leave room for content at the smallest supported height. The gallery shows a shortcut count and pin status in **Focus trap → Open shortcuts → Workspace**.

Put one action in the footer or group several in a nested row. Append their full IDs to the dialog focus order. Below 200 logical points of panel height the description scrolls with the body to reserve one control height for the viewport. For a button keyed `apply`, use `plasma.dialog_footer(owner.id()).child("apply")`. Moving focus into the footer preserves the body's scroll position. Close returns the viewport to the top. The [tests](../examples/gallery/dialog_tests.blood) cover a fixed summary and a focusable footer action.

## Shortcut sheet

Open **Focus trap → Search shortcuts** in the gallery. Type `workspace` for a group, `close` for a command or `Control W` for the spoken form of a key combination. Page Down and Page Up scroll through the list. Tab cycles between the filter and Close. Escape returns to the button.

[ShortcutSheet](../plasma/shortcut_sheet.blood) displays a reference. Use [keyboard navigation](keyboard.md) to handle the shortcuts themselves. Keep each group's entries together in display order. An empty group omits its heading. Supply the visible keys in platform order and set `spoken` when symbols or abbreviations need explaining.

```blood
let sheet = plasma.ShortcutSheet {}
let rows = [
    plasma.ShortcutEntry { group: "Files", command: "Open", keys: "Ctrl+O", spoken: "Control O" },
    plasma.ShortcutEntry { group: "Files", command: "Save", keys: "Ctrl+S", spoken: "Control S" }
]
let _ = sheet.dialog.with_intro(mut v,root,portal,"reference",p,words,
    { request => .Dismiss(request) },{ mut v =>
    sheet.search(mut v,p,query,{ move text => .Filter(move text) })
}) { mut v =>
    plasma.shortcut_rows(mut v,p,rows,query,words.empty)
}
```

Follow the [Dialog](#dialog) entry and dismissal steps. The sheet sets `Dialog.body_padding` to align its rows with the title. Route Page Up and Page Down through `plasma.dialog_page`. Use `plasma.shortcut_filter_id(owner.id())` for initial focus. Include that field and `plasma.focus_close_id(owner.id())` in the focus order. Store the query in the host, ignore edits from a dismissed scope and clear it on close. Filtering ignores case and surrounding spaces. An empty query shows all entries.

Localize `sheet.dialog.title`, `sheet.filter`, the entries and the [Labels](../plasma/localization.blood) values for Close and no matches. See the [gallery host](../examples/gallery/focus.blood) and [interaction tests](../examples/gallery/shortcut_sheet_tests.blood).

## Alert Dialog

Use [Alert Dialog](../plasma/alert.blood) for a decision that needs an explicit answer. In the [gallery](../examples/gallery/alert.blood), open **Confirmation → Review test** for an immediate result. **Clear history** runs a cancellable simulation. The first attempt fails and Retry succeeds.

```blood
let spec = plasma.AlertDialog {
    title: "Clear sample history?",
    description: "This clears all demo entries. You can’t undo it.",
    action: "Clear history",
    destructive: true,
    pending: "Clearing sample history…",
    failure: "History is busy. Nothing was cleared."
}
let portal = plasma.Portal { host: ui.key("shell"), origin: opener, owner: root.current() }
let shown = spec.render(state,mut v,root,portal,"review",p,words,
    { request => .Alert(request) })
```

1. Keep one `plasma.AlertState.new()` per decision. Call `spec.open(mut state,mut root,mut cmds,owner,key,opener,parent)` with the parent focus owner, the full destination key such as `ui.key("shell").child("review")`, and the current parent focus order. Keep the opener mounted. A successful open focuses Cancel. The title, description, action, pending, failure and retry labels must contain text. An empty label or one containing only Unicode whitespace or control characters prevents opening.
2. Render in the active Layer plane. Keep the question and actions short. The explanation can scroll. Pass a localized `Labels` catalog for Cancel and translate the other strings in the spec. Set `disabled` to block acceptance. The current spec is rechecked on delivery. Keep the target of a decision fixed for its lifetime. Retire it and open a fresh instance if the target changes.
3. Before normal window routing, call `state.host(mut gesture,root,mut scene,event)`. Consume a true result. The host protects focus during outside clicks, handles page keys and filters held activation keys. Also apply `plasma.alert_repeat(event)` while the trigger has focus. Tab and Shift+Tab wrap between the available actions. Enter or Space activates the focused button. Escape cancels.
4. Dispatch the captured request once through `spec.handle(mut state,mut root,mut cmds,request,parent)`. Ignore `.Ignore`. A `.Start(ticket)` result authorizes one attempt. A `.Cancelled` result closes the decision. On `.Stop(ticket)` cancel the matching in-flight work. The library cannot undo an external operation. Use the pending flow only for cancellable work. For immediate decisions, call `finish` in the same update.
5. Pass the original ticket to `state.finish(mut root,mut cmds,ticket,success,parent)`. Success restores the opener or a surviving neighbor. Failure enables Retry and returns focus to Cancel. A false return means the result was rejected. On teardown, stop any `state.pending()` work and use `state.unmount(mut root,mut cmds,owner,parent)` before removing the parent. Drop state with the window.
6. Use `state.phase()` to announce Busy and Failed after a committed update. The [gallery service](../examples/gallery/alert.blood) supplies the deadline and simulated result. The library owns no timer. The optional Linux adapter exposes Alert, Modal, Busy and DescribedBy. The generic Blood tree exposes Dialog, heading, text and button states. See [verification](alert-dialog.md) and [screenshots](screenshots/README.md#alert-dialog).

## Dismissable Layer

Use [Dismissable Layer](../plasma/layer.blood) for controlled dismissal within one window. Search for **outside** in the gallery and open **Focus trap**. Try an outside click in Navigation, a drag that finishes outside, and the outside-click veto in Workspace. Confirmations that require a deliberate response can keep using `Portal.trap`.

```blood
let layer = plasma.DismissableLayer.modal(owner)
let shown = portal.dismissable(mut v,root,"shortcuts","Keyboard shortcuts",p,words,layer,
    { request => .Dismiss(request) }) { mut v =>
    groups(owner,mut v,p)
}
```

A managed layer uses its current `FocusScope` and `owner.id().child("panel")`. The existing Close button and Escape now send different reasons. The child keeps first refusal on Escape. A policy with `escape: false` vetoes that reason in `accepts`. The explicit Close action stays available. The application may decline a request, for example while an editor has unsaved changes.

```blood
// In the update handler, rebuild the policy from the live model.
let current = plasma.DismissableLayer.modal(root.current())
if current.accepts(root,request) {
    let _ = root.leave(mut cmds,current.owner,parent_order)
}
```

Keep a `plasma.DismissGesture.new()` per window. Feed only the top layer before normal input dispatch. With polled events use `gesture.host(layer,root,scene,event,branches)`. For a custom scene driver, use `gesture.route(layer,root,scene,input,branches)` for primary pointer events in window points, resize and cancellation. Pass an empty list for no extra inside regions. Both return a `DismissRoute`.

- `.Pass` continues normal routing. A press inside belongs to its child even if released outside. Secondary buttons, IME and keys stay with the host. The polled helper consumes auto-repeats of plain Escape so a held key cannot pop a second layer.
- `.Consume` stops delivery. A consumed press leaves focus in place. Moving over four logical points, entering the panel, leaving the window or setting `outside: false` prevents a request.
- `.Request(r)` stops delivery and dispatches the application's dismissal message once on primary release. Keep it consumed even when the application declines. Acknowledge real focus, blur and accessibility host events independently.

Use `gesture.cancel()` on teardown, capture loss and replacement. The host helper handles blur, quit and resize. Keep the modal viewport barrier in the scene. The filter adds no hidden hit target and cannot replace that barrier for keyboard and reader isolation.

For a nonmodal card supply `DismissableLayer { owner: root.current(), panel: card_id, instance: serial, focus_outside: true }` with a fresh nonzero instance per open. Pass the IDs of additional inside regions such as a trigger or another panel in `branches`. These must have visible, unclipped rectangular bounds. Call `layer.focus(root,scene,branches)` after a committed focus transition. It checks ancestry, ignores empty focus on blur and can request `.FocusOutside`. When accepting this reason, keep the user's new focus. For an intentionally interactive workspace omit the pointer filter. Bind Escape to the card's own controls and validate the lifetime before restoring its opener. See the [gallery host](../examples/gallery/focus.blood) and [tests](layer.md#scene-tests).

## Overlay and dialog stack

Use the window's existing [RootView](#root-view) as the [stack](../plasma/stack.blood). Search **stack** and open **Focus trap → Show tip → See groups → Navigation → Pin group**. The card yields to the first dialog, which yields to the group and then to the confirmation. Cancel starts focused. Only a deliberate Pin or Unpin changes the summary.

### Nonmodal panels

```blood
let entry = plasma.FocusEntry { key: card, opener: trigger }
let peer = root.show_overlay(mut cmds,owner,entry,[
    plasma.FocusTarget { id: trigger }
],[
    plasma.FocusTarget { id: card.child("close") },
    plasma.FocusTarget { id: card.child("groups") }
])
```

Pass the base owner captured during draw. Use the actual panel rectangle ID for the key. The optional final argument is a `plasma.OverlayPolicy`. Its defaults allow outside and Escape requests and leave focus departures alone. A missing or disabled opener, duplicate or invalid key, empty enabled child order, covered base or foreign owner returns `.None` without moving focus. Success returns a fresh `DismissableLayer`. Keep that value for delayed events and owner removal.

In the Content plane draw `0..root.overlay_count()` in order using `root.overlay_at(i)` and [Portal.render](#portal). The last peer draws above its siblings. Give each panel a blocking style inside the pass-through positioning container. A modal suspends the peer list, so rendering this loop also removes covered controls from the reader tree. A nonmodal peer does not change `root.depth()` or trap Tab. Supply a dedicated Escape binding on the card. Leave the backdrop filter off to keep workspace actions available.

### Priority and return

```blood
// Capture during draw. Guard again in the update handler.
if root.top_layer() is .Some(layer) {
    let request = layer.request(.Close)
    let _ = root.dismiss_layer(mut cmds,request,order)
}
```

- `top_layer()` returns the innermost modal with its standard panel policy, then the newest visible peer, then `.None`. Handle gestures against that layer alone. Reject or accept a particular request once. For custom modal policy, veto in the handler or use [Dismissable Layer](#dismissable-layer) and `leave` directly.
- `dismiss_layer` matches the current token and policy, closes one surface and restores its opener in the supplied surviving order. A nonmodal `.FocusOutside` preserves the user's new focus. Ignore rejected requests. Do not retry them on another layer.
- Use `enter` for a child and `replace_dialog(mut cmds,owner,key,children,initial)` to switch the active dialog in place. The optional initial target falls back to the first enabled child. Replacement rejects an ancestor key or absent target without changing the stack. It renews the token and retains the opener even for the same key.
- `forget_overlay(layer)` removes a departing peer without posting focus, including during modal suspension. If a modal's source also vanished, unmount its owner with the surviving order in the same update. `unmount` removes that dialog and its descendants, restoring once. Cancel any armed gesture on transitions. On window teardown call `close()` and use a new lifetime ID on reopen.

See the [gallery handler](../examples/gallery/focus.blood), [scene tests](../examples/gallery/stack_tests.blood) and [verification record](stack.md). All state is local to one window.

## Root View

Create one [RootView](../plasma/root.blood) in application state per mounted window. The host chooses a unique lifetime ID, for example `plasma.RootView.new(ui.key("windows").index(serial))`. Increment the serial on each open, even when reusing a window name. The single-window gallery uses a constant. In the [two-window fixture](../scripts/native/atspi/windows.blood) the hosts supply distinct IDs. The scene key, here `"shell"`, determines the control paths and may be identical in separate windows.

The root accepts the current [theme and appearance](#theme-and-size) as controlled values. Both rendering passes receive the same resolved colors and density. This keeps changes to system preferences, accents and spacing visible without remounting the layer. No host callbacks run during draw.

```blood
s.root.render(mut v,"shell",s.preferences(),s.system) { mut v,move p,move plane =>
    if plane is .Content { workspace(s,mut v,p) }
    if plane is .Layer(owner) {
        plasma.confirmation(mut v,"review",plasma.Confirmation {
            title: "Start a test session?", detail: "Use simulated input only.",
            action: "Start test", button: plasma.ButtonSpec { kind: .Warning }
        },p,.Cancel(owner),.Accept(owner))
    }
}
```

The example has a single managed confirmation. For several surfaces, route the layer by `owner.id()` or by the current page as in [the gallery](../examples/gallery/view.blood). The active layer supplies its own barrier, keyboard handling and accessibility semantics. Content stays mounted under it. Parent layers keep their return addresses but only the top layer draws. A custom layer without a barrier does not automatically block input.

- `current()` returns the active focus scope. Capture it in action messages. Check `owns(owner)` before changing model data. Compare the complete token, since reopening a layer can reuse the same render path.
- `enter(mut cmds,owner,entry,parent,children)` moves focus to the initial live child. `leave(mut cmds,owner,parent)` closes just the current layer. `unmount(mut cmds,ancestor,parent)` removes a subtree. `repair(mut cmds,owner,focused,before,after)` handles reordered, disabled or removed controls. These use the [existing focus contracts](management.md) and return whether the request took effect. `depth()` counts managed layers, excluding content.
- After committing a frame, call `notify(owner,priority,message)`. Only the active owner can update the live region. Forward a Polite or Assertive result once through the application's host. Silent needs no transport. A successful layer transition resets the single region. This service delivers accessibility announcements. Visual toast queues have their own roadmap entry.
- `close()` is idempotent and releases focus history and announcement text. An unattached root, including one created with `ui.Id.none()`, is inert. Use `attached()` to stop routing input. Invalidate the scene if the window remains open after detachment. The host still owns native window shutdown, descriptor watches and scheduling.

See [the root checks](root.md) for interaction, lifecycle and cost measurements. This API is local to the working tree.

## Window scheduling

Keep a [schedule](../plasma/schedule.blood) per window. A new visible window starts dirty. Call `invalidate(changed)` for each external update. True values accumulate until the next visible `begin`. Pass the actual scene step result, any pending submission and the requested display-link state to `take_present` once per step. The host still pumps input and services even when no frame is due.

```blood
let schedule = plasma.WindowSchedule.new()
let samples = plasma.Interval.new()
samples.start(std.perf.now_ns(),450_000_000)
// Inside each host turn, sample only when visible and due.
let now = std.perf.now_ns()
if schedule.visible() && samples.poll(now) {
    schedule.invalidate(update_samples(mut state))
}
if schedule.begin(mut scene) {
    let kind = scene.step_host_with(state,mut window,draw)
    let active = scene.wants_frame()
    let frame = plasma.FrameRequest { kind,pending: window.has_pending_submit(),active }
    if schedule.take_present(frame) {
        let _ = window.present(mut scene,kind,active)
    }
}
let wake = schedule.wakeup(samples.wakeup(),service_deadline)
let wait = wake.wait_ms(std.perf.now_ns(),2000)
```

`Interval.start` replaces the old periodic deadline. A zero period or an unrepresentable first deadline cancels it. `poll` consumes at most one tick and skips missed periods without shifting the cadence. `cancel()` immediately returns the interval to idle. Use the same monotonic nanosecond clock throughout.

Call `schedule.set_visible(false)` when the application hides its window and mirror the change on restore. Construct an initially hidden schedule with `WindowSchedule.new(false)`. A hidden schedule keeps service wakeups, suppresses visual deadlines and requests one fresh rebuild on restore. A repeating visual interval can be cancelled while hidden or left to coalesce on resume. Use `ui.Wakeup.join` for independent windows and convert to milliseconds once, after the last join. Recompute the wakeup each turn. The embedding host still owns input multiplexing and one-shot descriptor rearming. Mirroring an explicit hide is separate from detecting compositor occlusion.

The [plain gallery](../examples/gallery/main.blood) combines the Input Overlay sample clock and Switch animation with appearance events. The [reader gallery](../examples/accessible/main.blood) also services AT-SPI. See [the scheduling checks](scheduling.md) for hidden updates, cancellation and measurements.

## Motion

The local [`plasma.Transition`](../plasma/transition.blood) moves a decorative element between two endpoints. Keep one track per visual element in window state. Initialize it once with `plasma.Transition.rest(open)`. The logical state belongs to the application. Use it immediately for input, focus, selection, checked state and accessible labels.

```blood
// Before stepping the scene, after applying messages.
if slide.advance(open, .Panel, pref, now_ns) {
    scene.invalidate()
}

// During draw, scale the normalized value to the available travel.
let offset = slide.value() * travel

// Before polling, include the track even when advance returned false.
let wait = slide.wakeup().wait_ms(std.perf.now_ns(), other_wait_ms)
```

Supply monotonic nanoseconds and the same `ui.MotionPref` you pass to `scene.prefer` when preferences change. Handle logical changes through the normal scene update path. The first call that starts a slide can arm a wakeup without moving a pixel. Wait on the earliest outstanding deadline across tracks and other work. Do not add a repeating timer. Sampling after a missed deadline skips ahead.

| Input | Geometry behavior |
| --- | --- |
| Full | Control travels in 125 ms, Panel in 250 ms. Reversing retraces the eased path from the current position. Changing timing preserves the current position. |
| Reduced | Finish geometry immediately, including in-flight slides. Blood can still animate its fade, scroll and reveal channels. |
| Instant | Finish immediately and disable Blood scene motion when the host applies the same preference. |
| `slide.cancel(open)` | Settle at the supplied endpoint and disarm. Invalidate if the returned flag indicates a change. |
| `slide.wakeup()` | Idle at rest, otherwise At with a deadline capped at the end of the trip. |

The [gallery](../examples/gallery/motion.blood) uses an explicit, temporary preference. Blood 0.0.25 on Linux does not advertise desktop reduced-motion reporting. Hosts must supply that preference. See the [timing contract and verification](motion.md).

## Accessibility baseline

For current controls and desktop checks, start with the [accessibility guide](accessibility.md).

**Historical baseline before the [semantics pass](semantics.md), measured on 2026-12-26.** On Blood 0.0.24 at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`, a fresh `./run.sh --test` passed all 49 gallery tests. The [stock host probe](../scripts/native/check-a11y) returned `CAP_A11Y=0` with D-Bus headers present. The isolated adapter emitted an announcement with signature `sii` on a private session bus. Neither that signal nor Blood’s scene descriptions verify desktop speech.

| Surface | Evidence today | Remaining check |
|---|---|---|
| Text fields | [The field](../plasma/forms.blood) names its input. [Scene tests](../examples/gallery/consumer_tests.blood) find the input and error as separate nodes. | Verify that a focused field identifies its own help or error, including after correction and removal. |
| Choices | [Switches and checkboxes](../plasma/controls.blood) expose binary state. The tests check disabled switches, buttons and selected options. | Verify mixed state independently of checked and disabled states. |
| Dialogs | [Focus tests](../examples/gallery/focus_tests.blood) check the dialog name, heading and isolation of background controls. | Audit role and description relationships across controls. |
| Status messages | [Inline notices](../plasma/forms.blood) display a heading and text. Blood’s `Window.a11y_announce` checks the host capability. | Test announcement priority, duplicate suppression and the unavailable-host path. |

Blood's `pkg/ui/a11y.blood` exposes a parent ID, name, value and flags. It has no dedicated field for an error target or a mixed-state flag. The Linux package interprets the literal value `mixed` on an unchecked switch as indeterminate. It links a verified Plasma field note to the editor and keeps the field name stable. Ordinary scene readers still see the combined name. Keep errors and status visible regardless of host capabilities.

## Number Input and Form

Use [NumberInput](number.md#exact-decimal-drafts) for an editable decimal with separate committed ticks, bounded step actions, decimal point or comma and explicit commit or cancel. Supply the scale in the spec. With one decimal place, −15 ticks displays as −1.5.

```blood
let spec = plasma.NumberSpec { minimum: -60,maximum: 0,places: 1,step: 5 }
let .Some(gain) = move plasma.NumberInput.new(spec,-15) else { return }
```

Retain the editor and a [Form](number.md#validation-and-submission) in application state. Each submit validates in display order. The first field with a failing rule receives focus. A valid attempt yields a ticket for completion. Reset discards the pending ticket. The [channel example](../examples/gallery/channel.blood) keeps saved settings in memory.

## Labeled inputs

Use [Field and label](inputs.md#field-and-label) for a stable editor ID, a required indicator and a separate description that can switch from help to validation. Keep the `ui.TextField` in application state.

```blood
let spec = plasma.InputSpec { disabled: d.disabled }
let field = plasma.Field { label: "Track name",editor_key: "track-name",
    required: true,spec,note: .Help("Shown in the mixer.") }
field.render(mut v,"source",d.name,p,{ move change => .Inputs(.Name(move change)) })
```

[Input and group](inputs.md#input-and-group) cover size, read-only state, clearing, affixes and an optional action. Use [Textarea](inputs.md#textarea) for a retained multiline document with controlled rows or bounded auto-growth. See the [example](../examples/gallery/inputs.blood) for label gestures and document input routing in both hosts.

## Accessible fields and checks

`field` keeps a stable input ID. Supply the visible label and the note that applies to that input on this draw. A nonempty note follows the label in the accessible name. The value remains the editor contents. Empty help and errors behave like `.None`. The app chooses the next focus target if it removes a focused field.

```blood
plasma.field(mut v,"name","Source name",s.value,
    if s.value.trim().len == 0 { .Error("Enter a source name.") }
    else { .Help("Use the same name in OBS.") },
    p,{ move text => .Edit(move text) })

let spec = plasma.CheckboxSpec { state: .Mixed, disabled: false }
plasma.checkbox_with(mut v,"all","Select all",spec,p,.CheckAll)
```

`CheckboxSpec.state` accepts `.Unchecked` (default), `.Checked` and `.Mixed`. The indicator uses an empty box, a tick or a horizontal dash. In the working tree the label wraps inside a single clickable and accessible row. The owner resolves activation. In the [gallery](../examples/gallery/model.blood), both mixed and empty select all enabled files. A second activation clears them. Disabled controls retain state, skip Tab and reject activation. Space, Enter and pointer release can activate an enabled row.

Blood 0.0.25 has no separate checkbox role, mixed flag or described-by link. The checkbox uses a switch with the checked bit or the text `unchecked` or `mixed`. Field notes share the field name’s byte range in Blood’s declaration buffer. Recheck that layout on SDK upgrades. See [scene contracts and limitations](semantics.md#scene-contracts).

## Live announcements

A [Root View](#root-view) provides one live region through `root.notify`. For standalone regions, keep one `plasma.Announcements.new()` per region. Call it after a committed change, outside draw and event probes, with the same text the interface displays. The [gallery loop](../examples/gallery/main.blood) has one visible example at a time.

```blood
// Create once with the window.
let live = plasma.Announcements.new()

// In the host loop under ui.WindowHost, after a non-idle scene update.
let (priority,message) = state.feedback()
let event = live.observe(priority,message)
if !(event is .Silent) {
    let _ = window.a11y_announce_bytes(std.bytes.of_str(message),event is .Polite)
}
```

`.Status` requests polite delivery and `.Validation` requests assertive delivery. The application holds the window grant and posts the event. The window returns true only if the host accepts the post. Repeating the same text and priority is silent. A change of either is eligible once. A failed post is consumed. Pass empty text or call `live.clear()` after correction or removal to allow the same message again. The app must keep feedback visible even if the host cannot announce.

For another host, immediately handle `.Polite`, `.Assertive` or `.Silent`. Call `observe` once per change because it consumes the event. This helper keeps only the last message. A new long string may allocate when retained. The stock Linux host disables accessibility delivery. See the [independent client evidence](semantics.md#external-client).

## Optional Linux screen-reader bridge

The local [`plasma.atspi` package](../linux/atspi/package.blood) uses the public Blood 0.0.25 host ABI. It owns ATK registration for a standalone Linux application. Use one UI thread and a single application name across all windows. A process that already owns ATK or runs another GLib main loop needs separate integration. Plasma controls remain platform independent.

Add the package as a workspace member and grant `Dep { name: "plasma.atspi", allow_ffi: true }` to the Linux entry package alongside its normal UI grant. The [example manifest](../examples/accessible/package.blood) and [complete loop](../examples/accessible/main.blood) show the grants and calls. Include the matching SDK's `pkg/ui` headers, ATK 2.50 or newer, ATK Bridge and GIO when compiling C. The [compiler wrapper](../scripts/native/atspi/cc) sets the include flags for this checkout. The new package is absent from the existing Git pin.

1. Provide `ui.WindowHost` and `plasma.atspi.Host`. Open one `plasma.atspi.Bridge.open(window,app,title)` per open window. Close the bridge before closing its window, including early exits.
2. Call `bridge.pump()` on the UI thread before stepping the scene. Forward each event to `bridge.observe(event)` and route it normally. Use `window.poll_window` so the application can observe focus, blur and resize.
3. Call `bridge.publish(window,scene,!(kind is .Idle))` after each committed step and presentation decision. Include idle turns so a new bus can receive a full snapshot. Never publish speculative input layouts. Each window owns its tree even if windows share control IDs.
4. After a committed change, call `live.observe` once. For an eligible event, use `bridge.announce(window,message,event is .Polite)`. Failed announcements stay consumed to avoid stale speech after reconnect.
5. Pass `bridge.wait_ms(application_deadline_ms)` to `window.poll_window`. This rearms the one-shot watcher and limits the wait to the nearest GLib deadline. Keep all application timers independent.

For a Plasma dialog, Blood stores the title in the value. When the packed dialog has an empty name and the same bytes appear in its heading, the bridge moves the value to the accessible name. It recognizes the header/title and direct title paths used by the Focus Trap and Confirmation examples. It leaves existing names, mismatches and other roles untouched. Only the optional adapter's packed copy changes.

If a host advertises `CAP_A11Y`, it owns native delivery and the bridge delegates announcements to it. On Linux without a configured bus, the app retains its visible feedback and keyboard operation. The adapter reads committed single-line text and selection. It exposes [slider values and bounds](slider.md#linux-slider-reader). Text editing and setting slider values through AT-SPI remain open. See [platform evidence and limits](semantics.md#linux-package-verification).

## Controls and styles

Use the `plasma` namespace. Each call in the table takes `mut v: ui.View<Msg>` before the arguments shown. Use a stable string key unique in the parent scope. Labels, details and values are strings. Dimensions are `f32` logical pixels. Style IDs belong to the current view. The app updates its model when it receives a message and supplies current state on the next draw.

| Call after the view argument | Behavior |
| --- | --- |
| `type_style(size, face, color)` | Text style using a `u8` face and RGB color. |
| `card_style(p, edge = .None)` | Rounded surface for a Blood row or column. The caller chooses padding and an optional border color. |
| `card_surface(p, edge = .None)` | Takes no view argument. Returns the same unregistered `ui.Style` for callers that need to add clipping or hover behavior. |
| `rule(key, p)` | Thin horizontal divider. |
| `button(key, label, kind, p, move msg)` | Label-width action. `Action` accepts `.Primary`, `.Normal`, `.Quiet`, `.Danger` and `.Warning`. |
| `button_with(key, label, spec, p, move msg)` | `ButtonSpec` takes `kind`, `width` (`ui.Sizing`), `height` and `disabled`. Defaults are Normal, Hug, theme height and enabled. Positive heights have a 24-point minimum. For .Quiet only, set `quiet: plasma.QuietStyle { transparent: true, face: ui.FACE_REGULAR, text: .Some(p.text) }` to show the parent surface at rest. By default the fill is `p.surface`, the face is medium and the text uses `p.text`. Disabled ink takes precedence. Choose text with sufficient contrast against both the parent and `p.hover`. Keyboard focus draws Blood's ring just outside the button, in the window theme's text color, so set the window theme to match the palette. |
| `toggle(key, label, spec, p, move msg, name)` | [Controlled two-state button](#controlled-toggle). The final argument is optional. |
| `level(key, value, spec, p, label, formatted)` | [Read-only normalized level](#level-indicators). Label and formatted value are optional. |
| `slider(key, label, value, formatted, spec, p, change)` | [Controlled horizontal or vertical slider](#controlled-slider). The callback constructs a proposal from an `f32`. |
| `checkbox(key, label, checked, p, move msg)` | Binary convenience wrapper for `checkbox_with`. |
| `checkbox_with(key, label, spec, p, move msg)` | [Controlled checkbox](#accessible-fields-and-checks) with a mixed state and independent disabled flag. |
| `choice(key, labels, second, p, pick)` | Two labels and a boolean callback. Retained for 0.1 clients. |
| `segments(key, labels, selected, p, pick)` | One zero-based `u64` selection from a slice of labels. Each option has its own focus stop and position. Left and Right pick adjacent options with wraparound. Empty lists render nothing. Out-of-range selections highlight nothing. Labels should fit one row. |
| `tabs(key, labels, selected, p, pick)` | Page tabs with a line under the current one, on the caller's background. Left and Right wrap and follow the layout direction, Home and End jump, and each move picks at once. The caller draws the page and focuses `tab_id(group, index)` after a pick. Each tab is its own focus stop. Empty lists render nothing. |
| `tabs_with(key, labels, selected, group, disabled, p, send)` | [Tabs that are one Tab stop](#tabs), horizontal or vertical, with manual or automatic activation. |
| `tab_panel(key, labels, index, body)` | The page behind a tab, named after it. |
| `setting(key, label, checked, p, move msg)` | Single-line row following density in the working tree. Pass 42 explicitly to `setting_row` to preserve the former height. |
| `setting_row(key, label, detail, checked, height, p, move msg, availability = .Enabled)` | The height is a minimum. Zero follows density. Labels and descriptions wrap alongside the switch. Pass `.Disabled` as the optional `Availability` argument to lock the whole row, including its label and switch. It preserves the checked value and help text, skips focus and suppresses activation. |
| `switch_row(key, label, detail, spec, p, move msg)` | `SwitchSpec` takes `checked`, `disabled` and `height`. Zero height follows density. The switch exposes its detail and state even when disabled. |
| `field_style(p)` | Style for direct use with `v.field`. Use this when an existing editor must keep its own key. Pass the visible label to the editor as its accessible name. |
| `field(key, label, value, note, p, send)` | Named text editor. The editor ID is the field ID followed by `.child("input")`. `FieldNote` is `.None`, `.Help(str)` or `.Error(str)`. The callback takes ownership of a new string. Validation and storing edits belong to the app. |
| `status(key, label, color, p)` | Passive colored dot and text. The optional final palette supplies type and spacing in the working tree. Omitting it keeps the original defaults. |
| `notice(key, title, detail, tone, p)` | Inline heading and optional body. Use [live announcements](#live-announcements) for changes. |
| `actions(key, label, spec, p, move cancel, move confirm)` | Cancel followed by a confirmation button using `ButtonSpec`. The app provides the surrounding review screen, input gating and focus policy. |
| `confirmation(key, spec, p, move cancel, move accept)` | Modal panel and scrim for a viewport stack. `Confirmation` has a title, detail, action label and optional `button` spec. Requires cloneable messages. |
| `select(key, label, items, selected, open, p, send)` | Short inline disclosure with a zero-based `u64` selection. An empty list is disabled. An invalid index displays a prompt. See focus handling below. |
| `search_select(key, label, items, selected, open, search, p, send, edit)` | Filterable device list with bounded rendering. The host stores `plasma.Search` and handles `SelectEvent` plus query edits. |
| `search_select_editor(key, label, items, selected, open, search, editor, p, send, edit)` | The same picker with a persistent `ui.TextField` and a `ui.FieldChange` message. This is the gallery's path for frequent edits. |
| `picker(key, label, current, index, count, p, pick)` | Full display name and zero-based `u64` index/count. Previous and Next wrap. A single item disables both. Missing or stale selections show a message. Long names wrap onto additional lines. |
| `activity(key, label, unit, samples, p, plot_width = 0.0)` | Responsive bar chart of the most recent 40 unsigned 64-bit samples. Text exposes the latest and peak values. An empty list shows “No samples”. |

The token gallery keeps the inherited card borderless and outlines the local sample. Both cards use the panel radius and card shadow. A supplied edge uses the interaction stroke width, even when the color is transparent.

```blood
let edge: Option<ui.Color> = if i == 0 { .None } else { .Some(plasma.ink(p.outline)) }
let style = plasma.card_style(mut v,p,edge)
```

### Quiet buttons on a custom surface

The gallery uses this for Reset. A transparent button keeps the theme hover fill and focus treatment.

```blood
let quiet = plasma.QuietStyle { transparent: true, face: ui.FACE_REGULAR, text: .Some(p.text) }
plasma.button_with(mut v,"reset","Reset",plasma.ButtonSpec { kind: .Quiet, quiet },p,.Reset)
```

![Default, transparent and disabled buttons at both densities in dark, light and high contrast. Reset has keyboard focus in the first row.](quiet-buttons.png)

Message factories such as `pick` run when the view is built. Keep them free of side effects. Activation delivers a prepared message. Always recheck application permissions and device availability before starting a session.

## Tabs

Use `tabs` for a short horizontal row where every arrow may switch the page at once and each tab can be its own Tab stop. Use `tabs_with` when the set should be one Tab stop, run vertically, skip disabled tabs or wait for Enter before switching.

`tabs_with` takes the `KeyGroup` described under [Keyboard navigation](#keyboard-navigation). Its `axis` sets the layout, `activate_on_focus` picks automatic or manual activation, and `before` and `after` name the neighbors, which need `group_entry` as usual. Keep one `plasma.RovingFocus {}` and the selected index in application state. `disabled` follows the labels and missing entries are enabled. A disabled tab uses the theme's `disabled_text`, or halfway between muted text and the surface.

The [gallery example](../examples/gallery/tabs.blood) is a whole, compiled use of the set. Its shape:

```blood
// State: `focus: plasma.RovingFocus` and `selected: u64`.
// `before` and `after` are the IDs of the controls on each side of the set.
let group = plasma.KeyGroup { before, after, axis: .Vertical }.directed(dir)

// View. `dir` is the direction the surrounding view draws in.
plasma.button(mut v,"before","Before",.Normal,p,first)
plasma.group_entry(mut v,group,send)
plasma.tabs_with(mut v,"tabs",labels,selected,group,disabled,p,send)
plasma.tab_panel(mut v,"panel",labels,selected) { mut v =>
    v.text("body","Settings for this section.",text)
    plasma.button(mut v,"after","After",.Normal,p,second)
    plasma.group_entry(mut v,group,send)
}

// The input handler that owns Cmds. `strip` is the ID of the scope holding `v`, then "tabs".
if plasma.tab_nav(mut focus,mut cmds,group,strip,labels.len(),selected,disabled,event) is .Some(i) {
    selected = i
}
```

Both `group_entry` calls are needed: without the second, Shift+Tab from after the set returns to the last focused tab rather than the selected one. Pass `.directed(dir)` whenever the view is right to left, or the arrows run the wrong way.

`tab_panel` takes no focus of its own. A panel with nothing to focus needs a Tab stop given by the caller, or Tab passes straight over it. To name the panel it draws a clear heading one point tall, which a screen reader lists with the other headings and which adds one point of space above the content.

| Input | Behavior |
| --- | --- |
| Tab or Shift+Tab from a neighbor | Enters on the selected tab, or the remembered or first enabled one. |
| Tab or Shift+Tab on a tab | Leaves the set. |
| Left and Right | Move across a horizontal set, reversing in right to left. |
| Up and Down | Move along a vertical set. |
| Home and End | Go to the first or last enabled tab. |
| Enter and Space | Select the focused tab. |

A vertical set carries its accent bar on the side toward the panel and aligns labels to the start edge. Both follow the layout direction. Blood 0.0.25 has no tab, tab list or tab panel role. Without the Linux bridge a tab reads as a button with its position, and `tab_panel` names the page with a clear heading one point tall. The [optional Linux bridge](#optional-linux-screen-reader-bridge) maps each tab to a page tab role. Screen-reader speech for this set is not yet checked.

## Level indicators

```blood
let meter = plasma.LevelSpec {
    vertical: true, length: 128.0, thickness: 3.0,
    warning: 0.75, danger: 0.92, peak: .Some(peak), hold: .Some(held)
}
plasma.level(mut v,"left",left,meter,p)
plasma.level(mut v,"out",mix,plasma.LevelSpec {},p,"Output level",display)
```

Use normalized `f32` values. Horizontal bars grow to the right and vertical bars grow from the bottom. Defaults are horizontal, 100 × 4 points, warning at 0.75, danger at 0.92 and no markers. Levels and thresholds clamp to the unit interval. Danger cannot start below warning. A peak is a two-point line in the text color. A hold is a one-point accent line. Nonfinite markers are omitted. The palette supplies the success, warning, error and track colors.

Supply a label and formatted value for a read-only graphic with a range mark. Leave them out for decorative channels that share an accessible summary. Neither form requests focus, handles input or announces samples as a live region. The application owns sample timing, normalization, smoothing, peak decay and redraws. See [the local meter trial](slider.md#level-indicators). A read-only measurement has no indeterminate loading state.

## Buttons and action groups

Open **Button → Actions** in the [gallery](../examples/gallery/actions.blood). The existing `button` and `button_with` helpers remain available with their original focus IDs. These additional controls are in the working tree.

| Control | Use it for | Focus and state |
| --- | --- | --- |
| [Button](button.md) | Named glyphs, loading text and small, normal or large actions | Use `button_id(root)` for the native control. Strong focus adds a keyboard ring. Loading keeps the name and blocks activation. |
| [Button Group](button-group.md) | A strip of commands such as Play and Stop | `button_group_id(root,key)` identifies each action. The application receives activation separately from focus movement. |
| [Toggle Group](toggle-group.md) | Required, optional or multiple selection | `toggle_group_id(root,key)` identifies the native toggle. Compute every next value with `toggle_change` against the same original items. |

Both groups use [roving keyboard focus](keyboard.md). Bind `group_entry` on each neighbor, keep one `RovingFocus` per group and supply the current enabled order to `handle`. A shared neighbor can carry the first group's reverse entry and the next group's forward entry. Keep `activate_on_focus` false for manual activation. The gallery changes the axis without replacing the controls, so the remembered stop survives a layout change.

See the [combined checks and measurements](actions.md).

## Binary and exclusive choices

The [routing example](choices.md) combines independently controlled settings and a mutually exclusive layout. Each control sends application messages. Keep the labels and keys stable while changing values.

| Control | Public API | Ownership and focus |
| --- | --- | --- |
| [Standalone Switch](switch.md) | `Switch { checked,disabled,size,placement,rtl }.render(mut v,key,label,p,move msg)` | Use `switch_id(root)` for focus. Before and After follow reading order. Hidden retains the accessible name. |
| [Checkbox](checkbox.md) | `CheckItem`, `check_summary(items)`, `check_all(items,at)` | Derive each result from the same snapshot of children. Disabled items retain their values. Focus `checkbox_id(root)`. |
| [Radio](radio.md) | `radio(mut v,key,label,RadioSpec { checked,disabled },p,move msg)` | A selection request leaves mutual exclusion to the application. Focus `radio_id(root)`. |
| [Radio Group](radio.md#group-wiring) | `radio_group(mut v,key,name,items,selected,g,p,send)` | Use `radio_group_id(root,key)` to construct each target. Bind `group_entry` to both neighbors. Apply `radio_handle(mut cmds,g,order,selected,event)` to the live targets and store only a returned ID. |

## Icons and images

The [Media gallery](media.md) demonstrates all five capabilities. These passive graphics leave focus and activation to their enclosing controls.

| Need | Public API | Usage |
| --- | --- | --- |
| [Vector or accessible icon](icon.md) | `Icon { glyph,size,color,rtl }` | Use `.decorative(mut v,key,p)` beside equivalent text or inside a named button. Use `.named(mut v,key,name,p)` for a standalone image. |
| [Screen-reader text](visually-hidden.md) | `visually_hidden(mut v,key,text)` | Declare last in an independently sized stack. A flow parent or hug dimension suppresses the label. |
| [Uploaded image](image.md) | `Image { source,state,width,height,fit }.render(mut v,key,alt,p)` | Use `ImageSource` with logical dimensions. Set both frame dimensions for loading. Empty alt text makes the image decorative. An optional four-entry `ImageCache` tracks window-local handles. |
| [Avatar and groups](avatar.md) | `Avatar { name,initials,image }.render(mut v,key,size,p)`, `avatar_group(mut v,key,items,limit,size,p)` | Supply square uploads or localized initials. Reserve a tile for overflow. |

## Labels, type and links

The [Labels gallery](labels.md) combines passive text with application-owned selection, removal and navigation.

| Component | Public API | Contract |
| --- | --- | --- |
| [Badge](badge.md) | `badge(mut v,key,label,tone,p)`, `count_badge(mut v,key,label,count,limit,p)` | Caps the visible count and preserves the full value for readers. No Tab stop. |
| [Tag](tag.md) | `tag(mut v,key,label,spec,p,move select)`, `removable_tag(mut v,key,label,remove_name,spec,p,move select,move remove)` | Set `TagSpec.selected` and `.disabled`. Use `tag_id` and `tag_remove_id` to target the independent actions. Restore focus after removal. |
| [Kbd](kbd.md) | `kbd(mut v,key,shortcut,platform,p,notation)` | Use portable names by default or `.Symbols` with a compatible font. Bind commands separately. |
| [Typography](typography.md) | `typography(mut v,key,text,kind,p,width)` | Display and Heading expose headings. Body, Caption and Code expose ordinary text. The default width fills the available line. |
| [Link](link.md) | `link(mut v,key,label,spec,p,move msg,visited_text)` | The application handles navigation and sets `LinkSpec.visited`. The optional description defaults to “Visited”. Use `link_id(root)` to restore focus. |

## Content layout

The [mix queue example](content.md) combines these helpers. The application owns removal, repeat mode and selection. Give each child a stable key within its slot.

| Component | Public API | Contract |
| --- | --- | --- |
| Separator | `separator(mut v,key,spec,p,label)` | `SeparatorSpec` selects axis, optional length and thickness. Omit the label for decoration. Neither form takes focus. |
| Aspect Ratio | `aspect_size(bounds,ratio)`, `aspect_ratio(mut v,key,bounds,ratio,body)` | Supply a finite positive width and height in `ui.Size` and the width divided by height. Invalid offers return `.None` or skip the child. |
| Card | `card(mut v,key,title,p,body)`, `card_with_actions(mut v,key,title,p,body,actions)` | Both callbacks receive a mutable view. Keys are scoped under `body` and `actions` respectively. |
| Group Box | `group_box(mut v,key,label,p,controls)` | A wrapping heading names the group. Related controls live under `controls`. Blank titles omit the entire panel. |
| Description List | `description_list(mut v,key,entries,width,p,term_width,value_min)` | Pass `Description { key,term,value }` records and the available width. The optional column thresholds default to 112 and 160 points. Blank pairs are omitted. |
| Item | `Item.render(mut v,key,p,move select,move action)` | Supply a title, optional secondary text, image or fallback glyph, action name and symbol. Set `selected` and `disabled`. Use `item_id(root)` and `item_action_id(root)` for focus. |
| Empty | `Empty.render(mut v,key,p,move action)` | Supply a title, guidance and optional action name. `disabled` prevents activation. Use `empty_action_id(root)` only when the action exists and is enabled. |

## Feedback and loading

The [sample import](loading.md) demonstrates the same API at regular and compact density. Keep phase and task state in the application. None of these controls starts a timer or makes an announcement during draw.

| Component | Public API | Contract |
| --- | --- | --- |
| Alert | `InlineAlert.render(mut v,key,p,move action,move dismiss)`, `feedback()` | Supply a title, body and tone. Omit a button with a blank label. Set `disabled` or choose a silent, polite or assertive announcement. Use `inline_alert_action_id(root)` and `inline_alert_dismiss_id(root)` for focus recovery. |
| Progress | `progress(mut v,key,label,formatted,spec,p)` | `ProgressSpec` takes optional current, maximum, length, phase and reduced. A missing current means an unknown total. `progress_id(root)` resolves the passive range. |
| Spinner | `spinner(mut v,key,phase,reduced,p,label,size)` | Optional name and diameter. An unnamed spinner is decorative. Omit the size for a density-aware default. |
| Skeleton | `skeleton(mut v,key,shape,size,phase,reduced,p)` | A line, circle or block in a supplied `ui.Size`. Circles use the smaller dimension. |
| Shimmer | `shimmer(mut v,key,size,phase,reduced,p)` | Draws a bounded highlight over a decorative placeholder. Reduced motion leaves a solid shape. |
| Shared timing | `LoadingClock.new()`, `advance(running,now_ns)`, `wakeup()`, `phase()` | At most one change per 40 ms tick. Pass false to cancel and reset the phase. |

## Switch motion

Open **Switch → Motion** and change **Loop outro**. The switch reports its new checked state immediately. The knob travels over 125 ms while the loop region moves over 250 ms. Reduced and instant preferences settle both immediately.

To animate a switch, initialize `Transition.rest(checked)`, advance it with `.Control`, the user's motion preference and monotonic nanoseconds, then pass `position: .Some(knob.value())` in `SwitchSpec`. Invalidate when the value changes and join `knob.wakeup()` with the host's other deadlines, including on the first tick. Omit the position for immediate changes. Values clamp to the rail and nonfinite positions fall back to the checked endpoint.

See the [gallery](../examples/gallery/motion.blood) and [geometry and accessibility tests](../examples/gallery/transition_tests.blood).

## Settings row

Use [SettingsRow](../plasma/settings_row.blood) for a label, optional detail and a trailing control. The **Switch** page pairs a description with **Restore defaults**. For a switch that activates from anywhere in its row, use `switch_row`.

```blood
let row = plasma.SettingsRow { label: "Keyboard", detail: "Choose a layout.", row_min: 340.0 }
row.render(mut v,"keyboard",plasma.Container.new(inner),p) { mut v,_axis =>
    plasma.button(mut v,"choose","Choose keyboard layout",.Normal,p,.Choose)
    v.describe(0u8,row.detail)
}
```

Pass the parent’s actual width in logical points. At `row_min` and above the trailing slot hugs its content. Below that width it stacks below the text and offers the full width. Choose a threshold that leaves room for the longest translated control. The callback receives the axis so a field can use a fixed width in a row and fill a column. Keep the same key across layouts.

Blood 0.0.25 has no labelled-by link between siblings. A screen reader focused on the control will not automatically announce the row's label or detail. Use a self-contained control name and attach the detail with `v.describe` when appropriate. The row leaves existing field values and semantics untouched. It adds no activation, focus stop or disabled state. Give the trailing control its own accessible name and apply its disabled state there. The [tests](../examples/gallery/settings_row_tests.blood) exercise buttons and text input in both directions and densities.

## Controlled Toggle

The [local Toggle trial](slider.md#mute-toggle) shares the Slider gallery page. The application owns a boolean and decides how to update it. Changing the label to describe the opposite action would change the accessible name. Keep it stable, using the optional name to distinguish repeated buttons.

```blood
let button = plasma.ToggleSpec { pressed: muted, disabled: locked, width: .Fixed(58.0) }
plasma.toggle(mut v,"mute","Mute",button,p,.Mute(i),"Mute voice")
```

`ToggleSpec` defaults to released, enabled and `.Hug`. Tab focuses `plasma.toggle_id(root)`. Click, Space, Enter and accessible activation dispatch the supplied message. The state only changes on redraw with a new value. A pressed button has an underline and tinted fill. Disabled buttons retain the current state and are skipped by Tab. Heights are 28 and 24 points in Regular and Compact. Blood exposes a button with checked state and a separate disabled flag. The matching optional [Linux bridge](toggle.md) publishes a toggle button with the pressed state. Use a stable control ID and name in both states. Generic Blood has no separate pressed bit.

## Controlled Slider

This API is in the local working tree. The published Git revision documented for the earlier 0.2.0 workspace predates it. See the [mixer example](../examples/gallery/slider.blood) and [test evidence](slider.md).

```blood
let spec = plasma.SliderSpec {
    vertical: true, min: -60.0, max: 0.0, step: 1.0, length: 144.0, disabled: locked
}
plasma.slider(mut v,"gain",name,value,display,spec,p,{ n => .Gain(i,n) })
```

Set `SliderSpec.style` to change the rail and thumb. The Balance control in the gallery uses a round thumb.

```blood
let style = plasma.SliderStyle { round: true, fill: .Some(p.text), detail: .Some(p.background) }
plasma.slider(mut v,"balance","Balance",m.balance,display,
    plasma.SliderSpec { length: width-142.0, min: -50.0, max: 50.0, step: 1.0, style },p,{ value => .Balance(value) })
```

The defaults for `rail`, `fill`, `thumb` and `detail` are the palette's track, accent, text and surface colors. The detail draws the grip stripe or the rim of the 14-point round thumb. Disabled sliders keep the chosen shape and use the disabled palette. Choose overrides with enough contrast in each theme. The shape keeps the same travel, hit area and value mapping.

Pass a stable key, accessible name and current `f32` value. Supply the formatted value separately, including any unit or special label at the minimum. The message constructor must be pure. Blood can call it during draw and event probes. Apply proposals in the application's update function. The next draw reflects the value the application accepts. Ignore unchanged proposals before doing I/O, including activation at the upper stop.

- The default is horizontal, left to right in LTR and mirrored in RTL. Vertical values increase upward. `length` defaults to 160 points with a 32-point minimum. Thickness is 28 points in Regular and 24 in Compact.
- Center an adjacent meter on the slider’s long axis and give it `length: plasma.slider_travel(spec.length)`. This returns the distance between the thumb’s two end positions after applying the same length default and minimum as the Slider. For scale ticks, use `plasma.SLIDER_END_INSET + plasma.slider_travel(spec.length) * t`, where `t` runs from 0 to 1 measured from the top or left. The inset is 8 logical points at each end in both densities. See the [alignment tests](slider.md#slider-alignment).
- Bounds default to 0 and 1. A positive step snaps pointer input to stops measured from the minimum, including a final shorter interval when necessary. Nonpositive or nonfinite steps give continuous pointer movement and one-percent keyboard increments. Reversed, equal or nonfinite bounds disable the control. The displayed thumb clamps out-of-range values. Supply matching formatted text.
- Click or drag anywhere on the track. Pointer capture continues outside, release sets the final position and cancellation keeps the last accepted value. A vertical wheel event moves one step. Horizontal wheel movement follows the horizontal layout direction.
- Focus `plasma.slider_id(root)` or use Tab. Arrows move one step, Page Up and Page Down move ten, Home and End reach the bounds. Enter and Space propose a single increment. The generic Blood button also accepts press activation. Disabled controls skip Tab and reject input.
- The control emits `describe_range` and the supplied text. Blood 0.0.25 exposes the button role in the generic desktop tree. The [optional Linux bridge](slider.md#linux-slider-reader) exposes a slider with numeric bounds, current value and formatted text. Assistive clients can request focus and use keyboard input. The slider has no AT-SPI setter or click action.

## Keyboard drag and drop

Open **Keyboard navigation → Move Notes** in the gallery. Enter or Space picks up the file. Up and Down move between folders. Home and End choose the first and last available destinations. Enter or Space drops the file. Escape cancels. The source button keeps focus while choosing a destination. Tab moves focus normally and cancels the pickup. Losing focus by any other route cancels it too.

Use [KeyboardDrag](../plasma/keyboard_drag.blood) with the same stable IDs and `DragAction` handler as a [pointer drag](#in-window-drag-and-drop). Keep one session per active source. Supply unique `DropSite` IDs in reading order and disable invalid destinations. Reordering preserves the current target. Change the revision when membership or eligibility changes. Cancel the session on teardown, loss of the source or a switch to pointer dragging.

Use the source button's ordinary activation for `.PickUp` while idle and `.Drop` while holding an item. Call `drag.bind` immediately after the button. Route each event against the current source, revision and sites. Snapshot the selection on `.Grab`, announce `destination()` as it changes and commit only on `.Drop`. A cancelled or repeated drop cannot move anything. If there are no valid destinations, disable the button and explain why.

See the [gallery integration](../examples/gallery/keyboard_drag.blood) and [keyboard and model tests](../examples/gallery/keyboard_drag_tests.blood).

## In-window drag and drop

The [working-tree trial](gestures.md) uses a controlled `plasma.DragSession {}`. In a stable `View.on_input` handler, call `plasma.drag_input(move event,session.active)`. Return `.Send` with the resulting `DragInput` for a handled event or `.Pass` when it returns `.None`. Blood captures a consumed down. Keep application updates out of the input closure.

In the application update, hit-test `input.point` in logical window coordinates, then call `session.route(input,revision,source,target)`. Revision is a `u64` inventory generation. Source and target are `Option<u64>` with stable IDs. `.None` denotes empty space. Use the latest inventory and geometry on release. Changing revision during a gesture cancels it. Call `session.cancel()` on owner removal or capture loss, and clear the application snapshot.

| DragAction | Application response |
|---|---|
| `.Grab(id,extend)` | Apply selection, then snapshot the grabbed IDs. Control, primary command and Shift set `extend`. |
| `.Background` | Start a box selection. Read `session.bounds()` for the normalized preview. |
| `.None` | Read `active`, `moved`, `origin`, `at`, `source` and `hover` for feedback. Movement beyond four logical points latches. |
| `.Drop(id,destination)` | Validate the snapshot and apply the one requested move. The session is already cleared. |
| `.Box(rect)`, `.BackgroundClick` | Select centers within the rectangle or handle a short empty click. A box never dismisses on release. |
| `.Wheel(id,dy)`, `.Middle(id)` | Handle independent source actions. Blood supports one pointer capture, so a second button can cancel a held gesture. |
| `.Cancel` | Clear any pending move without applying it. |

See the [board](../examples/drag/board.blood) for circular and rectangular hit tests, group selection and hover. Keyboard routing, assistive actions and OS transfers remain separate work.

## Focus trap

Use [focus.blood](../plasma/focus.blood) to contain keyboard navigation in a region. The [gallery example](../examples/gallery/focus.blood) has both modes. The application owns the active scope and its return address. Create each one with `plasma.FocusTrap.new()`.

### Modal surface

Render `plasma.focus_trap` last in a viewport-sized stack. Give it a stable key, a visible title, a palette, the dismissal message and a content callback. The dialog exposes a heading, the title in the access tree's value, and an enabled Close button before the supplied content. Close and Escape send the same message. The backdrop blocks clicks without dismissing. Tab and Shift+Tab wrap through enabled descendants using Blood's native tab order. Empty content leaves Close as the only stop.

```blood
// In the message handler, with the viewport stack keyed "shell".
let modal = ui.key("shell").child("shortcuts")
if event is .Open {
    let _ = demo.modal.enter(mut cmds,opener,plasma.focus_close_id(modal))
}
if event is .Close { demo.modal.leave(mut cmds) }

// In the stack, after the workspace.
if demo.modal.active() {
    plasma.focus_trap(mut v,"shortcuts","Keyboard shortcuts",p,.Trap(.Close)) { mut v =>
        groups(mut v,p)
    }
}
```

`enter` records the trigger and queues focus. It returns false for empty IDs or re-entry. `leave` clears the stored address and queues return focus exactly once. Use caller-provided live IDs. Reserve the panel's `header` key for Plasma. Keep the body bounded to the viewport. For nested navigation keep one trap per level, draw only the active surface and route dismissal to that level. The gallery switches between a group list and its details. For changing return targets use [FocusScopes](#focus-management). Arbitrary popup stacking and platform speech remain separate [roadmap](PARITY.md) items.

### Inline region

Call `focus_stop` immediately after each focusable leaf in a contiguous region. Pass its first and last enabled IDs in display order. These can be the same. A missing endpoint disables the bindings. Recompute the endpoints when available controls change. Bind only in the active state and supply a visible way out.

```blood
let first = v.scope_id().child("prev")
let last = v.scope_id().child("done")
plasma.button(mut v,"prev","Previous",.Normal,p,.Trap(.Step(false)))
plasma.focus_stop(mut v,first,last,.Trap(.Done),{ id => .Trap(.Wrap(id)) })
plasma.button(mut v,"done","Done",.Normal,p,.Trap(.Done))
plasma.focus_stop(mut v,first,last,.Trap(.Done),{ id => .Trap(.Wrap(id)) })
```

Enter the group with `demo.inline.enter(mut cmds,opener,first)`. Route `.Wrap(id)` to `cmds.focus(id)` while active. Use `demo.inline.leave(mut cmds)` on Done or Escape. Each binding belongs to its leaf. Pointer targets and the access tree outside the group stay available. Keep the native label and role on each control. Avoid attaching a second binding to a key the leaf already handles.

## Focus management

[FocusScopes](../plasma/scopes.blood) manages keyboard destinations across changing controls and nested surfaces. Use it with a [focus trap](#focus-trap) for modal containment or directly with ordinary controls. Blood owns the actual keyboard focus, focus ring, field editing and native tab order. Plasma keeps explicit scope lifetimes and computes the destination for `ui.Cmds.focus` during a state change. It has no background work.

A [Root View](#root-view) already owns these scopes. For standalone use, create one `plasma.FocusScopes.new(root)` per window, with a stable, distinct root ID. Retain it across renders and resets. Do not reuse a root across independent managers that exchange events. Capture `scopes.current()` when declaring each action and send that `plasma.FocusScope` token in the message. `scope.id()` is the surface key. Reopening a key creates a fresh token. Depth excludes the root.

Supply short ordered slices of `plasma.FocusTarget { id, disabled }` using the same IDs, order and enabled states as the corresponding controls. Use unique IDs in each list. Omit absent controls or leave an empty ID in a stable slot. A hidden target must never be reported as enabled. The manager stores the opener ID and slot without retaining the slices. For a dynamic list use the model order that will render after the event.

```blood
// In draw, bind the token to the rendered action.
let owner = root.current()
plasma.button(mut v,"manage","Manage",.Normal,p,.Manage(owner,.Open(i)))

// In the handler, use the event's owner.
let entry = plasma.FocusEntry { key: modal, opener: view_id(i) }
if root.enter(mut cmds,owner,entry,root_order(demo),actions_order()) {
    demo.index = i
}
```

- `enter` takes the triggering scope, entry, parent order and child order. Its optional `entry.initial` names a preferred enabled child. Otherwise the first enabled child wins. Missing or disabled openers, empty child sets, duplicate open keys and stale owners leave focus unchanged.
- `leave(mut cmds,owner,parent)` handles an ordinary Close or Escape on the top scope. Pass the freshly computed parent order. Returning to a still-enabled opener takes priority over its original position.
- `unmount(mut cmds,owner,parent)` deliberately closes that scope and every descendant in one operation. Use the parent order outside the outermost removed scope. This queues just one return, with no intermediate focus on disappearing panels.
- `repair(mut cmds,owner,focused,before,after)` handles mutations within a scope. Use the actual pre-change focused ID, for example the owner of a focused Delete binding or a value read from `scene.focused()`. A surviving enabled target, unrelated focus or a suspended scope produces no command. Reordering a live target preserves its identity.

If the opener became disabled, search forward from its current position. If it disappeared, search from its former slot. If there is no successor, search backward. If there are no enabled destinations, clear focus. Include a persistent action such as Restore all in the parent order to keep the empty state reachable. Each operation returns true only when it queues a focus command. Supply the child or parent view in the same update so Blood can resolve it.

The [example](../examples/gallery/management.blood) shows modal return, removing a branch of the scope stack, direct deletion and recovery. [Tests and measurements](management.md) document what is covered. Applications still own rendering, key bindings, data mutations and which surface is on top.

## Reading direction

The [local API](../plasma/direction.blood) uses Blood's `ui.Direction`. Set the root style for a whole window, or apply it to one subtree. The choices are `.Inherit`, `.LeftToRight` and `.RightToLeft`. Root inheritance starts left to right. An explicit child takes precedence. The optional third argument to `direction_style` is a base `ui.Style` whose other fields are retained.

```blood
let dir = ui.Direction.RightToLeft
let style = plasma.direction_style(mut v,dir)
v.row("toolbar",ui.Box { style }) { mut v =>
    plasma.segments(mut v,"mode",["One","Two","Three"],selected,p,pick)
}
```

Declare controls once in logical order. In an RTL row the first control is rightmost. Left moves forward, Right moves backward and the segment group wraps. Outside arrow handling, send focus to `plasma.segment_id` after each pick. Horizontal sliders follow direction automatically. Vertical sliders retain the minimum at the bottom. The application owns labels, locale and text content.

Inside a box use `plasma.reading_direction(v)` to resolve inheritance. Pass this explicit value or the same explicit direction from your model to `group.directed(dir)` for roving navigation. Use the resulting group when handling messages too. For manually placed content, `plasma.inline_x(dir,anchor,width,align)` returns a physical x coordinate. Use `.Start`, `.Center` or `.End`. For a detached surface save the **trigger's** resolved direction and pass it to `plasma.align_popup(dir,anchor,popup,bounds,align)`. All three rectangles share window coordinates. The function returns a horizontally constrained rectangle, preserving y and height. Alignment defaults to Start. The popup's provisional x is ignored. The caller supplies finite rectangles, vertical placement, layer and lifecycle.

The [Keyboard navigation example](../examples/gallery/keyboard.blood) keeps the code and settings in LTR scopes. Its bilingual heading uses separate text runs. See [host limitations](direction.md#mixed-text-on-linux) before using arbitrary mixed-script strings.

## Localization

Use `Locale.byte_size(bytes)` for an unsigned storage count. Below 1,000 bytes it preserves the exact count. Larger values use decimal kB through EB with two fractional digits, rounded half up. At 999,995 bytes the result is `1.00 MB` in English and `1,00 MB` in German and Polish. For binary units or exact file comparisons keep the original byte count. See [adding a locale](localization.md#adding-a-locale).

The result of `Locale.byte_size` uses a plain space and contains no bidirectional isolation marks. In a right-to-left paragraph, `12.35 MB` can appear as `MB 12.35`. Give the value its own `.LeftToRight` container with `plasma.direction_style`, as in the [gallery](../examples/gallery/localization.blood).

The [working tree](../plasma/localization.blood) supports US English, German for Germany and Polish for Poland. Keep the language in the host model. Control keys, callbacks, selection and editor state stay independent of the language. The free functions use English. For a custom search prompt, use the catalog as the receiver.

```blood
let words = plasma.Labels { filter: "Search apps" }
words.search_select_editor(mut v, "apps", "Application", names, selected, open,
    s.search, s.editor, p, { e => .Select(e) }, { move change => .Filter(move change) })
```

Both search controls use `filter` as the visible placeholder and accessible name. An empty string restores the profile's device prompt. To keep a translation when overriding individual words, start with the full catalog.

```blood
let locale = plasma.Locale.from_tag("pl-PL") ?? plasma.Locale.EnUS
let words = locale.labels()
words.filter = "Szukaj aplikacji"
let apps = plasma.Plurals { one: "aplikacja", few: "aplikacje", other: "aplikacji" }
let result = locale.quantity(22,apps)  // 22 aplikacje
let amount = locale.number(-125,2)   // -1,25
```

`Locale.from_tag` trims outer whitespace and ignores case. It accepts `en` or `en-US` for `.EnUS`, `de` or `de-DE` for `.DeDE`, and `pl` or `pl-PL` for `.PlPL`. Any other tag returns `.None`. Use `locale.tag()` for the regional tag, including with Blood's `describe_locale`. The caller supplies translated titles, names, validation details, actions and units. It also chooses the [reading direction](#reading-direction).

| Catalog methods with the same arguments as the free functions | Copy supplied by the catalog |
| --- | --- |
| `search_select_editor`, `search_select`, `select`, `picker` | Filter, empty and unavailable messages, trigger prompt, previous and next, position separator |
| `choice`, `segments`, `toggle`, `checkbox`, `checkbox_with` | Position separator and unchecked descriptions. The mixed marker stays available to the Linux bridge. |
| `field`, `actions`, `confirmation`, `focus_trap` | Validation prefix including spacing, cancel and close text |
| `activity` | No samples, plural sample count, peak and grouped readings. The English default now uses “1 sample” and groups large readings. |

| Formatter | Domain and behavior |
| --- | --- |
| `locale.cardinal(count)` | Unsigned integer. Returns `.One`, `.Few`, `.Many` or `.Other`. Polish distinguishes 2–4 from 12–14 and repeats that distinction for the last two digits. |
| `locale.quantity(count, forms)` | Grouped count, a space and a noun. Supply `one` and `other`. Omitted or empty `few` and `many` use `other`. |
| `locale.integer(count)` | Full `u64`. Thousands use comma, period or a nonbreaking space respectively. Polish grouping begins at 10,000. |
| `locale.number(value, places)` | Signed `i64` scaled by 10 to the power of `places`. Precision is 0 through 18, default 0. Retains zeros and uses a decimal point in English or a comma in German and Polish. |
| `locale.date(day)` | A civil `std.time.Date` in years 1 through 9999. Returns `.Some` with MM/DD/YYYY in English or DD.MM.YYYY in German and Polish. Invalid days and out-of-range years return `.None`. |

See the [live gallery example](../examples/gallery/localization.blood), [format verification](localization.md#format-boundaries) and [desktop checks](localization.md#gallery-and-native-checks). The catalogs cover control copy. Translation of an application's content, language detection, currencies, fractional plurals and time-zone conversion remain outside this API.

## Prepared Linux text

The optional [`plasma.typeset` package](../linux/typeset) draws **static labels** in a native Blood window. Use it where fallback fonts, bidirectional text or a fixed line limit matter. It runs Pango and Cairo on the UI thread when content or style changes. The core `plasma` package remains independent. This API is local to the working tree.

For a local workspace, include `linux/typeset` as a member and add `Dep { name: "plasma.typeset", allow_ffi: true }` to the app. Provide `plasma.typeset.Host` and `ui.WindowHost` at the app boundary. The C compiler needs `pkg-config --cflags pangocairo`. See the [gallery setup](../README.md#linux-prerequisites) and the [example](../examples/gallery/typography.blood).

Keep a `plasma.typeset.Label.new()` per label and window. A single `plasma.typeset.Scratch.new()` can serve every label serially. Pass the current available width in points and the backing pixels per point. Change `size` to enlarge the type. Keep `scale` for the host pixel ratio.

```blood
let spec = plasma.typeset.Spec {
    width: available, size: 20.0, lines: 2, scale: backing, color: p.text
}
let result = label.prepare(mut scratch,mut window,text,spec)
if result is .Updated { scene.invalidate() }
```

Prepare before the scene step, outside the draw callback. Handle errors before displaying a previous value. Once prepared, the draw callback only needs `let _ = label.draw(mut v,"title")`. This returns false if the label has never been prepared or was closed. Use a stable key. A prepared label keeps its full name on one Text node and adds no tab stop. Describe a heading immediately after drawing when appropriate. Call `let _ = label.close(mut window)` on removal and before closing the window. Never share a texture across windows.

| Status | Host action |
| --- | --- |
| `.Updated` | A new layout was uploaded. Invalidate the scene once. |
| `.Unchanged` | The exact text and spec are cached. No work is due. |
| `.Invalid`, `.TooNarrow`, `.Limit` | Supply valid text or dimensions, allow room for an ellipsis or show an alternate label. The previous successful label remains cached. |
| `.WrongWindow` | Close on the original window and prepare a fresh instance for the new owner. |
| `.Failed` | The host, rendering or image upload was unavailable. Use a fallback. |

`label.metrics()` returns the cached `Option<Metrics>`. For measurement alone, `plasma.typeset.measure(text,spec)` returns the same layout without uploading. It shapes the text on every call. Width, height and first baseline are logical points. `lines` counts displayed lines across paragraphs. `end` is the exclusive original UTF-8 byte offset retained before the ellipsis. `truncated` reports omitted text. `missing` counts unknown glyphs in the displayed layout. Install fonts that cover the intended scripts.

The limits are 1–8,192 UTF-8 bytes without embedded NUL, 6–128 pt type, 0.5–4 backing scale, 1–32 lines and a positive available width up to 4,096 backing pixels. The raster is limited to 2,048 pixels high and 4,194,304 pixels total. A changed label incurs CPU shaping, memory and texture upload costs. Prefer ordinary text for rapidly changing counters. The API resolves direction from content and uses the system sans-serif family. It leaves editable fields, IME, selection and the SDK's native glyph paths unchanged. See the [reproduction](text.md#reproduction) and [measurements](text.md#performance).

## Keyboard navigation

The [keyboard primitives](../plasma/keyboard.blood) provide one remembered Tab stop for a contiguous group of actionable controls. A [gallery example](../examples/gallery/keyboard.blood) uses them with a tool strip. Use one `plasma.RovingFocus {}` per group in application state. Keep the application's committed selection separate from its `cursor`. The cursor remembers where the next Tab entry lands. The host owns the actual keyboard focus.

### Roving focus

1. Define a `plasma.KeyGroup` with the live IDs immediately before and after the group. Supply an ordered slice of `plasma.FocusTarget` values in logical order, each with a unique ID and the same disabled state as its control. When a list changes, supply the current order. Use [FocusScopes.repair](#focus-management) for the separate case where the currently focused control disappears during a mutation.
2. Call `plasma.group_entry(mut v,group,navigate)` immediately after each neighboring leaf. It binds only the Tab direction toward the group. In a cycle with one outside control its ID may serve as both neighbors. Keep the neighbors enabled and update their IDs as the layout changes.
3. Use `plasma.nav_button` to render each item. It exposes the visible name, optional value or key hint, selection, unavailable state and keyboard bindings. An existing control can send `.Activate(id)` on normal activation and call `plasma.group_keys` immediately after its enabled leaf instead. Leave Enter, Space, pointer and accessibility activation on that ordinary action.
4. Pass each `plasma.NavEvent` into `focus.handle(mut cmds,group,order,event)`. Commit a selection when it returns `.Some(id)`. Ignore `.None`. Control activations and movement commands are checked against enabled targets before focus is queued.

```blood
let group = plasma.KeyGroup {
    before: focus_button, after: layout_button,
    axis: .Horizontal, rtl: false, wrap: true, activate_on_focus: false
}
// Inside the strip, use the same stable keys as in the ordered targets.
plasma.nav_button(mut v,"move",plasma.NavButton {
    label: "Move", hint: "Alt M", selected: demo.selected == 1
},group,p,navigate)
```

| Input | Behavior |
| --- | --- |
| Tab or Shift+Tab from the corresponding neighbor | Enters on the remembered enabled ID, otherwise the first enabled member. An empty or fully disabled group passes through. |
| Tab or Shift+Tab on any member | Goes directly to the following or preceding outside control. |
| Left and Right | Move horizontally, reversing in RTL. Up and Down are left to the host. |
| Up and Down | Move vertically, independently of RTL. Left and Right are left to the host. |
| Home and End | Go to the first or last enabled member in logical order. |
| Enter and Space | Activate the focused member. Pointer and accessibility actions use the same route. |

Use `group.logical_index(slot,count)` only for manually positioned physical slots. Calling it inside a [directed Blood row](#reading-direction) would mirror twice. `wrap` defaults to true. Setting it to false stops movement at either edge. Manual activation keeps the selected tool when arrows move focus. `activate_on_focus` also returns the focused ID on group entry and successful moves. Use that mode for selection that is safe to apply immediately.

Blood 0.0.25 adds each projected button to its native tab list in `pkg/ui/routing/routes.blood`. There is no per-button tab index in the public view API. Plasma binds the group's entry and exit directions through `View.on_key`. This keeps all enabled members available to the pointer and access tree. The single-stop traversal contract requires correctly wired neighbors. A direct programmatic focus or accessibility request can still target an individual member.

### Keyboard shortcuts and mnemonics

Declare a small `plasma.shortcuts` table once in the owning surface. The callback receives the original binding index. Omit unavailable actions or mark them disabled. The first enabled exact chord wins. Mnemonics use Alt plus the given character and fold ASCII capitals to lowercase. Show the same chord in the control hint or visible legend.

```blood
plasma.shortcuts(mut v,[
    plasma.Shortcut.mnemonic('M'),
    plasma.Shortcut { key: .Char { ch: 'k' }, mods: ui.Mods { cmd: true } }
],{ i => if i == 0 { navigate(.Activate(move_id)) } else { navigate(.Enter(false)) } })
```

The table reserves Tab and leaves plain typing and Shift-only text alone. It accepts function keys F1 through F12 and modified commands. Blood maps the primary shortcut modifier to `cmd` (Ctrl on Linux and Windows), and Alt to `opt`. Focused key handlers take priority, text fields retain native editing shortcuts and a full-window modal blocks background shortcuts. The OS or host may reserve combinations. Localize mnemonic choices in the application and avoid collisions with text composition. See [verification and limits](keyboard.md).

## Selection and confirmation

For an exclusive group such as plugin versions, update one selected index on each pick. Call `cmds.focus(plasma.segment_id(group, i))` with the scoped group ID and the new index so repeated Left and Right presses follow the selection. This also applies to `choice` using indices 0 and 1. The message factory prepares messages for pointer activation and arrow keys at draw time.

Use `select` for direct access to a short list. Use `picker` to cycle through one device at a time. Pass the original name and let the parent grow vertically. Both controls wrap full labels to the available width. The direct selector uses one accessible button per option and another for the current name. Its text and hit area grow together. Pass the full scoped ID of the selector to the focus helpers. The [gallery event handler](../examples/gallery/main.blood) demonstrates the four `SelectEvent` cases.

| Event | Host response |
| --- | --- |
| `.Open` | Show the options. Focus `plasma.select_item_id(id, selected)` or the first valid index if the selection went stale. |
| `.Focus(i)` | Use `cmds.focus(plasma.select_item_id(id, i))`. Up and Down wrap. Home and End jump to the first and last item. Keep the selection unchanged. |
| `.Pick(i)` | Recheck the index against the current devices and store the choice. Close the list and focus `plasma.select_trigger_id(id)`. |
| `.Close` | Escape or the open trigger closes the list without changing the choice. Restore trigger focus. |

### Searchable device lists

For a different visible and accessible prompt, use a [label catalog](#localization). Initialize a separate search state with `plasma.Search.new()` for each picker in the application model. Keep names and stable device identities in the same order. The [gallery model](../examples/gallery/model.blood) creates its synthetic inventory on the first visit. It also keeps an `editor: ui.TextField = ui.TextField {}` in the model and a `Filter(ui.FieldChange)` variant in its message type.

```blood
plasma.search_select_editor(mut v, "devices", "Keyboard", names, selected, open,
    s.search, s.editor, p, { e => .Select(e) }, { move change => .Filter(move change) })
```

On each transition from closed to open, set `s.editor = plasma.filter_editor()` and clear the query together. This reserves the undo history and starts a fresh editing session. In the update function, use `.Filter(change) => if s.choosing { s.search.apply_edit(mut s.editor,change) }`. Forward every field change so selection, paste and undo work. Only text changes restart the search. After replacing the inventory while open, reset the editor alongside `prepare`. See the [allocation measurements and limits](filtering.md).

The original string callback is still available. With this form use `Filter(str)` and call `s.search.filter(move text)` on edit. Blood manages the editor internally and can allocate while recording rollback state.

```blood
plasma.search_select(mut v, "devices", "Keyboard", names, selected, open,
    s.search, p, { e => .Select(e) }, { move text => .Filter(move text) })
```

- Call `s.search.prepare(names)` once when loading or replacing the inventory, including changes to order and spelling. This clears the query and caches lowercase labels. When transitioning from closed to open, clear the previous query with `s.search.filter("")` and call `s.search.reveal(selected)` for a valid selection.
- Handle `.Open` idempotently. Always focus `plasma.select_filter_id(id)`. When the list is already open, preserve the query, committed selection and visible range. Shift+Tab from the first visible result uses this event to return to the filter. The [gallery update function](../examples/gallery/model.blood) shows this guard.
- The search trims surrounding spaces and uses Unicode simple lowercase substring matching. It preserves accents and does not normalize combining marks. An empty result leaves the selection unchanged.
- Handle `.Focus(i)` by calling `s.search.reveal(i)` and focusing `plasma.select_item_id(id,i)`. The index always refers to the original inventory. The list builds at most four options and wraps labels. Give its parent room to grow or scroll when names span many lines. Wheel, arrows, Home, End and page keys move the visible window. Enter chooses, Escape cancels. Restore trigger focus on either outcome.
- `search.count(names.len())` returns the number of matches. `search.start()` is the first visible offset among matches. Keep the open state and committed selection separate. Revalidate the device before opening it.

### Confirmation

For a modal review, draw `confirmation` last inside a window-sized `v.stack`. On open, call `cmds.focus(plasma.confirmation_cancel_id(id))` with the dialog's scoped ID. Blood confines Tab to the panel and the scrim blocks background clicks. Escape sends cancel. Remove the dialog and restore the opener's focus on either outcome. Guard background actions in the model, and act only on a valid explicit acceptance. The [management example](../examples/gallery/management.blood) uses this helper. For cancellable work, failure and Retry, see [Alert Dialog](#alert-dialog).

## Command palette

Open **Keyboard navigation → Commands** in the gallery and press Ctrl+K. Type `zoom`, `note find` or `duplicate`.

```blood
let commands = [
    plasma.Command { group: "NOTE",label: "New note",hint: "Ctrl+N",words: "add create" },
    plasma.Command { group: "VIEW",label: "Zoom in",hint: "Ctrl+=" },
]
let palette = plasma.CommandPalette.new(host,"commands") // Keep in application state.
let _ = s.palette.open(mut s.root,mut cmds,commands,opener,order)
```

- A command has a `label`, an optional `group`, a `hint` that shows its shortcut and extra `words` that are searched but not shown. The hint does not bind a key. Keep the commands of one group together.
- Call `open` from the handler that owns `Cmds`, for a button or for `plasma.shortcuts`. The `opener` gets focus back on closing. `order` is the focus order it belongs to.
- Draw with `s.palette.render(mut v,root,commands,spec,p,words,send)` in the root's Layer plane. Pass the list it was opened with. `CommandSpec` holds the title, the field's name, the size and the most rows to draw at once.
- Handle every event with `s.palette.handle(mut root,mut cmds,spec,ev,order)`. It returns the index of the command to run. The palette has already closed, so the command can move focus or open a dialog.
- Pass each host event to `s.palette.host(root,scene,event,send)` before ordinary dispatch. The first result says whether to stop, the second is a message to send. After each scene step send the result of `s.palette.settle(root,mut scene)` back to `handle`.
- Every typed word has to appear in the name, group or extra words, in any order. Names that begin with the text come first, then names with a word that begins with it, then other names, then the rest. An empty field lists everything under its group headings.

| Key | Result |
|---|---|
| Down, Up | Highlight the next or previous command. Wraps, and skips disabled commands. |
| Tab, Shift+Tab | The same. Focus stays in the field. |
| Page Down, Page Up | Move eight commands, up to the last or first one. |
| Home, End, Left, Right | Move the caret in the field. |
| Enter | Run the highlighted command. A key held from opening the palette does nothing. |
| Escape | Close and return to the opener. |

Focus stays in the field, so a polite live region says the highlighted command, its shortcut and its position. Each command is also a named button with its state. Blood 0.0.25 cannot link a field to its highlighted option.

## Overlay examples

The [session example](../examples/gallery/examples.blood) combines a live chart, switch rows and a separate source form. The application owns the draft and the saved settings. An invalid draft disables Apply. Escape cancels. Both closing paths return focus to the source button. Disabling both inputs leaves the controls available and explains how to start. A running demo locks its inputs and source until stopped. Changing pages or resetting invalidates the timer generation.

Use the default `activity` call inside a flexible container. If the host already knows the available inner width, pass it as the last argument to draw the bars on one canvas. The gallery computes that width from its viewport, sidebar, divider and margins. Recompute it when the layout or density changes. `v.width()` reports the whole viewport, so it cannot be used as the plot width inside a padded panel. In both forms the plot is decorative and the label, current rate, count and peak stay in the accessibility tree.

```blood
plasma.activity(mut v, "chart", "Input activity", "evt/s", samples, p, inner)
```

The source form uses these controls.

```blood
plasma.segments(mut v, "profiles", ["5.0.6", "5.1.0", "5.1.1–5.1.3"],
    s.profile.to_u64(), p, { i => .Profile(i.to_u32()) })

plasma.setting_row(mut v, "keyboard", "Keyboard", detail,
    s.keyboard, 0.0, p, .Keyboard, if running { .Disabled } else { .Enabled })

plasma.select(mut v, "devices", "Keyboard", names, index, open,
    p, { event => .Select(event) })

plasma.field(mut v, "name", "OBS source name", s.name,
    .Help("Use the same name in OBS."), p, { move text => .Name(move text) })
```

The first example uses the overlay's `u32` profile model. Use the detail string to explain why a row is locked. The application supplies the full device names, tracks the open state and handles the selection messages. See the [gallery](../examples/gallery/examples.blood) for complete draw functions. Keep permission and device checks in the application.

For a warning, pair an inline `notice` with a separate review action. Draw the following dialog only while the review is open.

```blood
plasma.confirmation(mut v, "review", plasma.Confirmation {
    title: "Start a test session?", action: "Start test",
    detail: "Use simulated input only. No devices are opened.",
    button: plasma.ButtonSpec { kind: .Warning }
}, p, .Cancel, .Accept)
```

## Table

Use `plasma.table` for small, read-only grids. See the [Status gallery sample](../examples/gallery/table.blood). Give each `TableColumn` a title and optional `.Start`, `.Center` or `.End` alignment. The flat slice contains row-major values. Empty columns draw nothing and an incomplete final row has no phantom targets.

Pass the current cell index, then store the index from each `.Cell(index)` and keep focus on the table ID. The table has one Tab stop. Arrow keys move to adjacent cells. Home and End stay in the row. The table group announces its header, value and row position. Other cells expose text. Blood does not supply native table roles.

## Data Table

Pass `plasma.data_table` a rectangular slice in display order, a `TableSort`, the selected display row, a `TableCursor`, a positive visible row count and `Labels`. The header stays in place. Move between headers with Left and Right. Enter sorts. Down enters the body and Up from the first row returns to the header. Wheel input moves the window by one row. Arrow navigation reveals the current row. Tab leaves the entire control.

Call `cursor.apply(event, column_count, cell_count, visible_rows)` on each event. Request focus on the table ID for keyboard and click events. Keep a stable source key on `.Cell` and map it back to a display row after `.Sort`. Reset the cursor when replacing the dataset. See the [Status example](../examples/gallery/table.blood).

`Labels` supplies the empty message and sort vocabulary. The table announces the current header and sort order as a polite update. The toolkit exposes a group and text in place of native table, column header and sort roles. Only visible rows enter the accessibility tree.

`TableSort.choose` toggles the current column or starts another in ascending order. `order` returns a stable lexicographic permutation for small complete datasets. Cache it when the input changes. Use a domain comparator for numeric values and dates. The [Status example](../examples/gallery/table.blood) uses zero-padded counts. For an empty slice, the caller supplies the message.

## Calendar

Use `plasma.calendar` with a `Calendar` whose cursor is a valid `CalendarDay` in years 1 through 9999. Pass each `CalendarEvent` to `apply`, then focus `calendar_day_id(owner, cursor, locale)` after rendering. A first pick sets the start. A second completes the inclusive range in either direction. The next pick starts again.

Arrow keys move by day or week. Home and End follow the locale’s week boundaries, Sunday in US English and Monday in German and Polish. Page Up and Page Down clamp to the last available day in the next displayed month. Changing the cursor leaves the selection intact. See the [localization gallery](../examples/gallery/localization.blood).

## Date Picker

Use `date_picker` with `DateFields`. Route `DateEdit` to `edit`. `date()` returns `None` for an incomplete or invalid draft. The disclosure opens a calendar at the last valid date and Escape closes it. Focus `calendar_day_id` on opening and restore the toggle after a pick. The separate `calendar` control supports ranges.

### Editable

`editable` pairs a read button with a single-line field. F2 or activation begins editing. Double-clicking also opens the field. Send `EditRequest` to `Editable.apply` and restore focus to `target(owner)` on a mode change. Enter commits a nonblank draft. Escape discards it. Persist only when `apply` returns true.

## Time Field

`time_field` uses `DateFields` for two editable segments. `minutes()` returns the number of minutes after midnight or `None` during invalid input. Up and Down increment the focused segment and wrap at midnight. The civil date stays unchanged. Segment names follow the locale.

## Migrating from 0.1.0

The original helper signatures remain available. The larger palette is borrowed and no longer derives `Copy`. Use `.clone()` when taking a second owned copy. Exhaustive matches on `Action` need the new Warning arm. The original regular button height was 27 points. The local [density pass](density.md) uses 28 points for Regular and retains 24 for Compact. The unit of distribution is the complete `plasma` folder with its manifest.
