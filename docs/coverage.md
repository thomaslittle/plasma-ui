# What Plasma covers

Use this page to decide which controls to take from Plasma, which to take from Blood and which to build. The [parity audit](PARITY.md) is the source for every Plasma status. Counts were taken on 2026-12-27.

| Plasma source | HAVE | PARTIAL | MISSING | Total |
| --- | --- | --- | --- | --- |
| `main` working tree | 68 | 16 | 69 | 153 |
| Earlier revision `83417068f153` | 5 | 37 | 111 | 153 |

- **HAVE** means a public API with documentation, focus and accessibility tests, light and dark captures and native evidence.
- **PARTIAL** means something usable exists with a gap named in the audit. Most everyday controls are here.
- **MISSING** means Plasma has no public API for it. Blood may.

The 153 rows include chat and AI elements, editors and framework contracts, so the ratio understates coverage for a settings window and overstates it for a data-heavy app.

## Usable now

| Need | Plasma API | Status |
| --- | --- | --- |
| [Feedback and loading](loading.md) | `InlineAlert`, `progress`, `spinner`, `skeleton`, `shimmer` | HAVE |
| [Layout and panels](content.md) | `separator`, `aspect_ratio`, `card`, `group_box`, `description_list` | HAVE |
| [Selectable rows and recovery](content.md) | `Item`, `Empty` | HAVE |
| [Status and count badges, tags, keyboard hints](labels.md) | `badge`, `count_badge`, `tag`, `removable_tag`, `kbd` | HAVE |
| [Typography and links](labels.md) | `typography`, `link` | HAVE |
| [Icons and reader text](media.md) | `Glyph`, `Icon`, `visually_hidden` | HAVE |
| [Images and avatars](media.md) | `Image`, `ImageCache`, `Avatar`, `avatar_group` | HAVE |
| [Buttons and groups](actions.md) (working tree) | `button`, `button_with`, `Button`, `actions`, `button_group`, `toggle_group` | HAVE |
| [Switches and settings rows](switch.md) | `Switch`, `setting`, `setting_row`, `switch_row` | HAVE |
| [Checkboxes, including mixed](checkbox.md) | `checkbox`, `checkbox_with`, `check_summary`, `check_all` | HAVE |
| [Exclusive choices](radio.md) | `radio`, `radio_group`, `radio_handle` | HAVE |
| Segmented buttons | `choice`, `segments` | PARTIAL |
| Page tabs (`main` only) | `tabs` | PARTIAL |
| [Localized numeric draft and bounded steps](number.md#exact-decimal-drafts) | `NumberInput`, `NumberSpec` | HAVE |
| [Validation and submission](number.md#validation-and-submission) | `Form`, `FormErrors`, `Submission` | HAVE |
| [Labeled text input with help or error](inputs.md#field-and-label) | `Field`, `label`, `LabelGesture` | HAVE |
| [Single-line input with optional adornments](inputs.md#input-and-group) | `input`, `input_with_clear`, `InputGroup` | HAVE |
| [Resizable multiline text](inputs.md#textarea) | `Textarea`, `TextareaRows`, `textarea` | HAVE |
| Select and searchable select | `select`, `search_select`, `picker` | PARTIAL |
| [Notifications](api.md#notifications) (working tree) | `ToastQueue`, `Toast` | HAVE |
| Inline notice | `notice` | PARTIAL |
| [Confirmation and Retry](api.md#alert-dialog) (`main` only) | `AlertDialog`, `AlertState` | HAVE |
| [Hover surfaces and side panels](surfaces.md) (working tree) | `Tooltip`, `HoverCard`, `Sheet`, `Drawer` | HAVE |
| Activity chart | `activity` | PARTIAL |
| Focus trap, scopes and return | `focus_trap`, `FocusTrap`, `FocusScopes` | HAVE |
| Arrow-key groups and shortcuts | `KeyGroup`, `RovingFocus`, `shortcuts` | HAVE |

`main` also has popover, popup, dialog, layers, portals, placement, toggle, theme tokens, density, direction, localization and motion as HAVE. Slider and drag and drop are PARTIAL. None of these are in the earlier revision. For a simple synchronous decision, the older `confirmation` helper remains available.

## Where to get the rest

This sorts the MISSING rows by whether Blood 0.0.24 or 0.0.25 offers a counterpart. It compares names and source. It does not claim that the Blood version meets Plasma's bar for keyboard, accessibility or themes.

| Source | Earlier revision | `main` |
| --- | --- | --- |
| `ui.kit` has a counterpart | 17 | 2 |
| `ui.View` has a building block | 7 | 3 |
| No counterpart identified, so compose or build it | 87 | 64 |
| **MISSING** | **111** | **69** |

**From `ui.kit`:** accordion, avatar, badge, drawer, empty state, keyboard hint, menu, popover, progress, radio, skeleton, slider, spinner, tabs, toast, toast queue and tooltip. `main` has its own avatar, badge, drawer, empty state, keyboard hint, popover, progress, radio, skeleton, slider, spinner, tabs, toast, toast queue and tooltip.

**From `ui.View`:** springs for motion, `image`, `icon`, `scroll`, virtual `list`, and `editor` for both multiline text and full editing. You supply the styling. `main` has its own motion and image APIs, uses canvas strokes for its Linux icons and wraps `editor` for multiline text.

**Compose or build yourself:**

- **Both revisions, desktop apps:** table, data table, tree, resizable panes, dock, sidebar, toolbar, menubar, context menu, command palette, status bar, title bar, breadcrumb, pagination and stepper.
- **Both revisions, input:** one-time code, password reveal, date picker, calendar, time field, color picker and rating.
- **Both revisions, content:** collapsible, code block, diff and text view.
- **Both revisions, chat and AI:** messages, prompt input, reasoning, tool calls, sources, tasks and the rest of roadmap phase 8 except confirmation.
- **Earlier revision only:** number input, input group, shimmer, aspect ratio, group box, description list, item, link, tag, accessible icon, visually hidden, button group, hover card, sheet, toggle, popup, placement, portal, root view, slot, direction, localization and drag and drop.

Some of these are short compositions. A context menu can start from `ui.kit.menu_with`, and a collapsible from one accordion section.

## For a fair comparison

- Record the Plasma commit from `package.lock` with your results, so someone else can reproduce them.
- Compare controls that exist on both sides: button, switch, checkbox, segments, field, select and dialog or focus trap. The [starter app](getting-started.md#create-the-app) already puts three of them side by side.
- Count Plasma's focus management and arrow-key navigation separately. They are shared behavior rather than visual controls.
- Both sides use Blood's `ui` renderer, so the native setup is the same for each.
