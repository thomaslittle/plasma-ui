# Plasma parity and roadmap

**Definition of done · Plasma 0.2.0 on Blood 0.0.25 · 2026-12-27**

**Measured inventory, assessed against source.** 68 HAVE / 26 PARTIAL / 59 MISSING of 153 distinct capabilities. These counts measure scope. Work per capability varies. Existing usable behavior is recorded even where an entire reference family is incomplete.

**Measured change.** Intake was 0 HAVE / 42 PARTIAL / 111 MISSING. [Focus Trap](focus.md) brought the inventory to 1 HAVE / 41 PARTIAL / 111 MISSING. [Focus management](management.md) brought it to 2 HAVE / 40 PARTIAL / 111 MISSING. [Keyboard navigation](keyboard.md) moved from PARTIAL to HAVE. The [accessibility semantics pass](semantics.md) moved the count from 3 HAVE / 39 PARTIAL / 111 MISSING to 4 HAVE / 38 PARTIAL / 111 MISSING. Native screen-reader delivery remains a separate requirement. The [Git consumer check](consumer.md#verified-git-dependency) moved Packaging to HAVE, bringing the total to 5 HAVE / 37 PARTIAL / 111 MISSING. The [mixer controls](slider.md) moved Slider and Toggle from MISSING to PARTIAL. The read-only meter is tracked with LinX and does not count as Progress. The [in-window gesture trial](gestures.md) moved Drag and drop from MISSING to PARTIAL. The [opt-in Linux bridge](semantics.md#linux-package-verification) moved the count from 5 HAVE / 40 PARTIAL / 108 MISSING to 6 HAVE / 39 PARTIAL / 108 MISSING. [Theme](theme.md) then moved from PARTIAL to HAVE, bringing the count to 7 HAVE / 38 PARTIAL / 108 MISSING. [Theme tokens](tokens.md) advanced from PARTIAL to HAVE, bringing the count to 8 HAVE / 37 PARTIAL / 108 MISSING. [Density](density.md) closed milestone 1.3 at 9 HAVE / 36 PARTIAL / 108 MISSING. [Direction](direction.md) opened 1.4 at 10 HAVE / 36 PARTIAL / 107 MISSING. [Localization](localization.md) moved from MISSING to HAVE, bringing the count to 11 HAVE / 36 PARTIAL / 106 MISSING. [Motion](motion.md) moved from MISSING to HAVE, bringing the count to 12 HAVE / 36 PARTIAL / 105 MISSING. [Layout and resizing](layout.md) moved from PARTIAL to HAVE, bringing the count to 13 HAVE / 35 PARTIAL / 105 MISSING. [Invalidation and scheduling](scheduling.md) moved from PARTIAL to HAVE, bringing the count to 14 HAVE / 34 PARTIAL / 105 MISSING. [Testing and profiling](profiling.md) closed milestone 1.5 at 15 HAVE / 33 PARTIAL / 105 MISSING. [Root View](root.md) moved from MISSING to HAVE, bringing the count to 16 HAVE / 33 PARTIAL / 104 MISSING. [Slot](slot.md) moved from MISSING to HAVE, bringing the count to 17 HAVE / 33 PARTIAL / 103 MISSING. [Portal](portal.md) moved from MISSING to HAVE, bringing the count to 18 HAVE / 33 PARTIAL / 102 MISSING. The [Toggle speech fix](toggle.md) moved Toggle from PARTIAL to HAVE, bringing the count to 19 HAVE / 32 PARTIAL / 102 MISSING. [Dismissable Layer](layer.md) moved from PARTIAL to HAVE, bringing the count to 20 HAVE / 31 PARTIAL / 102 MISSING. [Overlay and dialog stack](stack.md) closed milestone 2.1 at 21 HAVE / 30 PARTIAL / 102 MISSING. [Placement and collision](placement.md) opened milestone 2.2 at 22 HAVE / 30 PARTIAL / 101 MISSING. [Popup](popup.md) moved through 22 HAVE / 31 PARTIAL / 100 MISSING to 23 HAVE / 30 PARTIAL / 100 MISSING. [Popover](popover.md) moved through 23 HAVE / 31 PARTIAL / 99 MISSING to 24 HAVE / 30 PARTIAL / 99 MISSING, closing milestone 2.2. [Dialog](dialog.md) brought the inventory to 25 HAVE / 29 PARTIAL / 99 MISSING. [Tabs](api.md) moved from MISSING to PARTIAL, bringing the count to 25 HAVE / 30 PARTIAL / 98 MISSING. [Alert Dialog](alert-dialog.md) closed milestone 2.3 at 26 HAVE / 29 PARTIAL / 98 MISSING. [Hover surfaces and panels](surfaces.md), [notifications](toast.md) and [action groups](actions.md) brought the working tree to 35 HAVE / 27 PARTIAL / 91 MISSING. [Binary and exclusive choices](choices.md) closed milestone 3.2 at 39 HAVE / 24 PARTIAL / 90 MISSING. [Icons and images](media.md) closed milestone 3.3 at 44 HAVE / 24 PARTIAL / 85 MISSING. [Labels, type and links](labels.md) closed milestone 3.4 at 49 HAVE / 23 PARTIAL / 81 MISSING. [Content layout](content.md) closed milestone 3.5 at 56 HAVE / 21 PARTIAL / 76 MISSING. [Feedback and loading](loading.md) closed milestone 3.6 at 61 HAVE / 20 PARTIAL / 72 MISSING. [Labeled inputs](inputs.md) closed milestone 4.1 at 66 HAVE / 17 PARTIAL / 70 MISSING. [Number Input and Form](number.md) brought milestone 4.2 to two of four and the inventory to 68 HAVE / 16 PARTIAL / 69 MISSING.

See [current work, milestones and holds](PROGRESS.md). This audit owns each capability and its status. Link the tests, captures and measurements before promoting a row. Run `./scripts/check-parity --update` to refresh both inventories, then `./scripts/check-parity` to verify them. Recheck changed upstream catalogs as a separate revision so scope changes stay visible.

## Scope and evidence

The unit is a public component family, utility or independently testable framework contract. Each row counts once across references. Subparts and variants sit in their parent row. Counts come from the catalog entries below, with status based on the reviewed local code. These are documentation snapshots. A package version identifies the reference release and does not freeze an independently deployed documentation site.

- **G** covers 80 [GPUI Kit component entries](https://gpui-kit.com/component/) at [1.1.0](https://docs.rs/gpui-kit/1.1.0/gpui_kit/). **B** also covers 47 [GPUI Base entries](https://gpui-kit.com/base/), excluding Getting Started. The linked Focus Trap guide identifies itself as 1.0.0. Compare [Focus Trap](https://gpui-kit.com/component/focus-trap/) and [Switch](https://gpui-kit.com/component/switch/) for behavior and variants. GPUI Kit's documentation uses [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Names are normalized and the assessments are Plasma's.
- **S** covers the 66 entries under All Components in [shadcn/ui](https://ui.shadcn.com/docs/components), plus its scroll-fade and shimmer utilities. The reference [CLI release is 4.24.1 and registry release is 0.3.1](https://github.com/shadcn-ui/ui/releases). Copied components lack a single shared runtime version. The [Sonner route](https://ui.shadcn.com/docs/components/sonner) now resolves to Toast. **A** covers all 21 separately listed AI Elements including the shared Message row. External registry submissions, themes, blocks and integration tutorials are excluded.
- **R** covers the 30 [Radix primitives](https://www.radix-ui.com/primitives/docs/components) and five documented utilities, plus the unstable Dismissable Layer exported by [radix-ui 1.10.0](https://raw.githubusercontent.com/radix-ui/primitives/main/packages/react/radix-ui/package.json) in the [umbrella entry point](https://raw.githubusercontent.com/radix-ui/primitives/main/packages/react/radix-ui/src/index.ts). The password and one-time password fields also use unstable exports. This excludes Radix Themes and internal packages.
- **F** adds 20 cross-cutting requirements. Normalize spacing and casing, OTP Input and One-Time Password Field to Input OTP, Scrollable to Scroll Area, Notification to Toast, and Direction Provider to Direction. The GPUI Menu family includes contextual and dropdown triggers. The separate trigger rows track their explicit reference entries. The chart types are variants. Badge and Sidebar require public APIs beyond the existing status dot and gallery navigation.

### Scoring rule

**HAVE** requires public reusable API, documented variants and states, keyboard and pointer contracts where applicable, scene accessibility semantics and focus tests, gallery exercise in light and dark, contrast and density coverage, native evidence and idle and allocation measurements for rendering paths. A source-only check or one application working cannot earn HAVE. The host screen-reader bridge has a separate release gate. Scene semantics do not certify real assistive technology. **PARTIAL** means some relevant reusable behavior exists with the named gap. **MISSING** means Plasma exposes no usable implementation. Blood internals and private gallery drawings alone do not count.

Inspect [keyboard navigation](../plasma/keyboard.blood), [scope management](../plasma/scopes.blood), [focus](../plasma/focus.blood), [controls](../plasma/controls.blood), [forms](../plasma/forms.blood), [selection](../plasma/selection.blood), [activity](../plasma/activity.blood), [gallery](../examples/gallery/), [API](api.md), [native measurements](native.md), [Linux accessibility package](semantics.md#linux-package-verification) and [idle audit](idle.md). No current application, including Input Overlay, sets the order. Its [compatibility map](consumer.md) tracks regressions independently.

## Ordered roadmap

Work top to bottom within each phase, moving dependencies ahead of their consumers. Each numbered milestone closes when every row under it is HAVE. A held item stays open while independent work continues. Haiwire determines the desktop hierarchy, charcoal surfaces and cyan focus. Jawjack is the secondary reference for lilac accents. LinX, Joe’s BEACN Link console, informs the spacing of repeated controls, understated section labels, alignment of values and thin separators. Its reference is the local LinX console capture and the GPUI implementation in `beacn-link-linux/app-gpui/src/ui.rs`. Reference libraries set the interaction and coverage bar. Approval of a package revision belongs to Joe and is independent of local feature work.

### 1. Focus, theme and host contracts

Focus Trap bounds keyboard traversal. Focus management handles entry, return and recovery. Shared keyboard navigation lets menus, toolbars and tabs reuse one policy for directional movement and Tab order. Shared accessibility rules let those controls expose roles, states and relationships consistently. Verify the host bridge separately before relying on desktop speech.

#### 1.1 Focus and keyboard

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Focus Trap | G | HAVE | [Inline, modal and nested return paths](focus.md) cover both directions, disabled and single targets, dismissal, access tree isolation, captures, allocations and idle cost. |
| Focus management | F | HAVE | [Managed scopes and recovery](management.md) cover nested teardown, stale tokens, changed targets, enabled successors, empty lists, native focus, both themes, idle and allocation checks. |
| Keyboard navigation | F | HAVE | [Roving focus, shortcuts and mnemonics](keyboard.md) cover remembered Tab entry, both axes, RTL, wrap and clamp, disabled items, manual and automatic activation, access tree state, native captures, idle and allocation checks. |

#### 1.2 Accessible controls and screen readers

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Accessibility semantics | F | HAVE | [Scene and external checks](semantics.md) cover field feedback, mixed and disabled states, role and name audits, priority and deduplication, light and dark captures, both densities, idle and allocation measurements. Blood uses field-name and switch fallbacks. |
| Accessibility bridge | F | HAVE | The [opt-in Linux package](api.md#optional-linux-screen-reader-bridge) uses stock Blood interfaces. [Private native checks and costs](semantics.md#linux-package-verification) cover assistive actions, focus, speech, selection, two windows, service loss and recovery, Wayland geometry and idle fallback. The stock host remains gated. |

#### 1.3 Themes and density

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Theme | G | HAVE | [Theme preferences and scoped overrides](theme.md) cover explicit modes, live system changes, persisted choices, high contrast, keyboard and assistive focus, both densities, fallback, native captures and release costs. |
| Theme tokens | F | HAVE | [Scoped style values](tokens.md) cover type, spacing, radii, elevation and interaction states. Inherited and overridden controls passed both densities, native focus, AT-SPI, contrast and [release checks](tokens.md#release-measurements). |
| Density | F | HAVE | [Shared metrics](density.md#shared-measurements) align standard targets in both densities. Verified wrapping, pointer edges, live focus, native assistive bounds, [private captures](density.md#private-screenshots) and [update costs](density.md#density-update-costs). |

#### 1.4 Languages, text and motion

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Direction | S R | HAVE | [Inherited reading order](api.md#reading-direction) controls layout, horizontal input and logical popup alignment. Verified [live focus and assistive geometry](direction.md#keyboard-and-assistive-bounds), [both themes](screenshots/README.md#direction) and [costs](direction.md#release-measurements). |
| Localization | F | HAVE | [Catalogs and formatting](api.md#localization) cover control copy, accessible filters, integer plurals, numbers and dates for en-US, de-DE and pl-PL. Verified [live keyboard and AT-SPI switching](localization.md#gallery-and-native-checks), [both themes](screenshots/README.md#localization), [editor costs](localization.md#picker-update-costs) and [idle](localization.md#release-measurements). |
| Text and font metrics | F | PARTIAL | [Prepared Linux labels](api.md#prepared-linux-text) verify fallback, bidirectional rendering, scale, grapheme-safe truncation, [reader geometry](text.md#private-gallery-checks) and [costs](text.md#performance). Blood still needs a [shared shaping fix](text.md#host-boundary) for native fields, selection and IME. |
| Motion | B | HAVE | [Controlled transitions](api.md#motion), [timing and cancellation](motion.md#timing-and-cancellation), [focus and reader checks](motion.md#gallery-and-reader), [captures](screenshots/README.md#motion) and [performance](motion.md#performance). Apps supply the preference. Automatic desktop detection is unverified. |

#### 1.5 Responsive layout and performance

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Layout and resizing | F | HAVE | [Adaptive containers](api.md#adaptive-layout), [keyboard and reader checks](layout.md#gallery-and-reader), [fractional scales](layout.md#scale-checks), [captures](screenshots/README.md#adaptive-layout) and [costs](layout.md#performance). Live monitor changes remain unverified. |
| Invalidation and scheduling | F | HAVE | [Per-window policy and intervals](api.md#window-scheduling) with [controlled clocks](scheduling.md#controlled-clock-checks), [independent windows and reader focus](scheduling.md#gallery-and-reader), [captures](screenshots/README.md#window-scheduling) and [costs](scheduling.md#performance). Hosts signal explicit visibility changes. |
| Testing and profiling | F | HAVE | [Reusable input checks](profiling.md#add-a-component), [resource budgets and failure tests](profiling.md#budgets), [two Linux host builds](profiling.md#measured-comparison) and [captures](screenshots/README.md#component-checks). Native presentation CPU is measured separately. |

#### 1.6 Versioned package

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Packaging | F | HAVE | [Verified 0.2.0 Git revision](consumer.md#verified-git-dependency), offline lock, clean build and native gallery run. Linux still uses temporary SDK staging. |

### 2. Layers, placement and feedback

Build the root and layer stack before anchoring popovers. Menus and pickers need reliable placement and dismissal. Dialogs and transient notices need independent lifetimes.

#### 2.1 Layer ownership and dismissal

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Root View | G | HAVE | [Per-window API](api.md#root-view) with controlled theme, managed focus, layer ownership and live feedback. See [lifetime tests](root.md#tests), [two-window checks](root.md#gallery-and-reader), [captures](screenshots/README.md#root-view) and [performance](root.md#performance). |
| Slot | R | HAVE | [Single-child composition](api.md#slot) keeps the target identity, role, value and native keys. See [scene tests](slot.md#scene-tests), [reader checks](slot.md#gallery-verification), [captures](screenshots/README.md#slot) and [costs](slot.md#performance). |
| Portal | R | HAVE | [Root-level surfaces](api.md#portal) support nonmodal cards and managed dialogs. See [clipping and lifetime tests](portal.md#scene-tests), [reader order](portal.md#gallery-and-reader), [captures](screenshots/README.md#portal) and [costs](portal.md#measurement-boundaries). |
| Dismissable Layer | R | HAVE | [Controlled dismissal](api.md#dismissable-layer) guards the active lifetime, focus branches, outside releases, Escape, explicit Close and vetoes. See [tests](layer.md#scene-tests), [private windows](layer.md#private-windows), [captures](screenshots/README.md#dismissable-layer) and [measurements](layer.md#measurements). |
| Overlay and dialog stack | F | HAVE | [One stack per root](api.md#overlay-and-dialog-stack) orders peers, suspends them under dialogs, replaces a dialog atomically and restores the surviving opener. See [scene cases](stack.md#scene-tests), [private windows](stack.md#private-windows), [captures](screenshots/README.md#overlay-and-dialog-stack), [native costs](stack.md#native-costs) and [release probes](stack.md#release-probes). |

#### 2.2 Anchored popups

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Placement and collision | F | HAVE | [Shared geometry](api.md#placement-and-collision) handles [absolute rectangles](api.md#absolute-placement), logical edges, alignment, gap, flip, shift and reduced offers. [Scene tests](placement.md#geometry-checks), [private gallery](placement.md#private-gallery), [screenshots](screenshots/README.md#placement-and-collision), [idle CPU](placement.md#native-costs) and [release costs](placement.md#release-probes) cover the contract. |
| Popup | B | HAVE | [Root and local panels](api.md#popup) share one lifetime, anchored rendering, guarded dismissal, trigger retirement and focus return. [Controller tests](popup.md#controller-checks), [private Xvfb and Orca](popup.md#private-gallery), [captures](screenshots/README.md#popup), [native costs](popup.md#native-costs) and [release probes](popup.md#release-probes) cover the public API. |
| Popover | G B S R | HAVE | [Named, anchored controls](api.md#popover) support modal containment, nonmodal departure and localized dismissal. See [controller tests](popover.md#controller-checks), [AT-SPI and Orca](popover.md#private-gallery), [both themes and sizes](screenshots/README.md#popover), [idle samples](popover.md#native-costs) and [release probes](popover.md#release-probes). |

#### 2.3 Dialogs and confirmations

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Dialog | G B S R | HAVE | [Controlled dialogs](api.md#dialog) keep a named header above a bounded scroll body or host a [custom surface](api.md#custom-modal-surface). See [traversal and dismissal](dialog.md#controller-checks), [AT-SPI and Orca](dialog.md#private-gallery), [captures](screenshots/README.md#dialog), [idle measurements](dialog.md#native-costs) and [release probes](dialog.md#release-probes). |
| Alert Dialog | G B S R | HAVE | [Explicit confirmations](api.md#alert-dialog) support ordinary and destructive actions, cancellation, busy state and Retry. See [controller checks](alert-dialog.md#controller-checks), [Linux alert semantics and Orca](alert-dialog.md#private-gallery), [captures](screenshots/README.md#alert-dialog), [idle samples](alert-dialog.md#native-costs), [release probes](alert-dialog.md#release-probes) and [compatibility](alert-dialog.md#compatibility). |

#### 2.4 Hover surfaces and side panels

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Tooltip | G B S R | HAVE | [Timed hover, keyboard focus, Escape latch and accessible description](tooltip.md) · [Native checks](surfaces.md#private-gallery-checks) |
| Hover Card | G B S R | HAVE | [Anchored interactive preview with bounded pointer grace and keyboard entry](hover-card.md) · [Native checks](surfaces.md#private-gallery-checks) |
| Sheet | G B S | HAVE | [Four edges, logical direction, scrolling, trapped focus and return](sheet.md) · [Native checks](surfaces.md#private-gallery-checks) |
| Drawer | S | HAVE | [Captured axis drag, snap points, cancellation and keyboard resizing](drawer.md) · [Native checks](surfaces.md#private-gallery-checks) |

#### 2.5 Notifications

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Toast queue | F | HAVE | [Four slots, coalescing, paused expiry and stale action rejection](toast-queue.md) · [Gallery and cost](toast.md#gallery-verification) |
| Toast | G B S R | HAVE | [Controlled actions, live priority, keyboard dismissal and focus return](toast.md) · [Captures](screenshots/README.md#notifications) |

### 3. Visual and interaction building blocks

Finish action, selection and content primitives so later composites share disabled, busy, focus and contrast behavior.

#### 3.1 Actions and toggles

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Button | G B S | HAVE | [Sizes, named icons, disabled loading state and keyboard focus variants](button.md) · [Quiet styling](../examples/gallery/quiet_tests.blood) · [Gallery evidence](actions.md) |
| Button Group | S | HAVE | [Joined actions, direction, both axes and one remembered Tab stop](button-group.md) · [Gallery evidence](actions.md) |
| Toggle | G B S R | HAVE | [Controlled Mute](slider.md#mute-toggle) covers both states, stable names, keyboard, pointer, contrast and disabled behavior. The [Linux bridge](toggle.md) exposes pressed state on activation and refocus. See [captures](screenshots/README.md#toggle) and [cost](toggle.md#cost). |
| Toggle Group | B S R | HAVE | [Required, optional and multiple selection with pressed state and roving focus](toggle-group.md) · [Gallery evidence](actions.md) |

#### 3.2 Binary and exclusive choices

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Switch | G B S R | HAVE | [Standalone sizes, logical label placement, disabled state and RTL](switch.md) · [Gallery evidence](choices.md) |
| Checkbox | G B S R | HAVE | [Mixed selection, wrapped targets, native checkbox actions and locked items](checkbox.md) · [Gallery evidence](choices.md) |
| Radio | G B | HAVE | [Individually named controlled radios and native checked state](radio.md) · [Gallery evidence](choices.md) |
| Radio Group | B S R | HAVE | [Named exclusive options with arrow selection and a single Tab stop](radio.md#group-wiring) · [Gallery evidence](choices.md) |

#### 3.3 Icons and images

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Icon | G | HAVE | [Ten scalable palette-aware vector glyphs and directional arrows](icon.md) · [Gallery evidence](media.md) |
| Accessible Icon | R | HAVE | [Named image semantics and decorative graphics inside one button](icon.md) · [Gallery evidence](media.md) |
| Visually Hidden | R | HAVE | [Persistent screen-reader labels in independently sized stacks](visually-hidden.md) · [Gallery evidence](media.md) |
| Image | G | HAVE | [Intrinsic layout, three fit modes, placeholders, alt text and window-local cache](image.md) · [Gallery evidence](media.md) |
| Avatar | G B S R | HAVE | [Square uploads, initials, placeholders and named group overflow](avatar.md) · [Gallery evidence](media.md) |

#### 3.4 Labels, type and links

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Badge | G S | HAVE | [Status badges and exact accessible counts with capped display](badge.md) · [Gallery evidence](labels.md) |
| Tag | G | HAVE | [Selected and disabled tags with independent removal targets](tag.md) · [Gallery evidence](labels.md) |
| Kbd | G S | HAVE | [Portable shortcut hints, platform symbols and full reader names](kbd.md) · [Gallery evidence](labels.md) |
| Typography | S | HAVE | [Wrapping headings, body, captions and monospace code](typography.md) · [Gallery evidence](labels.md) |
| Link | B | HAVE | [Named application navigation with disabled and visited states](link.md) · [Gallery evidence](labels.md) |

#### 3.5 Content layout

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Separator | S R | HAVE | [Passive named and decorative rules in both axes](content.md#boundaries-and-artwork) · [Private checks](content.md#private-checks) |
| Aspect Ratio | S R | HAVE | [Bounds-aware fitted child frames with clipping](content.md#boundaries-and-artwork) · [Private checks](content.md#private-checks) |
| Card | S | HAVE | [Wrapping title, body and optional scoped actions](content.md#grouped-content) · [Optional outline](api.md#controls-and-styles) · [Private checks](content.md#private-checks) |
| Group Box | G | HAVE | [Named boundaries with related controls](content.md#grouped-content) · [Private checks](content.md#private-checks) |
| Description List | G | HAVE | [Responsive pairs with stable IDs and reader associations](content.md#grouped-content) · [Private checks](content.md#private-checks) |
| Item | S | HAVE | [Selectable media row with a separate action](content.md#selecting-and-removing-items) · [Private checks](content.md#private-checks) |
| Empty | G S | HAVE | [Guidance with optional recovery and focus return](content.md#selecting-and-removing-items) · [Private checks](content.md#private-checks) |

#### 3.6 Feedback and loading

The [read-only level indicator](slider.md#level-indicators) draws normalized measurements and markers without a timer. The [Progress component](loading.md#ranges-and-busy-state) represents work with a known or unknown total.

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Alert | G S | HAVE | [Inline feedback with announcement priority, actions and dismissal](loading.md#alerts-and-focus) · [Private checks](loading.md#private-checks) |
| Progress | G B S R | HAVE | [Measured ranges and unknown totals with read-only semantics](loading.md#ranges-and-busy-state) · [Private checks](loading.md#private-checks) |
| Spinner | G S | HAVE | [Named busy animation or decoration with a static fallback](loading.md#ranges-and-busy-state) · [Private checks](loading.md#private-checks) |
| Skeleton | G S | HAVE | [Passive line, circle and block placeholders](loading.md#motion-and-placeholders) · [Private checks](loading.md#private-checks) |
| Shimmer | G S | HAVE | [Bounded highlight and shared reduced-motion clock](loading.md#motion-and-placeholders) · [Private checks](loading.md#private-checks) |

### 4. Editing and forms

Make field behavior reliable with native input and validation before adding more editors.

#### 4.1 Labeled inputs

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Field | S | HAVE | [Stable editor keys, disabled and required state with help or error relations](inputs.md#field-and-label) · [Private checks](inputs.md#private-checks) |
| Label | G S R | HAVE | [Passive label with guarded pointer activation and reciprocal reader relations](inputs.md#field-and-label) · [Private checks](inputs.md#private-checks) |
| Input | G B S | HAVE | [Controlled sizes, validation, read-only state and focus after clear](inputs.md#input-and-group) · [Private checks](inputs.md#private-checks) |
| Input Group | G S | HAVE | [Shared outline, prefix, suffix, glyph and named action](inputs.md#input-and-group) · [Private checks](inputs.md#private-checks) |
| Textarea | G B S | HAVE | [Multiline editing, controlled resize and bounded auto-growth](inputs.md#textarea) · [Private checks](inputs.md#private-checks) |

#### 4.2 Specialized inputs and forms

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Number Input | G B | HAVE | [Bounded decimal steps, incomplete drafts, correction and point or comma entry](number.md#exact-decimal-drafts) · [Private checks](number.md#private-checks) |
| Input OTP | G B S R | MISSING | Provide segmented entry, paste, deletion, focus and masking. |
| Password Toggle Field | R | MISSING | Support masking and announced visibility changes without leaking values. |
| Form | G R | HAVE | [Ordered validation, first error focus, submission, reset and stale replies](number.md#validation-and-submission) · [Private checks](number.md#private-checks) |

#### 4.3 Editing, IME and clipboard

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Text Selection | B | PARTIAL | The searchable editor retains selection. Expose selectable content and cross-run navigation. |
| History | B | PARTIAL | Search uses Blood undo. Add general command grouping, redo and bounded history. |
| IME | F | PARTIAL | Fields delegate to Blood. Verify composition, candidate placement, commit and cancellation on native hosts. |
| Clipboard integration | F | PARTIAL | Blood editors handle edits. Verify copy, paste, cut, permissions and platform fallbacks. |
| Clipboard | G | MISSING | Provide a copy control with success and error feedback. |

#### 4.4 Value pickers

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Slider | G B S R | PARTIAL | [Controlled single-value sliders](slider.md) work on both axes with pointer capture, step, wheel, keys, disabled states and [grip and rail styles](api.md#controlled-slider). The [Linux reader](slider.md#linux-slider-reader) exposes the range and formatted value. A two-thumb interval and assistive value setting remain open. |
| Rating | G | MISSING | Provide clearable rating, read-only mode and keyboard movement. |
| Color Picker | G B | MISSING | Offer channel entry, swatches, contrast and alpha handling. |

### 5. Collections and navigation

Build scrolling, virtualization and keyboard collections before toolbar and menu families. Haiwire navigation, Jawjack controls and LinX console patterns guide priority among independent items.

#### 5.1 Scrolling and virtual lists

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Scroll Area | G S R | MISSING | Expose scrolling beyond the gallery’s raw Blood viewport. |
| Scrollbar | B | MISSING | Provide thumb sizing, tracks and keyboard control. |
| Scroll Fade | S | MISSING | Indicate overflow without hiding focus. |
| Virtualization | F | PARTIAL | Picker windows are bounded manually. Add keyed ranges, overscan, variable heights and focus retention. |
| Virtual List | G B | MISSING | Build a general virtual list with reveal, selection and accessible counts. |
| List | G | MISSING | Generalize keyed rows, keyboard selection and empty states. |

#### 5.2 Collection interactions

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Drag and drop | F | PARTIAL | [Captured in-window gestures](gestures.md) cover stable IDs, group and box selection, target feedback and cancellation. [LinX Sound Map](gestures.md#linx-sound-map-trial) verified both layouts and tested list changes in the shared model. Add typed transfers, external files, accessible keyboard alternatives and main gallery coverage. |
| Collapsible | G B S R | MISSING | Provide controlled disclosure with expanded state. |
| Accordion | G B S R | MISSING | Compose single and multiple disclosure sections with focus navigation. |
| Tabs | G B S R | PARTIAL | [`tabs_with`](api.md#tabs) is one Tab stop in both orientations and writing directions, with manual or automatic activation and a named panel. Gaps: Blood 0.0.25 has no tab, tab list or tab panel role; the optional Linux bridge gives `tabs` and `tabs_with` the page tab role but has no tab list role and no link from a tab to its panel; Orca has not heard it. |
| Toolbar | G R | MISSING | Group actions with roving focus, labels and overflow. |

#### 5.3 Menus

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Menu | G | PARTIAL | [Shared entries](api.md#menu) cover checks, radios, headings, submenus and typeahead with tests for keys, pointer and right-to-left layouts. Add a menu role, menus inside dialogs and an Orca run. |
| Dropdown Menu | S R | PARTIAL | [A menu button](api.md#menu) opens by press, Down or Up, stays inside the window and returns focus. Add a desktop screen-reader run. |
| Dropdown Button | G | PARTIAL | [A named arrow button](api.md#menu) stands beside any button. Add a joined outline for both halves. |
| Context Menu | S R | PARTIAL | [A right press or Shift+F10](api.md#menu) opens it with submenus. Add the Menu key and long press. |
| Menubar | S R | MISSING | Move between top-level menus and retain keyboard ownership. |

#### 5.4 Navigation and wayfinding

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Navigation Menu | S R | MISSING | Compose links, nested panels and current-item semantics. |
| Nav Stack | B | MISSING | Handle push, pop, back and view restoration. |
| Sidebar | G S | MISSING | Extract a reusable collapsible navigation shell with sections and active states. |
| Breadcrumb | S | MISSING | Expose a path, current item and overflow. |
| Pagination | G B S | MISSING | Provide range, disabled boundaries and keyboard navigation. |
| Stepper | G | MISSING | Track steps, completion, error and optional navigation. |

### 6. Composite workflows and desktop layout

Combine tested layers and collections for select, combobox, command palette and date entry. Build data views before docking and workspace shells.

#### 6.1 Search and selection

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Select | G B S R | PARTIAL | Inline select and picker support full names. Add anchored placement, grouped disabled options and typeahead. |
| Native Select | S | MISSING | Offer a platform-backed or explicitly documented equivalent select. |
| Combobox | G B S | PARTIAL | Searchable selection works. Add editable semantics, popup linkage, multi-select and asynchronous results. The [accessible filter label](api.md#localization) is configurable. Expose custom rows with secondary status. Verify stable selection IDs and focus return in the [application picker](PROGRESS.md#linx-handoff). |
| Command | G S | PARTIAL | [Command palette](api.md#command-palette) covers groups, shortcuts, extra search words, an empty state and focus return with tests for keys and pointer. Add nested pages, asynchronous results and an Orca run. |

#### 6.2 Date entry and settings

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Calendar | G B S | PARTIAL | [Day and range grid](api.md#calendar) with [focus and leap-year tests](../examples/gallery/calendar_tests.blood). Native calendar roles and more locales remain open. |
| Date Picker | G B S | PARTIAL | [Segment entry](api.md#date-picker) and an inline calendar with [validation tests](../examples/gallery/calendar_tests.blood). Anchored popup placement and a paired range editor remain open. |
| Time Field | G B | PARTIAL | [24-hour segments](api.md#time-field) with [rollover tests](../examples/gallery/calendar_tests.blood). Twelve-hour entry and seconds remain open. |
| Questionnaire | G S | MISSING | Compose questions, validation, progression and review. |
| Settings | G | PARTIAL | Individual setting rows exist. Add sections, search, dependencies and reset. |

#### 6.3 Tables and trees

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Table | G B S | PARTIAL | [Controlled cells](api.md#table) support directional traversal and alignment. [Scene tests](../examples/gallery/table_tests.blood) exercise focus and announcements. Native table roles and virtual rows remain outside this control. |
| Data Table | G S | PARTIAL | [Controlled sort and row selection](api.md#data-table) include a fixed header, [stable order tests](../examples/gallery/table_tests.blood) and a scrolling body. Native table roles, filtering, horizontal scrolling, column resizing and virtualization remain open. |
| Tree | G B | MISSING | Provide hierarchy, expansion, navigation and selection. |

#### 6.4 Desktop workspaces

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Resizable | G B S | MISSING | Support split panes, size constraints, handles and keyboard resizing. |
| Dock | G B | MISSING | Compose tabbed panes, splits, drag targets and persistent layouts. |
| Grid Layout | G B | MISSING | Place, move and size dashboard widgets. |
| Status Bar | G | MISSING | Expose compact leading and trailing regions with accessible updates. |
| Title Bar | G | MISSING | Provide window controls, draggable areas and native fallback. |
| Platform integration | F | PARTIAL | One Linux host is proven. Package native menus, window lifecycle, scale changes and platform services. |

### 7. Content, media and communication

Use the common drawing, text and scrolling models for charts, editors and conversation surfaces.

#### 7.1 Charts and galleries

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Chart | G S | PARTIAL | Activity bars exist. Add axes, line, area, pie, candlestick, interaction and accessible summaries. |
| Plot | G B | PARTIAL | Fixed activity rendering only. Expose composable scales, marks and hit testing. |
| Carousel | G S | MISSING | Support slide navigation, announcements and controllable autoplay. |

#### 7.2 Editors and code

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Editor | G B | MISSING | Support code navigation, selection, gutter, folding and highlighting. |
| Code Block | S | MISSING | Expose highlighted code, language, copy and scrolling. |
| Diff | G | MISSING | Render unified and split changes with navigation. |
| Text View | G B | MISSING | Provide selectable rich text, Markdown and HTML rendering. |

#### 7.3 Messages and media

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Attachment | G S | MISSING | Expose file previews, progress, removal and open actions. |
| Message | G S A | MISSING | Compose roles, content, attachments and actions. |
| Bubble | G S | MISSING | Provide aligned conversation surfaces and reactions. |
| Marker | G S | MISSING | Mark conversation boundaries and unread state. |
| Message Scroller | G S | MISSING | Support history loading, tail following and preserved reading position. |
| Speech | G | MISSING | Provide speech state, permissions and cancellation. |
| Trace | S | MISSING | Present structured events, detail and duration. |

### 8. Specialized compositions

Build domain-specific compositions only after their reusable dependencies work. Examples demonstrate APIs and never substitute for them.

#### 8.1 Conversation workflows

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Chain of Thought | A | MISSING | Present application-provided step summaries and disclosure states. |
| Chat | A | MISSING | Compose a transcript and input with streaming updates. |
| Checkpoint | A | MISSING | Represent saved states with restore actions. |
| Confirmation | A | PARTIAL | Generic confirmation exists. Add pending, approved, denied and resolved tool states. |
| Context | A | MISSING | Display context usage with a readable breakdown. |

#### 8.2 Context and prompts

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| File Tree | A | MISSING | Present path hierarchy, expansion and selection. |
| Inline Citation | A | MISSING | Associate inline references with source previews. |
| Model Selector | A | MISSING | Group selectable providers and models with search. |
| Plan | A | MISSING | Present ordered tasks and changing status. |
| Prompt Input | A | MISSING | Compose multiline input, attachments, submit and stop. |

#### 8.3 Agent activity and sources

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Queue | A | MISSING | Show pending work and reorder or cancel it. |
| Reasoning | A | MISSING | Display supplied rationale with expandable detail and duration. |
| Sources | A | MISSING | Present grouped references and link actions. |
| Stack Trace | A | MISSING | Navigate errors and linked frames. |
| Subagent | A | MISSING | Show task status, progress and results. |

#### 8.4 Tasks, tools and results

| Capability | Reference | Plasma | Evidence or next acceptance gap |
|---|---|---|---|
| Suggestion | A | MISSING | Offer keyboard-selectable suggested actions. |
| Task | A | MISSING | Represent progress, details, failure and retry. |
| Terminal | A | MISSING | Provide bounded output, selection and accessible updates. |
| Test Results | A | MISSING | Summarize suites, failures and individual tests. |
| Tool | A | MISSING | Represent tool lifecycle and expandable input and output. |
