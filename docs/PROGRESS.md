# Plasma UI progress

[Full audit](PARITY.md) · [Milestone map](#milestone-map) · [LinX handoff](#linx-handoff) · [Activity](#activity) · [What counts as done](PARITY.md#scoring-rule)

<!-- summary -->

**Measured on 2026-12-28** · **17 of 36 milestones complete** · **68 of 153 capabilities verified** · 26 partial · 59 missing

**In progress** · [4.2 Specialized inputs and forms](PARITY.md#42-specialized-inputs-and-forms) · 0 of 4 checks complete for Input OTP

**Up next** · Password Toggle Field → Text Selection → History → IME

**[On hold](#on-hold)** · Text and font metrics

<!-- /summary -->

## Now · Input OTP

**Goal** · Offer segmented one-time code entry with predictable focus and an explicit masking policy.

- [ ] Define length, digit, selection, masking and completion rules.
- [ ] Test paste, replacement, deletion, focus movement and recovery from malformed input.
- [ ] Check keyboard and pointer use, reader output and masking across themes and densities.
- [ ] Measure redraw and idle costs and verify the Input Overlay consumer.

**What follows** · Password Toggle Field is the other remaining capability in milestone 4.2.

## On hold

- **Text and font metrics** · The [static-label checks](text.md#private-gallery-checks) passed. Blood still renders plain fields through [one guessed direction and one fallback](text.md#host-boundary). Resume when the host exposes a shared shaping path or a pinned SDK fixes it. Recheck the [editable rocket](semantics.md#unicode-field-access), mixed text, grapheme movement, selection, composition, reader offsets and scaling before promotion.

The [versioned package](consumer.md#verified-git-dependency) predates the local mixer controls and drag sessions. Input Overlay keeps its existing snapshot until a separate migration.

## LinX handoff

**The LinX console uses the mixer controls and both Sound Map layouts use Plasma drag sessions.** The application picker is the next LinX request. This section tracks integration separately from the [framework audit](PARITY.md#scoring-rule). A usable subset can unblock a consumer while a capability remains partial.

- [x] **Slider** · [4.4 Value pickers](PARITY.md#44-value-pickers). Checked bounds and step, minimum at the bottom, maximum at the top, clicks, capture outside the track, release, cancellation, wheel, arrows, Home/End and disabled behavior. Verified name, range declaration and formatted value. LinX owns the scale and silent stop.
- [x] **Mute** · [3.1 Actions and toggles](PARITY.md#31-actions-and-toggles). Verified controlled activation, stable names, keyboard focus, disabled and selected states. Blood represents Toggle as a checked or unchecked button. The [local AT-SPI bridge](toggle.md) now reports a dedicated toggle button with pressed state. LinX [confirmed both states](toggle.md#linx-consumer-confirmation) on activation and refocus.
- [x] **Level indicator** · [3.6 Feedback and loading](PARITY.md#36-feedback-and-loading). Verified both orientations, palette thresholds, optional peak and hold markers and [eight simulated stereo pairs](slider.md#level-indicators). No independent timer, idle draws or per-frame live announcements. LinX owns sampling, smoothing, hold timing and redraw decisions.
- [x] **Notify LinX.** The lead received the [first Slider revision](slider.md#first-linx-handoff) and [combined API, package identifier and test results](slider.md#level-indicators). The console lead confirmed the package digest. Physical device and audio checks remain separate.
- [x] **Verify the initial consumer trial.** LinX reported all four fader and mute tests passing. [Private Xvfb measurements](slider.md#linx-presentation-cost) show no paused presentations. Track native presentation CPU separately from headless scene updates. The [later software Vulkan trial](slider.md#linx-mixer-raster-cost) separated worker CPU and measured the benefit of avoiding opaque background overdraw.
- [x] **Verify the console with Plasma meters.** [All six LinX tests passed](slider.md#linx-with-plasma-level). Capture headless scene cost separately from native CPU and presentation. The [alignment API](slider.md#slider-alignment) removes the need for hardcoded end offsets.
- [x] **Separate software rendering cost.** LinX [compared main-thread and llvmpipe CPU](slider.md#linx-mixer-raster-cost) across the mixer and picker. Hardware GPU attribution is open.
- [x] **Sound Map gesture trial** · [5.2 Collection interactions](PARITY.md#52-collection-interactions). Sound Map comes first for LinX, ahead of the application picker. The [native board and release tests](gestures.md#evidence) exercise captured group drags, Ctrl/Shift, box selection, fresh hits, invalidation, wheel and middle-click. Sent LinX the local package digest and the single-capture limit.
- [x] **Verify Sound Map in LinX.** The [Orbit and Minimal trial](gestures.md#linx-sound-map-trial) passed with simulated apps and devices. Reordering preserved the captured group. Removal, replacement and disconnect cancelled it. Keyboard routing and Undo passed. LinX owns layout, icons, shortcuts, discovery and audio policy.
- [ ] **Application picker** · [6.1 Search and selection](PARITY.md#61-search-and-selection). The local [catalog](api.md#localization) now accepts “Search apps” as both the prompt and accessible name. [Live changes](localization.md#gallery-and-native-checks) preserve the query. Result mapping remains internal. Add custom rows with route or status and keep selections by opaque stable ID across filtering, reordering and changes to the visible range. LinX is composing keyed rows with Plasma field styles and buttons in the interim. Test keyboard search, multiple selections, dismissal and focus return. A [focus-trapped dialog](PARITY.md#23-dialogs-and-confirmations) can host the first trial. The final picker uses an [anchored popup](PARITY.md#22-anchored-popups). LinX owns application discovery, routing and device behavior.
- [x] **Wayland activation adapter** · The [temporary Linux host](activation.md) passed focus transfer, restore and exclusive panel checks under private KWin. The adapter is optional and separate from the Plasma package. [Blood #4823](https://github.com/anomalyco/blood/issues/4823) tracks upstream support.
- [x] **Private LinX activation integration** · LinX reported [tray and second-launch checks](activation.md#linx-handoff) passing for both destinations under virtual KWin. The shortcut portal and watcher were simulated. Physical desktop validation stays with LinX.
- [ ] **Linux global shortcuts** · Open host integration gap, with no scheduled Plasma implementation. LinX wants to open Sound Map while another app has focus. LinX owns the preferred Ctrl+Alt+M binding and the action. A shared XDG GlobalShortcuts adapter would need to handle consent, the actual binding, activation, denial, session loss and cleanup without idle polling. This is separate from the in-window Portal component.

**Measured in the local Blood 0.0.24 source.** `pkg/ui/kit/slider.blood` draws a horizontal track. `pkg/ui/view.blood` provides `View.on_drag` and `View.describe_range`. Plasma now uses those hooks. The generic desktop tree [retains the button fallback](slider.md#desktop-accessibility). The [optional Linux adapter](slider.md#linux-slider-reader) exposes the slider role and numeric range. LinX has the local handoff for its console check.

**Measured by source inspection.** In Blood 0.0.24, `pkg/ui/window/shell.blood` gates `Window.register_hotkey` on `CAP_HOTKEYS`. The Linux implementation in `pkg/ui/linux/shell_linux.c` returns zero. Both X11 and Wayland use `ui_linux_poll_fds`. Input Overlay's `blood/linux/main.blood` and `tray.c` show how to wake a window from a D-Bus descriptor with `Window.watch_fd`, drain events, rearm the one-shot watch and close it explicitly. The watch covers read readiness. The adapter would still need to handle pending writes and deadlines. Plasma's [private GLib experiment](semantics.md#idle-with-the-accessibility-bus) is specific to accessibility. No shortcut registration was attempted.

## Activity

Newest first. Each entry records the work verified at that point. Completing or reopening an audit row changes the verified count.

| Date | What changed | Evidence |
| --- | --- | --- |
| 2026-12-28 | Merged pull requests 3 to 39 with the local work. Command moved from MISSING to PARTIAL. Review fixes: a menu survives losing the entry behind an open submenu, a filtered table keeps its rows in view, a typed date moves the calendar cursor, Input and Input Group use the 3:1 field edge, the custom Navigation dialog exposes its description to screen readers again, the command palette has a dialog name on Linux, and the table sort arrow is drawn instead of using a missing font glyph. All 350 gallery tests and the native checks passed. | [Menu tests](../examples/gallery/menu_tests.blood), [table tests](../examples/gallery/table_tests.blood), [calendar tests](../examples/gallery/calendar_tests.blood), [dialog tests](../examples/gallery/dialog_tests.blood), [field edges](../examples/gallery/field_edge_tests.blood) |
| 2026-12-28 | Menu, Dropdown Menu, Dropdown Button and Context Menu moved from MISSING to PARTIAL. All 174 gallery tests passed on Linux. Mouse and keyboard were driven in a private window in the light, dark and high contrast themes at both densities. Orca was not run. | [Menu](api.md#menu) |
| 2026-12-28 | Documented 36 components and patterns with a checked example on each page. | [Core controls](https://github.com/joenilan/plasma-ui/pull/13), [Values](https://github.com/joenilan/plasma-ui/pull/14), [Forms](https://github.com/joenilan/plasma-ui/pull/15), [Presentation](https://github.com/joenilan/plasma-ui/pull/17), [Pickers](https://github.com/joenilan/plasma-ui/pull/18), [Display](https://github.com/joenilan/plasma-ui/pull/19), [Window host](https://github.com/joenilan/plasma-ui/pull/20), [Overlays](https://github.com/joenilan/plasma-ui/pull/21) |
| 2026-12-28 | Added the guide checker, palette measurements and a changelog with a release note outline. | [Examples](https://github.com/joenilan/plasma-ui/pull/11), [contrast](https://github.com/joenilan/plasma-ui/pull/12), [release notes](https://github.com/joenilan/plasma-ui/pull/22) |
| 2026-12-28 | Added a complete switch example and a component coverage table to the README. | [First window](https://github.com/joenilan/plasma-ui/pull/8) |
| 2026-12-28 | Added prompts for review steps and verification limits. | [Pull request template](https://github.com/joenilan/plasma-ui/pull/7) |
| 2026-12-28 | Added prompts for layout, keyboard and assistive input reports. | [Bug report template](https://github.com/joenilan/plasma-ui/pull/6) |
| 2026-12-28 | Outlined the path from a reproducible gallery case to a reviewed contribution. | [Contributor guide](https://github.com/joenilan/plasma-ui/pull/5) |
| 2026-12-28 | Collected keyboard, focus, announcement and Linux screen-reader checks in one guide. | [Accessibility guide](https://github.com/joenilan/plasma-ui/pull/4) |
| 2026-12-28 | Added contrast checks for solid button fills and level segments. The gallery passed 165 tests on Linux. Field and panel outlines, high contrast level segments and the slider fill stay below 3:1. No capability status changed. | [Boundary tests](../examples/gallery/boundary_tests.blood) |
| 2026-12-27 | Number Input and Form passed together in the working tree. The audit moved from 66 HAVE / 17 PARTIAL / 70 MISSING to 68 / 16 / 69. Milestone 4.2 is at 2 of 4, with 17 of 36 milestones complete. Fixed focus on Done and repeated spin values in Orca. | [Channel form checks and costs](number.md), [captures](screenshots/README.md#channel-form) |
| 2026-12-27 | Field, Label, Input, Input Group and Textarea closed milestone 4.1 in the working tree. The audit moved from 61 HAVE / 20 PARTIAL / 72 MISSING to 66 / 17 / 70 and from 16 to 17 of 36 milestones. | [Labeled input checks and costs](inputs.md), [captures](screenshots/README.md#labeled-inputs) |
| 2026-12-27 | Alert, Progress, Spinner, Skeleton and Shimmer closed milestone 3.6 in the working tree. The audit moved from 56 HAVE / 21 PARTIAL / 76 MISSING to 61 / 20 / 72 and from 15 to 16 of 36 milestones. | [Loading checks and costs](loading.md), [captures](screenshots/README.md#feedback-and-loading) |
| 2026-12-27 | Separator, Aspect Ratio, Card, Group Box, Description List, Item and Empty closed milestone 3.5 in the working tree. The audit moved from 49 HAVE / 23 PARTIAL / 81 MISSING to 56 / 21 / 76 and from 14 to 15 of 36 milestones. | [Mix queue checks and costs](content.md), [captures](screenshots/README.md#content-layout) |
| 2026-12-27 | Badge, Tag, Kbd, Typography and Link closed milestone 3.4 in the working tree. The audit moved from 44 HAVE / 24 PARTIAL / 85 MISSING to 49 / 23 / 81 and from 13 to 14 of 36 milestones. | [Labels checks and costs](labels.md), [captures](screenshots/README.md#labels-type-and-links) |
| 2026-12-27 | Icon, Accessible Icon, Visually Hidden, Image and Avatar closed milestone 3.3 in the working tree. The audit moved from 39 HAVE / 24 PARTIAL / 90 MISSING to 44 / 24 / 85 and from 12 to 13 of 36 milestones. | [Media checks and costs](media.md), [captures](screenshots/README.md#icons-and-images) |
| 2026-12-27 | Switch, Checkbox, Radio and Radio Group closed milestone 3.2 in the working tree. The audit moved from 35 HAVE / 27 PARTIAL / 91 MISSING to 39 / 24 / 90 and from 11 to 12 of 36 milestones. | [Routing checks and costs](choices.md), [captures](screenshots/README.md#binary-and-exclusive-choices) |
| 2026-12-27 | Button, Button Group and Toggle Group closed milestone 3.1 in the working tree. The audit moved from 32 HAVE / 29 PARTIAL / 92 MISSING to 35 / 27 / 91 and from 10 to 11 of 36 milestones. | [Studio Mix checks and costs](actions.md), [captures](screenshots/README.md#actions-and-toggles) |
| 2026-12-27 | Toast queue and Toast closed milestone 2.5 in the working tree. The audit moved from 30 HAVE / 29 PARTIAL / 94 MISSING to 32 / 29 / 92 and from 9 to 10 of 36 milestones. All 198 gallery tests and 67 working-tree Overlay tests passed. | [Queue timing](toast-queue.md), [private checks and cost](toast.md#gallery-verification), [captures](screenshots/README.md#notifications) |
| 2026-12-27 | Tooltip, Hover Card, Sheet and Drawer closed milestone 2.4 in the working tree. The audit moved from 26 HAVE / 29 PARTIAL / 98 MISSING to 30 / 29 / 94 and from 8 to 9 of 36 milestones. The combined gallery passed 186 tests. | [Input, accessibility and performance](surfaces.md), [captures](screenshots/README.md#hover-surfaces-and-side-panels) |
| 2026-12-27 | Migrated both workspaces to Blood 0.0.25. All 164 gallery tests and 67 Overlay tests passed. Checked the pinned consumer snapshot and the current library separately. No capability or milestone count changed. | [Linux checks](consumer.md#current-blood-0025-workspace), [captures](screenshots/README.md#blood-0025) |
| 2026-12-27 | Verified the Linux slider role, signed range, formatted values, disabled state and focus in the private gallery. Orca announced changes and added an incorrect percentage on initial focus. Sent LinX the local adapter details. Slider stays PARTIAL and Tooltip stays active. | [Linux slider reader](slider.md#linux-slider-reader) |
| 2026-12-27 | Alert Dialog closed milestone 2.3. The audit moved from 25 HAVE / 30 PARTIAL / 98 MISSING to 26 / 29 / 98, and from 7 to 8 of 36 complete milestones. Both Blood versions passed the gallery and Orca checks. Tooltip starts 2.4. | [Release probes](alert-dialog.md#release-probes), [compatibility](alert-dialog.md#compatibility) |
| 2026-12-27 | Rejected Unicode whitespace-only alert labels. All 164 gallery tests passed. Checked cancel-first focus, pending cancellation, failure, Retry and focus return in private windows. Orca and independent AT-SPI checks passed. | [Controller](alert-dialog.md#controller-checks), [private checks](alert-dialog.md#private-gallery), [screenshots](screenshots/README.md#alert-dialog) |
| 2026-12-27 | Published Plasma UI under the MIT License and updated the guides to match. No capability status changed. | [License](../LICENSE) |
| 2026-12-27 | Tabs moved from MISSING to PARTIAL with horizontal page tabs. The gallery passed all 164 tests on Linux. The starter app ran on Windows for the first time, on one machine. Mouse clicks worked in both columns. Keyboard activation is not proven. On Windows, 162 gallery tests passed and two could not link the Linux typesetting code. Alert Dialog stays active, and closing it should now give 26 HAVE / 29 PARTIAL / 98 MISSING. | [Tabs](PARITY.md#52-collection-interactions), [Windows run](getting-started.md#what-is-proven-on-windows) |
| 2026-12-27 | The gallery passed 163 tests. The alert controller rejects stale replies and returns a cancellable ticket. The redraw allocation test caught and verified a fix for string copies. | [Alert Dialog](alert-dialog.md#controller-checks) |
| 2026-12-27 | Defined the Alert Dialog contract and checked the role and state boundary in the pinned SDK and ATK. | [Alert Dialog](alert-dialog.md#contract) |
| 2026-12-27 | Verified Dialog and moved to Alert Dialog. The earlier Git package and the local consumer check cover different revisions. | [Release probes](dialog.md#release-probes), [compatibility](dialog.md#compatibility) |
| 2026-12-27 | Verified the fixed description while scrolling, resize with the last action focused and all nine Orca transitions. The final suite now covers a localized, empty dialog. | [Dialog](dialog.md#private-gallery) |
| 2026-12-27 | The gallery passed 158 tests. Dialog now reveals offscreen actions and checks the current owner on dismissal. | [Dialog](dialog.md#controller-checks) |
| 2026-12-27 | Set the Dialog contract. Blood 0.0.24 builds native Tab order from the visible hit list, so test navigation to clipped actions. | [Dialog](dialog.md#contract) |
| 2026-12-27 | Closed milestone 2.2. Verified modal and nonmodal Popover, the isolated consumer and the earlier Git dependency. Recorded the native allocation difference and repeated the launch comparison. | [Popover](popover.md#release-probes), [compatibility](popover.md#compatibility) |
| 2026-12-27 | The fifth Popover test verified RTL placement and the localized UTF-8 name. All 156 tests passed. The two startup series disagree. | [Popover](popover.md#release-probes) |
| 2026-12-27 | Verified 24 captures, native input and 12 Orca focus announcements. The title and explanation preceded Dates in both modes. | [Popover](popover.md#private-gallery) |
| 2026-12-27 | Blood check, four lints and all 155 gallery tests passed after leaving Back reachable when the panel is open. | [Popover](popover.md#controller-checks) |
| 2026-12-27 | Defined Popover behavior for the trigger, keyboard, dismissal and owner changes. | [Popover](popover.md#contract) |
| 2026-12-27 | Verified Popup, including held Escape, delayed open, Orca return, paired movement and the isolated consumer. Two of three capabilities in 2.2 are complete. | [Popup verification](popup.md#private-gallery), [release probes](popup.md#release-probes), [compatibility](popup.md#compatibility) |
| 2026-12-27 | Rechecked all 151 tests after guarding a delayed open and suppressing Escape auto-repeat on the restored trigger. | [Controller checks](popup.md#controller-checks) |
| 2026-12-27 | Private XTest and AT-SPI checks passed. A click over Appearance dismissed one popup and kept the gallery on the same page. Verified 30 captures. | [Popup](popup.md#private-gallery) |
| 2026-12-27 | All 151 tests passed with the new controller, shared geometry and five popup test cases. Blood check and four lint targets passed. | [Popup](popup.md#controller-checks) |
| 2026-12-27 | Mapped Popup to the existing placement, Portal, dismissal and stack primitives. The public controller is next. | [Popup](popup.md#behavior) |
| 2026-12-27 | Verified Placement and collision, the first capability of milestone 2.2. The old committed package and the current working-tree overlay passed separate checks. | [Release probes](placement.md#release-probes), [compatibility](placement.md#compatibility) and [screenshots](screenshots/README.md#placement-and-collision) |
| 2026-12-27 | Corrected a diagonal jump and verified four adjacent corners, committed RTL portal geometry, all 146 tests and the private dark and light windows. | [Placement and collision](placement.md#private-gallery) |
| 2026-12-27 | All 144 gallery tests passed, including five placement tests. Blood check and four lint targets passed. | [Placement and collision](placement.md#geometry-checks) |
| 2026-12-27 | Checked the scene lookup and viewport contracts in Blood 0.0.24. Specified the shared geometry and tie rules. | [Placement and collision](placement.md#coordinate-contract) |
| 2026-12-27 | Closed milestone 2.1 with shared peer ordering, nested confirmation and focus recovery. The committed package and the working-tree overlay passed separate checks. | [Release probes](stack.md#release-probes), [private captures](screenshots/README.md#overlay-and-dialog-stack) and [compatibility](stack.md#compatibility) |
| 2026-12-27 | The dialog now exposes its title as its AT-SPI name. Orca announced the group before Cancel, and the final private checks passed in both themes. | [Overlay and dialog stack](stack.md#reader-verification) |
| 2026-12-27 | Reopened the reader check. Orca announced Cancel, but the previous question left the group name in a separate label. The new dialog title names the specific group. | [Reader test](../scripts/native/theme/stack.py) |
| 2026-12-27 | Private native checks and 139 gallery tests passed after making the tip actions adaptive. Recorded paired baseline and new confirmation samples. | [Overlay and dialog stack](stack.md#private-windows) |
| 2026-12-27 | The stack passed 138 gallery tests. Replaced positional policy flags with OverlayPolicy and reran all four lints cleanly. | [Overlay and dialog stack](stack.md#scene-tests) |
| 2026-12-27 | Mapped the current portal and modal paths. Recorded the policy for simultaneous surfaces, replacement and owner loss. | [Overlay and dialog stack](stack.md#ownership) |
| 2026-12-27 | Closed the broader Toggle reader check. The independent AT-SPI and Orca suite passed, along with the private tokens, density, direction and localization runs. | [Reader results and handoff hashes](toggle.md#reader-coverage) |
| 2026-12-27 | Verified Dismissable Layer. The open dialogs recorded zero idle frames and zero tracked requests. The 10,000 outside cycles allocated no Blood heap memory. Alternating launch and keyboard runs showed timing variation. | [Measurements](layer.md#measurements), [paired checks](layer.md#paired-checks), [screenshots](screenshots/README.md#dismissable-layer) and [consumer coverage](layer.md#package-and-consumer) |
| 2026-12-27 | Reopened the broader reader check. The private gallery now exported Typography as a toggle button, but the client still required a push button. Updated the expectations for Typography, density, direction and theme tokens. The Mute speech trace itself passed again. | [Role coverage](toggle.md#reader-coverage) |
| 2026-12-27 | Both private themes passed. One outside click returned to Workspace and the next returned to Open shortcuts without activating Appearance underneath. | [Dismissable Layer](layer.md#private-windows) |
| 2026-12-27 | Verified the frozen 0.2.0 Git dependency and its matching gallery. The isolated Input Overlay passed 67 tests and its private demo against local source. Neither result promotes a new pin. | [Scope of the checks](layer.md#package-and-consumer) |
| 2026-12-27 | Verified all 133 gallery tests again, including plain Escape auto-repeat after nested return. Blood check and the four lint targets passed with no findings. | [Layer checks](layer.md#scene-tests) |
| 2026-12-27 | Reproduced the LinX Mute report in the gallery and verified Toggle. Orca announced pressed and not pressed on activation and refocus. The matching bridge and control preserve the artwork and name. | [Speech trace](toggle.md#speech-regression), [captures](screenshots/README.md#toggle) and [measurements](toggle.md#cost) |
| 2026-12-27 | All 133 gallery tests passed in the first run. The lint pass advised removing two large implicit copies. Both declarations now borrow their state and await the combined recheck. | [Dismissable Layer](layer.md#scene-tests) |
| 2026-12-27 | The Blood route table includes decorative click targets in Tab order. Outside clicks need a path that preserves the focused control. | [Dismissable Layer](layer.md#input-audit) |
| 2026-12-27 | Verified Portal. The tip completed 10,000 headless cycles without Blood heap allocations. Shared accessibility sessions showed occasional native requests without frames. Fresh sessions passed the strict idle check. | [API](api.md#portal), [captures](screenshots/README.md#portal), [allocation trace](portal.md#idle-allocation-investigation), [costs](portal.md#paired-gallery-cycles) and [checks](portal.md#verification) |
| 2026-12-27 | The new 480 × 470 bounds assertion passed in dark and light. The full Open shortcuts button stays clear of the card. Independent accessibility sessions passed the unchanged idle assertion. | [Portal](portal.md#narrow-gallery-correction) |
| 2026-12-27 | Reopened the gallery check after a 480 × 470 preview showed the nonmodal card covering part of the Open shortcuts button. Center clicks alone missed it. | [Narrow layout](portal.md#gallery-and-reader) |
| 2026-12-27 | Both private AT-SPI runs found one tip after its trigger. Clicking the base action replaced the tip and Escape returned through both modal levels. | [Portal](portal.md#gallery-and-reader) |
| 2026-12-27 | All 129 gallery tests passed. A detached button outside a clipped source received pointer input and preserved forward and reverse Tab order. | [Portal](portal.md#scene-tests) |
| 2026-12-27 | Mapped Portal to a sibling of the scrolling workspace. A raised descendant still inherits its parent clip. A full-window input barrier also changes the reader tree. | [Portal](portal.md#render-order-and-ownership) |
| 2026-12-27 | Verified Slot. The declaration probe added 7.35 ns at the median and used zero Blood heap allocations. Native idle samples had zero presentations. The isolated overlay suite and committed package smoke test passed. | [API](api.md#slot), [captures](screenshots/README.md#slot), [performance](slot.md#performance) and [compatibility](slot.md#compatibility) |
| 2026-12-27 | Private X11 checks passed before and after Slot. The controls and focus rings matched pixel for pixel across the four screenshot pairs. | [Slot](slot.md#gallery-verification) |
| 2026-12-27 | All 125 gallery tests passed, including six Slot cases. Direct inspection of the committed accessibility bytes preserved the accented editor value. | [Slot](slot.md#scene-tests) |
| 2026-12-27 | Mapped Slot to the original child ID and the exclusive end of its declaration subtree. A closed row can have a different ID from its last descendant. | [Slot](slot.md#targeting) |
| 2026-12-27 | Verified Root View in both gallery hosts. Two sets of 60,000 headless cycles used zero Blood heap allocations. Native reader and renderer requests are measured separately. | [API](api.md#root-view), [captures](screenshots/README.md#root-view), [measurements](root.md#performance) and [checks](root.md#verification) |
| 2026-12-27 | Nested confirmation and focus return passed in both themes. Closing the first window left the other window's dialog and controls usable. | [Private captures](screenshots/README.md#root-view) and [reader checks](root.md#gallery-and-reader) |
| 2026-12-27 | All 119 gallery tests passed with the new root. Stale and foreign layer actions leave the active window unchanged. | [Root tests](root.md#tests) |
| 2026-12-27 | Mapped the independent modal and live-region owners. The root will keep the window lifetime separate from the render key. | [Window ownership](root.md#window-ownership) |
| 2026-12-27 | Verified Testing and profiling and closed milestone 1.5. The plain and accessible galleries matched for Checkbox and Switch in both themes. All 64 measured keys produced one frame each. All eight idle samples had zero presentations and intercepted allocations. | [Native results](profiling.md#measured-comparison) and [captures](screenshots/README.md#component-checks) |
| 2026-12-27 | Added the native comparison and verified the budget rules against synthetic failures. Next verify the stricter limits in both hosts. | [Component checks](profiling.md#budgets) |
| 2026-12-27 | Verified Invalidation and scheduling. Median poll returns while hidden fell from nine to two per four seconds. Active presentations stayed at nine. All 115 gallery, eight drag and 67 overlay tests passed. | [Measurements](scheduling.md#performance), [screenshots](screenshots/README.md#window-scheduling) and [checks](scheduling.md#verification) |
| 2026-12-27 | Verified independent window scheduling and focus with an external reader. The six settled samples had no presents. | [Private gallery checks](scheduling.md#gallery-and-reader) |
| 2026-12-27 | The gallery and reader now share the scheduling policy. The 115 tests passed. Next check independent native windows, hiding and restore. | [Controlled clock checks](scheduling.md#controlled-clock-checks) |
| 2026-12-27 | LinX handoff. The optional Wayland host transferred focus both ways in three private KWin sessions. LinX source compatibility passed. Integrated desktop activation remains open. | [Activation checks](activation.md#verification) |
| 2026-12-27 | Opened Invalidation and scheduling. Both gallery hosts combine several waits and separately check for pending submissions. Next test a shared policy with independent windows. | [Host inventory](scheduling.md#host-inventory) |
| 2026-12-27 | Verified Layout and resizing. All 110 gallery and 67 consumer tests passed. The 40,000 measured scene updates used zero Blood heap allocations. All 12 native idle samples had zero presentations. | [Screenshots](screenshots/README.md#adaptive-layout), [timings](layout.md#performance) and [checks](layout.md#verification) |
| 2026-12-27 | The 110 scene tests and private reader checks passed. Regular now grows from 470 to 471 points at the old boundary. Compare active and settled costs and complete the release checks next. | [Verify both gallery layouts and accessibility through resize](layout.md#gallery-and-reader) |
| 2026-12-27 | All 107 gallery tests passed with the reusable container. Next exercise it in the device picker and the session preview during resize. | [Verify insets, inclusive thresholds, fractional edges and stable keys](layout.md#container-contract) |
| 2026-12-27 | Opened 1.5. Widening the window from 679 to 680 points reduced the measured inner width by 31 points in Regular and 23 in Compact. Next define how nested layouts choose a breakpoint. | [Resize measurements](layout.md#native-baseline) |
| 2026-12-27 | Verified Motion. Full, Reduced and Instant passed the keyboard and reader checks. The gallery passed 103 tests. Warmed updates allocated no Blood heap memory and settled windows stopped presenting. Layout and resizing is next. | [Screenshots](screenshots/README.md#motion), [costs](motion.md#performance) and [verification](motion.md#verification) |
| 2026-12-27 | Both themes passed the private window checks, including a reversal before the first trip ended. All 103 gallery tests passed. Measure native and headless costs and run compatibility checks next. | [Verify keyboard, pointer and reader state through reversal](motion.md#gallery-and-reader) |
| 2026-12-27 | All 101 tests passed. The normalized track disarms on cancel and settles immediately under Reduced or Instant. Next verify the gallery and reader. | [Verify timing, interruption and cancellation](motion.md#timing-and-cancellation) |
| 2026-12-27 | Blood exposes retargetable tracks and motion preferences. The Linux host does not advertise reduced-motion reporting. Next define interruption and immediate completion rules. | [Map motion policy, clocks and desktop support](motion.md#host-inventory) |
| 2026-12-27 | Verified static text at both densities and both line limits with full reader names, zero idle presents and no warmed Blood heap allocations. Native field shaping remains open. Motion is next. | [Captures](screenshots/README.md#text-and-font-metrics), [measurements](text.md#performance) and [compatibility](text.md#verification) |
| 2026-12-27 | All 97 tests passed. The label probe checked fallback, truncation, three backing scales and texture ownership. Next measure idle, allocations and compatibility. | [Verify prepared text metrics, fallback and grapheme boundaries](text.md#prepared-labels) |
| 2026-12-27 | Measurement and drawing both use one guessed direction and one fallback. Native editing needs a Blood fix. Next verify prepared static text, boundaries and scaling. | [Separate native host and Plasma responsibilities](text.md#host-boundary) |
| 2026-12-27 | The native sample reproduced both defects while AT-SPI retained the original labels. Trace the SDK paths next. | [Reproduce missing and reversed glyphs](text.md#reproduction) |
| 2026-12-27 | Verified Localization. All 94 gallery tests and 67 isolated consumer tests passed. Private native checks covered both themes, densities and directions. The next check covers text and font metrics. | [Captures](screenshots/README.md#localization), [editor measurements](localization.md#picker-update-costs), [native costs](localization.md#release-measurements) and [compatibility](localization.md#verification) |
| 2026-12-27 | All 92 scene tests passed. The local ICU comparison matched 2,457 cases across US English, German and Polish. The private gallery and cost comparisons follow. | [Check regional formats against ICU](localization.md#format-boundaries) |
| 2026-12-27 | Both search entry points accepted application wording. All 89 tests passed, including a language change with a focused filter. Next are plural and formatting boundaries. | [Verify label overrides and stable identities](localization.md#label-ownership) |
| 2026-12-27 | The picker uses one label for the placeholder and the reader. Blood supplies date templates and locale metadata. Application-owned wording and fallback come next. | [Inventory control copy and Blood facilities](localization.md#inventory) |
| 2026-12-27 | Verified Direction. The gallery passed 87 tests, and the isolated consumer passed 67 tests and its offline demo. Localization is next. | [Release and idle measurements](direction.md#release-measurements) and [direction update costs](direction.md#direction-update-costs) |
| 2026-12-27 | Both native themes and all 87 scene tests passed. A separate run and a lazily bound font fixed the gallery heading. General mixed-script fallback remains open under Text and font metrics. | [Verify live focus and assistive bounds](direction.md#keyboard-and-assistive-bounds) |
| 2026-12-27 | All 86 scene tests passed with the new API. The native reader and focused layout checks follow. | [Verify direction overrides and inline placement](direction.md#shared-direction) |
| 2026-12-27 | Blood mirrors boxes and leaf padding. Segmented arrows, the hand-reversed tool strip and logical anchor alignment need a shared direction. | [Audit inherited layout and input](direction.md#baseline) |
| 2026-12-27 | Verified Density and closed milestone 1.3. All 84 gallery tests and 67 isolated consumer tests passed. Direction starts milestone 1.4. | [Native release measurements](density.md#release-measurements) and [density costs](density.md#density-update-costs) |
| 2026-12-27 | Verified both density transitions across the component pages, pointer edges, assistive bounds and persistence. Release and compatibility checks are next. | [Check focus, hit areas and assistive bounds](density.md#keyboard-and-assistive-bounds) |
| 2026-12-27 | The new sizes and wrapped-label tests passed with the previous 80 tests. Next comes live focus and assistive geometry at the minimum window. | [Share density metrics and verify wrapping](density.md#shared-measurements) |
| 2026-12-27 | The private reader found 20 point swatches and 21 or 23 point segmented options. Shared control sizes and wrapping come next. | [Measure existing control geometry](density.md#baseline) |
| 2026-12-27 | Theme tokens moved to verified. The gallery passed 80 tests, and the isolated overlay passed 67 tests and its offline demo. Density is next. | [Release and allocation comparison](tokens.md#release-measurements) |
| 2026-12-27 | Verified inherited and custom tokens with 80 gallery tests, native focus, AT-SPI, contrast and narrow layouts. Release costs and consumer compatibility are next. | [Compare rendered controls and keyboard behavior](tokens.md#interactive-comparison) |
| 2026-12-27 | The gallery passed 79 tests with the scoped token API. The next check exercises the controls and their gallery examples. | [Verify token defaults and nested overrides](tokens.md#scope-and-inheritance) |
| 2026-12-27 | Audited control and gallery styles. The next check covers inherited values and isolated overrides. | [Map the shared styling defaults](tokens.md#inventory) |
| 2026-12-26 | Theme moved to verified. Skipping empty bus reads removed the remaining idle allocations. The gallery passed 77 tests, and the isolated overlay passed 67 tests and its demo. Theme tokens are next. | [Release and update measurements](theme.md#release-measurements) |
| 2026-12-26 | Fixed preview focus at the minimum window size. Verified desktop changes, restoration, high contrast, manual overrides and unchanged idle presentation count after repeated signals. | [Private interaction checks](theme.md#private-interaction-checks) |
| 2026-12-26 | Verified theme resolution, all 40 preference round trips, invalid data and nested scope isolation. Desktop integration and native checks follow. | [Preference and scope checks](theme.md#preference-and-scope-checks) |
| 2026-12-26 | Completed the optional Linux bridge on stock Blood. Private Orca speech, late service discovery, full bus and registry recovery, two windows and Wayland passed. This closes 1.2. Theme is next. | [External checks and release costs](semantics.md#linux-package-verification) |
| 2026-12-26 | Orca exposed duplicate speech on field validation. Linking the visible note to a stable field name fixed it in the diagnostic host. Focus, state, window geometry and reconnect checks passed. Stock Blood still disables delivery. | [Speech evidence and host boundary](semantics.md#window-lifecycle-and-orca-speech) |
| 2026-12-26 | Integrated GLib readiness with the private Blood wait. Median blocking poll returns fell from 123.79 to 0.60 per second. The next check covers host lifecycle and speech. | [Idle measurements and limits](semantics.md#idle-with-the-accessibility-bus) |
| 2026-12-26 | Verified committed entry text, caret and selection through a private Linux bridge in both themes. The stock host still lacks caret transport. | [External client and visual fallback gap](semantics.md#unicode-field-access) |
| 2026-12-26 | Verified the LinX Sound Map integration in an isolated console copy. All 14 tests passed. Both layouts recorded zero Blood heap allocations over 1,000 captured moves each in the LinX benchmark. | [Consumer verification and limits](gestures.md#linx-sound-map-trial) |
| 2026-12-26 | Prioritized Sound Map for LinX and handed off the controlled in-window gesture trial. Drag and drop moves from missing to partial. | [Native checks, allocations and captures](gestures.md) |
| 2026-12-26 | Added shared slider travel and end inset metrics. All six tests passed in an isolated LinX copy using both metrics. All five gallery captures matched. | [Geometry checks](slider.md#slider-alignment) |
| 2026-12-26 | Confirmed the full LinX scene averaged 83.114 µs per headless update with zero Blood allocations. The separate native runs measured 30.53% of a core active and 0.0094% paused. | [Plasma Level trial](slider.md#linx-with-plasma-level) |
| 2026-12-26 | Recomputed the initial LinX trial medians. Active CPU was 29.60% of one core and paused CPU was 0.008%. A separate probe measured 9.408 ms of thread CPU per presentation. | [Presentation and measurement limits](slider.md#linx-presentation-cost) |
| 2026-12-26 | Confirmed the LinX Blood console source uses all three controls for channel gain, mute, stereo sends and return levels. | [Consumer source inspection](slider.md#linx-console) |
| 2026-12-26 | Sent LinX the combined mixer trial after native checks and the 16-bar allocation probe. Toggle moves from missing to partial. Resumed the accessibility bridge at text and caret support. | [Current captures and measurements](slider.md#level-indicators) |
| 2026-12-26 | Verified the controlled Mute toggle in all themes and densities. The private desktop checks covered keyboard and pointer activation. | [Mute toggle](slider.md#mute-toggle) |
| 2026-12-26 | Sent LinX the first local Slider trial. Both themes passed native input and idle checks. The single-value control moves from missing to partial. | [Measurements and remaining limits](slider.md) |
| 2026-12-26 | Verified five Slider input scenarios including capture outside the track, cancellation and mirrored horizontal input. | [Scene tests](../examples/gallery/slider_input_tests.blood) |
| 2026-12-26 | Completed versioned packaging. The resolved 0.2.0 library passed the external gallery check and private native run. | [Clean checkout and Git consumer](consumer.md#verified-git-dependency) |
| 2026-12-26 | Verified one assistive activation before starting XTest. The counter and dialog remained correct after invalid requests. | [AT-SPI action trial](semantics.md#assistive-activation) |
| 2026-12-26 | Verified the private Linux client could read mixed state, correction and prioritized announcements. The ordinary host remains gated. | [External client](semantics.md#external-client) |
| 2026-12-26 | Completed Accessibility semantics. All six checks passed, bringing verified coverage from three to four capabilities. | [Gallery, contrast, tests, performance and consumer check](semantics.md) |
| 2026-12-26 | Verified control roles across themes and densities. Removed the status dot, notice stripe and dividers from the accessibility tree. | [Role checks](../examples/gallery/semantics_tests.blood) |
| 2026-12-26 | Verified status and validation priorities, duplicate suppression, re-arming and failed delivery. | [Live announcements](../examples/gallery/announcement_tests.blood) |
| 2026-12-26 | Verified mixed, checked, unchecked and disabled states with keyboard, pointer and accessibility actions. | [Checkbox checks](../examples/gallery/checkbox_tests.blood) |
| 2026-12-26 | Verified focused fields, note replacement, removal and separate UTF-8 values. | [Field checks](../examples/gallery/field_tests.blood) |
| 2026-12-26 | Mapped the LinX console to existing milestones and defined when to hand off the first local Slider trial. | [Consumer requirements and SDK baseline](#linx-handoff) |
| 2026-12-26 | Established the accessibility baseline. The stock Linux host still disables screen-reader delivery. | [Scene tests and host probe](api.md#accessibility-baseline) |
| 2026-12-26 | Verified the overlay against the same locked Blood release in an isolated copy. | [Consumer check](consumer.md#local-020-compatibility-check) |
| 2026-12-26 | Migrated the workspace to Blood 0.0.24 and verified the native gallery in both themes. | [Linux build and captures](consumer.md#historical-blood-0024-workspace) |
| 2026-12-26 | Completed keyboard navigation. Focus, recovery and keyboard traversal now work together. | [Keyboard demo and measurements](keyboard.md) |
| 2026-12-26 | Completed focus management, including recovery after a target disappears. | [Focus recovery](management.md) |
| 2026-12-26 | Completed Focus Trap with inline and nested modal traversal. | [Focus tests and captures](focus.md) |

## Completed · Theme

**Goal** · Applications can follow the system, explicitly choose a theme and override it for one subtree without losing state, focus or accessibility.

- [x] Verified [theme precedence and preference decoding](theme.md#preference-and-scope-checks) for explicit modes, System, higher contrast and invalid settings.
- [x] Verified [scoped themes](theme.md#preference-and-scope-checks), sibling isolation, nested overrides and inheritance of accent and density.
- [x] Verified [live system changes and persistence](theme.md#private-interaction-checks) with private Xvfb, a test portal, assistive focus, a fresh process and both densities.
- [x] Recorded [release costs and captures](theme.md#release-measurements). All nine idle intervals recorded zero presentations and zero intercepted heap calls. Gallery and isolated consumer checks passed.

## Completed · Accessibility bridge

**Goal** · A Linux screen reader can discover Plasma, understand and operate its controls and follow changes while the desktop remains idle between events. Use the opt-in Linux entry point with the ordinary Blood SDK.

- [x] Establish the [stock capability and private AT-SPI baseline](semantics.md#external-client). An external client read mixed state and field correction and received one assertive and two polite announcements.
- [x] Route an assistive action through the real input loop. The [external action trial](semantics.md#assistive-activation) verified a single activation and inert disabled, stale and background targets before XTest started.
- [x] Read [text, selection and caret changes](semantics.md#unicode-field-access) from the external client. Verified Unicode offsets, forward and reverse selection, replacement, focus transitions and removal in both themes.
- [x] Replace periodic GLib polling with [event-driven wakeups](semantics.md#idle-with-the-accessibility-bus). Measured idle poll returns, CPU, memory, heap calls and presentations with the bus connected and absent.
- [x] Check [window lifecycle, traversal and Orca speech](semantics.md#window-lifecycle-and-orca-speech). New reader connections matched the live tree, including modal and filtered states. Reparenting passed in the adapter test. Orca spoke the validation error once in each theme.
- [x] Verify the [optional Linux package](semantics.md#linux-package-verification) with unmodified Blood. Tested late and interrupted services, independent windows, private Wayland geometry, both Orca themes, idle and update costs, the standard release and isolated consumer compatibility.

## Milestone map

Each link opens the exact acceptance criteria in the audit. Verified counts include only **HAVE** rows. **Partial** means some behavior works. **Missing** means there is no reusable Plasma implementation yet. Counts describe coverage. Capabilities vary in effort, so these ratios cannot predict delivery dates.

<!-- map -->

| Phase | Milestones done | Verified | Partial | Missing |
|---|---:|---:|---:|---:|
| [1. Focus, theme and host contracts](PARITY.md#1-focus-theme-and-host-contracts) | 5/6 | 15/16 | 1 | 0 |
| [2. Layers, placement and feedback](PARITY.md#2-layers-placement-and-feedback) | 5/5 | 16/16 | 0 | 0 |
| [3. Visual and interaction building blocks](PARITY.md#3-visual-and-interaction-building-blocks) | 6/6 | 30/30 | 0 | 0 |
| [4. Editing and forms](PARITY.md#4-editing-and-forms) | 1/4 | 7/17 | 5 | 5 |
| [5. Collections and navigation](PARITY.md#5-collections-and-navigation) | 0/4 | 0/22 | 7 | 15 |
| [6. Composite workflows and desktop layout](PARITY.md#6-composite-workflows-and-desktop-layout) | 0/4 | 0/18 | 10 | 8 |
| [7. Content, media and communication](PARITY.md#7-content-media-and-communication) | 0/3 | 0/14 | 2 | 12 |
| [8. Specialized compositions](PARITY.md#8-specialized-compositions) | 0/4 | 0/20 | 1 | 19 |

| Milestone | Status | Verified | Next capability |
|---|---|---:|---|
| [1.1 Focus and keyboard](PARITY.md#11-focus-and-keyboard) | Complete | 3/3 | — |
| [1.2 Accessible controls and screen readers](PARITY.md#12-accessible-controls-and-screen-readers) | Complete | 2/2 | — |
| [1.3 Themes and density](PARITY.md#13-themes-and-density) | Complete | 3/3 | — |
| [1.4 Languages, text and motion](PARITY.md#14-languages-text-and-motion) | On hold | 3/4 | — |
| [1.5 Responsive layout and performance](PARITY.md#15-responsive-layout-and-performance) | Complete | 3/3 | — |
| [1.6 Versioned package](PARITY.md#16-versioned-package) | Complete | 1/1 | — |
| [2.1 Layer ownership and dismissal](PARITY.md#21-layer-ownership-and-dismissal) | Complete | 5/5 | — |
| [2.2 Anchored popups](PARITY.md#22-anchored-popups) | Complete | 3/3 | — |
| [2.3 Dialogs and confirmations](PARITY.md#23-dialogs-and-confirmations) | Complete | 2/2 | — |
| [2.4 Hover surfaces and side panels](PARITY.md#24-hover-surfaces-and-side-panels) | Complete | 4/4 | — |
| [2.5 Notifications](PARITY.md#25-notifications) | Complete | 2/2 | — |
| [3.1 Actions and toggles](PARITY.md#31-actions-and-toggles) | Complete | 4/4 | — |
| [3.2 Binary and exclusive choices](PARITY.md#32-binary-and-exclusive-choices) | Complete | 4/4 | — |
| [3.3 Icons and images](PARITY.md#33-icons-and-images) | Complete | 5/5 | — |
| [3.4 Labels, type and links](PARITY.md#34-labels-type-and-links) | Complete | 5/5 | — |
| [3.5 Content layout](PARITY.md#35-content-layout) | Complete | 7/7 | — |
| [3.6 Feedback and loading](PARITY.md#36-feedback-and-loading) | Complete | 5/5 | — |
| [4.1 Labeled inputs](PARITY.md#41-labeled-inputs) | Complete | 5/5 | — |
| [4.2 Specialized inputs and forms](PARITY.md#42-specialized-inputs-and-forms) | **In progress** | 2/4 | Input OTP |
| [4.3 Editing, IME and clipboard](PARITY.md#43-editing-ime-and-clipboard) | Planned | 0/5 | Text Selection |
| [4.4 Value pickers](PARITY.md#44-value-pickers) | Planned | 0/3 | Slider |
| [5.1 Scrolling and virtual lists](PARITY.md#51-scrolling-and-virtual-lists) | Planned | 0/6 | Scroll Area |
| [5.2 Collection interactions](PARITY.md#52-collection-interactions) | Planned | 0/5 | Drag and drop |
| [5.3 Menus](PARITY.md#53-menus) | Planned | 0/5 | Menu |
| [5.4 Navigation and wayfinding](PARITY.md#54-navigation-and-wayfinding) | Planned | 0/6 | Navigation Menu |
| [6.1 Search and selection](PARITY.md#61-search-and-selection) | Planned | 0/4 | Select |
| [6.2 Date entry and settings](PARITY.md#62-date-entry-and-settings) | Planned | 0/5 | Calendar |
| [6.3 Tables and trees](PARITY.md#63-tables-and-trees) | Planned | 0/3 | Table |
| [6.4 Desktop workspaces](PARITY.md#64-desktop-workspaces) | Planned | 0/6 | Resizable |
| [7.1 Charts and galleries](PARITY.md#71-charts-and-galleries) | Planned | 0/3 | Chart |
| [7.2 Editors and code](PARITY.md#72-editors-and-code) | Planned | 0/4 | Editor |
| [7.3 Messages and media](PARITY.md#73-messages-and-media) | Planned | 0/7 | Attachment |
| [8.1 Conversation workflows](PARITY.md#81-conversation-workflows) | Planned | 0/5 | Chain of Thought |
| [8.2 Context and prompts](PARITY.md#82-context-and-prompts) | Planned | 0/5 | File Tree |
| [8.3 Agent activity and sources](PARITY.md#83-agent-activity-and-sources) | Planned | 0/5 | Queue |
| [8.4 Tasks, tools and results](PARITY.md#84-tasks-tools-and-results) | Planned | 0/5 | Suggestion |

<!-- /map -->

## Keeping this current

Run `./scripts/check-parity` from the repository root for a quick readout. It checks the dashboard against the audit without building Blood.

1. Set the **Now** heading to the active capability from [the audit](PARITY.md). List the checks in execution order. Link the evidence on each completed check. Put a blocked capability under **On hold** with the reason and what would unblock it. If everything is complete or blocked, use `## Now · None`.
2. After each verified step, tick the check, add a dated activity entry with a proof link and name the next action. Record a regression by reopening its check and correcting the audit row. Keep the prior evidence in the history.
3. Update the audit row when its status changes. Run `./scripts/check-parity --update` and then `./scripts/check-parity`. The two generated sections and the audit headline come from the same rows. When a capability closes, replace its checklist with the next one and retain the completed work in Activity.
