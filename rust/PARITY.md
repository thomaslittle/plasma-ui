# Rust Plasma parity

Use the same [scoring rule and reference families](../docs/PARITY.md#scoring-rule) as Blood. Each capability maps by exact name and milestone. Kit availability alone earns no credit. Missing rows inherit the framework contract in the parent audit, independent of Blood status.

**Measured 2026-12-27** · One foundation turn moved Rust from 0 complete, 0 partial, 153 missing to 0 complete, 14 partial, 139 missing. No milestone is closed. [Public API](plasma/src/lib.rs) · [Gallery](gallery/src/main.rs) · [Verification and pace](README.md)

**Measured 2026-12-27** · Paired native testing moved milestone 1.5 Testing and profiling from missing to partial. Rust moved from 0 complete, 14 partial, 139 missing to 0 complete, 15 partial, 138 missing. [Evidence](README.md#blood-synchronization--2026-12-27)

**Measured 2026-12-27** · [Switch rows and keyboard activation](README.md#switch-rows-and-keyboard-activation) extended the evidence for 1.5, 3.1 and 3.2. The count stayed at 0 complete, 15 partial, 138 missing. Tab traversal in individual controls does not establish the reusable navigation and scope policies in 1.1.

**Measured 2026-12-27** · Milestone 1.1 [in-place focus recovery](README.md#in-place-focus-recovery) moved Focus management from missing to partial. Rust moved from 0 complete, 15 partial, 138 missing to 0 complete, 16 partial, 137 missing. Keyboard traversal here uses the host. Shared navigation and focus trapping remain open.

**Measured 2026-12-27** · The [gallery expansion](README.md#native-gallery-and-blood-glyphs) moved Rust from 0 complete, 16 partial, 137 missing to 0 complete, 24 partial, 129 missing. Status and navigation remain gallery examples for the Badge and Sidebar rows.

**Measured 2026-12-27** · [Root and foundation work](README.md#window-roots-and-focus-layers) moved Rust from 0 complete, 24 partial, 129 missing to 0 complete, 32 partial, 121 missing. Adaptive layout and focus management gained tests while remaining partial. The eight newly partial rows include several capabilities exercised by one modal example.

**Measured 2026-12-27** · [Composition and native evidence](README.md#composition-and-native-evidence) moved Rust from 0 complete, 32 partial, 121 missing to 3 complete, 39 partial, 111 missing. Icon and Separator graduated from partial. Accessible Icon went from missing to complete in the same native audit.

**Measured 2026-12-27** · [Dismissal and selection](README.md#batch-4--dismissal-and-selection) moved Rust from 3 complete, 39 partial, 111 missing to 5 complete, 41 partial, 107 missing. Portal and Toggle graduated. Four missing rows became partial. Listbox is the List demonstration, with no separate audit row.

**Measured 2026-12-27** · [Selection and scrolling](README.md#batch-5--selection-and-scrolling) moved Rust from 5 complete, 41 partial, 107 missing to 7 complete, 42 partial, 104 missing. Checkbox and Toggle Group graduated. Three scrolling rows became partial.

**Measured 2026-12-27** · [Overlay ownership and split actions](README.md#batch-6--overlay-ownership-and-split-actions) moved Rust from 7 complete, 42 partial, 104 missing to 10 complete, 41 partial, 102 missing. Slot, Overlay and dialog stack and Virtual List graduated. Virtualization and Dropdown Button became partial.

**Measured 2026-12-27** · [Placement and menus](README.md#batch-7--placement-and-menus) moved Rust from 10 complete, 41 partial, 102 missing to 12 complete, 41 partial, 100 missing. Placement and collision and Popup graduated. Context Menu and Menubar became partial.

**Measured 2026-12-27** · [Popover and menu navigation](README.md#batch-8--popover-and-menu-navigation) moved Rust from 12 complete, 41 partial, 100 missing to 13 complete, 40 partial, 100 missing. Popover graduated, closing milestone 2.2. No missing row moved this batch.

**Measured 2026-12-27** · [Dialogs and horizontal tabs](README.md#batch-9--dialogs-and-horizontal-tabs) moved Rust from 13 complete, 40 partial, 100 missing to 15 complete, 39 partial, 99 missing. Both dialogs graduated. Tabs entered partial.

**Measured 2026-12-27** · [Tabs and previews](README.md#batch-10--tabs-and-previews) moved Rust from 15 complete, 39 partial, 99 missing to 15 complete, 40 partial, 98 missing. Hover Card entered partial. No graduation.

**Measured 2026-12-27** · [Component gallery](README.md#batch-11--component-gallery) moved Rust from 15 complete, 40 partial, 98 missing to 15 complete, 50 partial, 88 missing. Ten new partials, zero graduations.

**Measured 2026-12-27** · [Hover surfaces and panels](README.md#batch-12--hover-surfaces-and-panels) moved Rust from 15 complete, 50 partial, 88 missing to 18 complete, 53 partial, 82 missing. Tooltip and Hover Card graduated. Sheet entered at HAVE. Five rows entered at PARTIAL.

| Milestone | Capability | Rust | Evidence and remaining work |
|---|---|---|---|
| 1.1 | Focus Trap | PARTIAL | [Kit trap and return](screenshots/layers/dark-back.png) in two modal depths, including a single target. Verify inline trap, reader isolation and disabled changes. |
| 1.1 | Focus management | PARTIAL | [Repair](plasma/src/focus.rs) covers disabled, removed and replaced targets, [empty regions](screenshots/recovery/empty.png) and preserved identity. Nested scopes and stale owners have root tests. Accessibility and performance evidence remain open. |
| 1.1 | Keyboard navigation | PARTIAL | [Roving group](plasma/src/keyboard.rs) skips disabled items and separates focus from activation. Check shortcuts, mnemonics and native RTL. |
| 1.2 | Accessibility semantics | MISSING | — |
| 1.2 | Accessibility bridge | MISSING | — |
| 1.3 | Theme | PARTIAL | Explicit modes and accents via Plasma.install. System appearance and persistence remain. |
| 1.3 | Theme tokens | PARTIAL | Generated palette, type, shape, spacing and interaction values. Add elevation and override coverage. |
| 1.3 | Density | PARTIAL | Metrics and button sizing. Check actual hit sizes, including Kit input and switch targets at additional scales. |
| 1.4 | Direction | MISSING | — |
| 1.4 | Localization | MISSING | — |
| 1.4 | Text and font metrics | PARTIAL | [Window shaping and line clamp](plasma/src/typography.rs). Verify fallback, grapheme boundaries, scaling and IME with Blood. |
| 1.4 | Motion | MISSING | — |
| 1.5 | Layout and resizing | PARTIAL | [Adaptive container](plasma/src/layout.rs) and [narrow gallery](screenshots/gallery/narrow.png). Verify scaling and overflow in other hosts. |
| 1.5 | Invalidation and scheduling | PARTIAL | [Intervals and per-window policy](plasma/src/schedule.rs). Controlled clock only. Verify real hidden windows and host frame delivery. |
| 1.5 | Testing and profiling | PARTIAL | [Paired native checks](visual/check) cover buttons, toggles and switch rows. Add profiling budgets and cross-host comparisons. |
| 1.6 | Packaging | PARTIAL | Gallery path dependency. No pinned Git consumer or clean external install yet. |
| 2.1 | Root View | PARTIAL | [Peer suspension and atomic replacement](plasma/src/root/stack.rs). Verify simultaneous OS windows, announcements and speech. |
| 2.1 | Slot | HAVE | [Single-child API](plasma/src/slot.rs), [field and action checks](visual/ownership.py), [scope teardown probe](gallery/src/batch.rs), [scene and costs](screenshots/components/scene.txt). |
| 2.1 | Portal | HAVE | [Owned destinations and managed traps](plasma/src/popup.rs), [native reading order and costs](screenshots/audit/batch4.txt), [paired nested layers](screenshots/layers/light-nested.png) and [keyboard return](README.md#batch-4--dismissal-and-selection). |
| 2.1 | Dismissable Layer | PARTIAL | [Top peer filter](plasma/src/popup/managed.rs) exempts the opener and registered branches. [Interrupted primary press](visual/menus.py) survives window focus loss. Check cross-client pointer capture transfer and detached branch focus. |
| 2.1 | Overlay and dialog stack | HAVE | [Stack API and evidence](README.md#stack-contract), [priority, replacement and cross-root tests](plasma/src/root/stack.rs), [paired return](screenshots/layers/light-resumed.png), [scene and costs](screenshots/layers/stack.txt). |
| 2.2 | Placement and collision | HAVE | [Logical sides, scale, clipping, insets, flip, shift and reduced offers](plasma/src/placement.rs). [Paired bounds and construction costs](screenshots/anchors/evidence.txt). |
| 2.2 | Popup | HAVE | [Managed lifetime and focus handoff](plasma/src/popup/managed.rs), [paired board](screenshots/anchors/shift.png), [scene](screenshots/anchors/nodes.json), [opener replacement](visual/menus.py) and [measurement](README.md#batch-7-verification). |
| 2.2 | Popover | HAVE | [Controlled modal and nonmodal API](plasma/src/popup/managed/popover.rs), [gallery](gallery/src/columns.rs), [native comparison](visual/columns.py), [scene](screenshots/columns/nodes.json) and [costs](screenshots/columns/evidence.txt). |
| 2.3 | Dialog | HAVE | [Bounded body](screenshots/modals/back.png), header, dismissal, focus wrap and [scene](screenshots/modals/back.json). [Measurements](screenshots/modals/evidence.txt). |
| 2.3 | Alert Dialog | HAVE | [Cancel first](screenshots/modals/light-alert.png), disabled, busy, [failure](screenshots/modals/failed.json), retry and stale tickets. [Measurements](screenshots/modals/evidence.txt). |
| 2.4 | Tooltip | HAVE | [Timed hover, focus, Escape latch and trigger description](gallery/src/previews.rs) · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 2.4 | Hover Card | HAVE | [Keyboard entry and return, interactive content and bounded pointer grace](plasma/src/preview.rs) · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 2.4 | Sheet | HAVE | [Logical edges, constrained scrolling and focus trap](plasma/src/sheet.rs) · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 2.4 | Drawer | PARTIAL | [Snaps and drag](plasma/src/drawer.rs) pass. Extract the modal renderer from the gallery and verify capture loss. · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 2.5 | Toast queue | MISSING | — |
| 2.5 | Toast | MISSING | — |
| 3.1 | Button | PARTIAL | [Five variants and disabled click](screenshots/parity/dark.png). [Focus and Enter](screenshots/rows/delete-focus.png) checked on Delete. Verify hover, intrinsic widths and focus return. |
| 3.1 | Button Group | PARTIAL | [Gallery](screenshots/components/buttons-active.png) · Test RTL, focus recovery and mixed widths. |
| 3.1 | Toggle | HAVE | [Pressed and disabled variants](README.md#batch-4--dismissal-and-selection), [native actions and scene](screenshots/audit/batch4.txt) and [paired rendering](screenshots/glyphs/light-pin.png). |
| 3.1 | Toggle Group | HAVE | [Required, optional and multiple selection](README.md#batch-5--selection-and-scrolling), [vertical movement](screenshots/gallery/vertical-next.png) and [scene evidence](screenshots/checks/measurements.txt). |
| 3.2 | Switch | PARTIAL | [Full-row switch](screenshots/rows/dark.png) with [keyboard activation](screenshots/rows/space.png) and disabled skips. Verify wrapping, RTL, speech and focus recovery. |
| 3.2 | Checkbox | HAVE | [Paired modes, scene semantics, wrapping, pointer and focus checks](README.md#batch-5--selection-and-scrolling). |
| 3.2 | Radio | PARTIAL | [Labeled and checked options](plasma/src/choices.rs) expose RadioButton and disabled semantics. Await dedicated Blood radio artwork and native parity. |
| 3.2 | Radio Group | PARTIAL | [Named single-stop group](gallery/src/batch.rs) with keyboard traversal and disabled skip. Check live removal, RTL and Blood visuals. |
| 3.3 | Icon | HAVE | [Sized, tinted masks](plasma/src/icons.rs), [paired native glyphs](screenshots/glyphs/light.png) and [scaling, idle and allocations](README.md#batch-3-graduation-checks). |
| 3.3 | Accessible Icon | HAVE | [Named and decorative graphics](plasma/src/icons.rs), [one image node, no graphic actions](screenshots/audit/measurements.txt) and [native traversal](visual/audit.py). |
| 3.3 | Visually Hidden | MISSING | — |
| 3.3 | Image | MISSING | — |
| 3.3 | Avatar | MISSING | — |
| 3.4 | Badge | PARTIAL | [Gallery](screenshots/components/overflow.png) · Check announcements and contrast. |
| 3.4 | Tag | PARTIAL | [Gallery](screenshots/components/removed.png) · Verify removal focus with reordered tags. |
| 3.4 | Kbd | PARTIAL | [Gallery](screenshots/components/kbd-active.png) · Check native Mac and Windows key labels and fonts. |
| 3.4 | Typography | PARTIAL | Generated scale and body text. Add semantic roles, wrapping and font coverage. |
| 3.4 | Link | MISSING | — |
| 3.5 | Separator | HAVE | [Both axes and semantic modes](plasma/src/popup.rs). [Scene roles and costs](screenshots/audit/measurements.txt), [focus, contrast and density](README.md#batch-3-graduation-checks). |
| 3.5 | Aspect Ratio | PARTIAL | [Gallery](screenshots/components/ratio-active.png) · Verify scaled and height-constrained hosts. |
| 3.5 | Card | PARTIAL | Panel surface with composable children. Add headers, actions and density cases. |
| 3.5 | Group Box | PARTIAL | [Gallery](screenshots/components/group-active.png) · Check reader announcements and compact boundaries. |
| 3.5 | Description List | PARTIAL | [Gallery](screenshots/components/details-active.png) · Exercise long values, compact wrapping and RTL. |
| 3.5 | Item | PARTIAL | [Selectable content and sibling actions](gallery/src/content.rs) await a Blood fixture. · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 3.5 | Empty | PARTIAL | [Create and remove a profile](gallery/src/content.rs) awaits a Blood fixture. · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 3.6 | Alert | PARTIAL | [Inline notices](screenshots/glyphs/light.png) share Blood tone fills. Check announcements, actions and dismissal. |
| 3.6 | Progress | PARTIAL | [Gallery](screenshots/components/progress-active.png) · Check busy announcements and contrast. |
| 3.6 | Spinner | PARTIAL | [Busy status and motion preference](gallery/src/loading.rs) await a Blood fixture and animation profiling. · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 3.6 | Skeleton | PARTIAL | [Loading group and resolved content](gallery/src/loading.rs) await a Blood fixture and animation profiling. · [Native checks](README.md#batch-12--hover-surfaces-and-panels) |
| 3.6 | Shimmer | MISSING | — |
| 4.1 | Field | PARTIAL | [Help and error presentation](plasma/src/forms.rs) with a combined editor name. Native description links, localization and required state remain open. |
| 4.1 | Label | PARTIAL | Visible label. Add explicit association and activation. |
| 4.1 | Input | PARTIAL | Named single-line Kit input. Check read-only, IME, selection and focus behavior. |
| 4.1 | Input Group | MISSING | — |
| 4.1 | Textarea | MISSING | — |
| 4.2 | Number Input | MISSING | — |
| 4.2 | Input OTP | MISSING | — |
| 4.2 | Password Toggle Field | MISSING | — |
| 4.2 | Form | MISSING | — |
| 4.3 | Text Selection | MISSING | — |
| 4.3 | History | MISSING | — |
| 4.3 | IME | MISSING | — |
| 4.3 | Clipboard integration | MISSING | — |
| 4.3 | Clipboard | MISSING | — |
| 4.4 | Slider | PARTIAL | Horizontal Kit slider with app-owned state. Verify drag capture, vertical bounds and keys. |
| 4.4 | Rating | MISSING | — |
| 4.4 | Color Picker | MISSING | — |
| 5.1 | Scroll Area | PARTIAL | [Tracked GPUI viewport](plasma/src/choices.rs) supports vertical overflow. Horizontal scrolling, touch and resize recovery remain. |
| 5.1 | Scrollbar | PARTIAL | [Vertical Kit rail](plasma/src/scrolling.rs). Check thumb drag, horizontal scrolling and density. |
| 5.1 | Scroll Fade | PARTIAL | [Bottom edge tested at Page Down and End](visual/choices.py). Check both axes, intermediate offsets and focus clearance. |
| 5.1 | Virtualization | PARTIAL | [Stable row keys and bounded label work](plasma/src/scrolling.rs). Variable heights, configurable overscan and focus retention across reordering remain. |
| 5.1 | Virtual List | HAVE | [Uniform custom rows, selection and reveal](plasma/src/scrolling.rs), [shrink to three](screenshots/components/records-dark-short.png), [accessible counts and costs](screenshots/components/scene.txt). |
| 5.1 | List | PARTIAL | [Stable keys, groups and prefix search](plasma/src/choices.rs). Check live removal and focus restoration. |
| 5.2 | Drag and drop | MISSING | — |
| 5.2 | Collapsible | PARTIAL | [Gallery](screenshots/components/collapse-active.png) · Test focus recovery when the host collapses focused content. |
| 5.2 | Accordion | PARTIAL | [Gallery](screenshots/components/next-section.png) · Check multi-open focus restoration and reader behavior. |
| 5.2 | Tabs | PARTIAL | [Paired tabs](screenshots/tabs/tabs-end.png) with [manual, vertical and RTL options](plasma/src/segments.rs), named panel and a single selected Tab stop. Explicit accessibility links between tab and panel and native RTL checks remain open. |
| 5.2 | Toolbar | MISSING | — |
| 5.3 | Menu | PARTIAL | [Per-level typeahead and scroll](plasma/src/menu.rs), [Home and End](screenshots/gallery/recent-end.png). Test dynamic replacement, hover intent and deeper stacks. |
| 5.3 | Dropdown Menu | PARTIAL | [Scale-aware committed anchor](gallery/src/batch.rs). Check live removal during drag, scrolling during relayout and trigger return after inventory changes. |
| 5.3 | Dropdown Button | PARTIAL | [Distinct menu and primary actions](plasma/src/popup.rs) exercised by [keyboard and pointer](visual/split.py). Verify disabled state, expanded semantics and contrast. |
| 5.3 | Context Menu | PARTIAL | [Pointer and keyboard anchors](gallery/src/menus.rs), [check item and nested commands](screenshots/gallery/recent.png). [Clipped Recent list](visual/menus.py) scrolls to focused items. Verify touch activation, reader navigation and pointer grace. |
| 5.3 | Menubar | PARTIAL | [Roving triggers](plasma/src/menu.rs), [switch and return](screenshots/gallery/layout-sub.png). [Hover switching and arrow keys](visual/menus.py) pass. Verify RTL, checked-item announcements and lost capture. |
| 5.4 | Navigation Menu | MISSING | — |
| 5.4 | Nav Stack | MISSING | — |
| 5.4 | Sidebar | MISSING | — |
| 5.4 | Breadcrumb | MISSING | — |
| 5.4 | Pagination | MISSING | — |
| 5.4 | Stepper | MISSING | — |
| 6.1 | Select | PARTIAL | [Grouped prefix navigation](screenshots/gallery/typed.png) with disabled skip and manual commit. Dynamic inventory and focus restoration need coverage. |
| 6.1 | Native Select | MISSING | — |
| 6.1 | Combobox | PARTIAL | [Four-row filtered list](screenshots/gallery/filtered.png), source indices and keyboard picks. Verify popup linkage, live inventory changes and IME. |
| 6.1 | Command | MISSING | — |
| 6.2 | Calendar | MISSING | — |
| 6.2 | Date Picker | MISSING | — |
| 6.2 | Time Field | MISSING | — |
| 6.2 | Questionnaire | MISSING | — |
| 6.2 | Settings | MISSING | — |
| 6.3 | Table | MISSING | — |
| 6.3 | Data Table | MISSING | — |
| 6.3 | Tree | MISSING | — |
| 6.4 | Resizable | MISSING | — |
| 6.4 | Dock | MISSING | — |
| 6.4 | Grid Layout | MISSING | — |
| 6.4 | Status Bar | MISSING | — |
| 6.4 | Title Bar | MISSING | — |
| 6.4 | Platform integration | MISSING | — |
| 7.1 | Chart | PARTIAL | [Activity](screenshots/gallery/activity.png) covers flexible trailing bars and statistics. Fixed-width canvas, localization, interaction, accessible summary and other chart types remain open. |
| 7.1 | Plot | MISSING | — |
| 7.1 | Carousel | MISSING | — |
| 7.2 | Editor | MISSING | — |
| 7.2 | Code Block | MISSING | — |
| 7.2 | Diff | MISSING | — |
| 7.2 | Text View | MISSING | — |
| 7.3 | Attachment | MISSING | — |
| 7.3 | Message | MISSING | — |
| 7.3 | Bubble | MISSING | — |
| 7.3 | Marker | MISSING | — |
| 7.3 | Message Scroller | MISSING | — |
| 7.3 | Speech | MISSING | — |
| 7.3 | Trace | MISSING | — |
| 8.1 | Chain of Thought | MISSING | — |
| 8.1 | Chat | MISSING | — |
| 8.1 | Checkpoint | MISSING | — |
| 8.1 | Confirmation | MISSING | — |
| 8.1 | Context | MISSING | — |
| 8.2 | File Tree | MISSING | — |
| 8.2 | Inline Citation | MISSING | — |
| 8.2 | Model Selector | MISSING | — |
| 8.2 | Plan | MISSING | — |
| 8.2 | Prompt Input | MISSING | — |
| 8.3 | Queue | MISSING | — |
| 8.3 | Reasoning | MISSING | — |
| 8.3 | Sources | MISSING | — |
| 8.3 | Stack Trace | MISSING | — |
| 8.3 | Subagent | MISSING | — |
| 8.4 | Suggestion | MISSING | — |
| 8.4 | Task | MISSING | — |
| 8.4 | Terminal | MISSING | — |
| 8.4 | Test Results | MISSING | — |
| 8.4 | Tool | MISSING | — |
