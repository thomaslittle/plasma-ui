# Plasma for GPUI Kit

**In progress.** The Rust port was not rebuilt or retested for its first push on 2026-12-27. Results below come from earlier development runs.

Blood Plasma owns the design. Apply changes there first, then translate them into this port. Application themes do not define the reference.

This local workspace keeps the [Blood source](../plasma/) and [audit](../docs/PARITY.md) adjacent without adding Rust to Blood's build. The library is a normal path dependency. Its [gallery](gallery/src/main.rs) is a separate binary crate. Both use Haiwire's import name and version. The workspace root of the consuming app owns any GPUI patches.

```toml
[dependencies]
gpui = { package = "gpui-kit", version = "=1.0.0" }
plasma-ui = { path = "../plasma-ui/rust/plasma" }
```

After `gpui::init(cx)`, call `Plasma::default().install(cx)` for a standalone app. This switches the global Kit theme, retains the font family and projects Plasma's semantic and component colors. For an existing host, choose a matching mode and pass `|theme| ui.style_controls(theme)` to Kit's `Theme::update` after the host switches mode. This writes shared colors including background, foreground, borders, primary, inputs and buttons across windows. Review the overlap before enabling it in Haiwire. Individual builders can also use an existing Kit theme. Plasma does not install a new root, focus handler or text engine.

```rust
use plasma_ui::{Action, Plasma};
use gpui::prelude::*;

let ui = Plasma::default();
ui.row()
    .child(ui.label("Workspace"))
    .child(ui.button("save", "Save", Action::Primary, true)
        .tab_stop(false)
        .on_click(cx.listener(|this, _, _, cx| this.save(cx))))
```

This fragment assumes a host view with a save method and its own keyboard routing, like Haiwire. Otherwise leave tab stops enabled. Keep stable IDs and store InputState and SliderState entities on the view. The app applies requested switch and toggle changes and calls `cx.notify()`. Kit handles flex layout, shaping, font fallback, input, rendering and platform windows. The preferences example keeps its snapshot in memory. Sync demonstrates a disabled action.

## Browse the Rust gallery

Run `./run-gallery` from this directory. It waits for the shared heavy lock, then starts the native GPUI Kit gallery. Close the gallery to release the lock. The sidebar filters by page name. The top controls change mode and density. Appearance changes the accent.

Each page displays its live example and the Rust method from the [gallery sources](gallery/src), including the [selection and scrolling examples](gallery/src/batch.rs). Copy code copies the method, which uses the state and imports in [main.rs](gallery/src/main.rs). It is a view method, not a standalone program. The gallery covers the current Rust builders. Blood-only components are still tracked in [the audit](PARITY.md).

The original workspace settings demo is available separately with `flock "$HOME/.cache/blood-heavy.lock" cargo run --locked --offline --example preferences`.

## Verification

Run from this directory. Use a private display for UI automation and close the window after testing.

```sh
python3 sync.py --check
python3 check_parity.py
cargo fmt --all --check
flock "$HOME/.cache/blood-heavy.lock" cargo test --locked --offline --workspace
flock "$HOME/.cache/blood-heavy.lock" cargo run --locked --offline -p plasma-gallery
```

Run `python3 sync.py` after Blood changes, then inspect the generated diff. The extractor supports the current literal palettes, accent arrays, numeric interaction defaults, spacing, radii, typography and density formulas. Review schema changes manually. Elevation, disabled ink overrides and custom themes remain open. Consumers compile the checked-in Rust snapshot without Python or Blood. The [Rust audit](PARITY.md) shares milestone IDs and capability names with Blood. Compare each component's states, API and captures against the corresponding Blood contract when either side changes. Source inventory, supported tokens and the first paired control scenes have automatic checks.

### Activity · 2026-12-27

**Measured** in local Linux development builds on Rust 1.100.1. The locked offline workspace build and both library tests passed. Tests cover density and accent ink contrast across all five accents in three modes. The Blood working tree was copied into a disposable workspace to avoid touching the active checkout. Offline package verification, check, plasma and gallery lint and all 110 gallery tests passed.

**Measured** for the original preferences example with private 720 × 560 Xvfb windows, Mesa software Vulkan selected, one final run per dependency configuration. Compared the locked Kit build with a temporary Cargo patch configuration derived from Haiwire's gpui-window manifest. Both used the same gallery source. The three corresponding PNG files were byte-identical. No real Haiwire window was exercised.

1. Click the name field, press End and type 2. Check the [dark focus ring](screenshots/dark.png).
2. Pin the workspace, move volume from 65% to 23%, click Snapshot, enable compact rows and choose Light. Check the [compact summary](screenshots/light.png).
3. Choose Contrast and turn off notifications. Check the [disabled slider](screenshots/contrast.png). The snapshot retains the previous values.

The smoke run demonstrates visible state changes. It does not certify disabled event suppression, reader delivery, Tab order, resize, composition or performance. The private portal and accessibility bus were unavailable. No release size, idle CPU, allocation or memory comparison was made.

**Measured pace** over one turn was 14 new partial rows and zero completions. **Inferred** at that rate the remaining 139 untouched rows would take another 10 turns to start, with no finite completion date. Application integration estimates are deferred until the framework is ready.

### Blood synchronization · 2026-12-27

The [source inventory](blood-sources.json) records the initial files seen, including controls that have no Rust implementation yet. It tracks additions, removals and edits to top-level `plasma/*.blood` files, including comments. The [parity tracker](PARITY.md) records implementation status separately. The scripts run on demand. There is no background process or extra design approval.

1. Run `python3 sync.py --check` for the pending list. Use `python3 sync.py --preview` to regenerate the supported values while keeping pending changes visible.
2. Translate changes to component logic or unsupported values by hand. Update matching tests and examples. Check `python3 -m unittest test_sync` and run the Rust tests above.
3. Run `./visual/check --preview`. Examine the comparison images and any failed checks. For unrelated components add a matching fixture before claiming visual equivalence.
4. After conversion and verification, record only the files covered, for example `python3 sync.py --record-reviewed toggle.blood`. The command reports any remaining files and exits nonzero until all are reviewed. Run `./visual/check` for the strict check.

The [comparison runner](visual/check) uses Blood's temporary Linux staging because wgpu-native must link against the local SDK. It builds the [Blood reference](visual/sample/main.blood) and [Rust example](gallery/examples/parity.rs) under the shared lock. It needs Xvfb, X11 and Xtst, Fontconfig, ImageMagick import and Python with Pillow. The test matches the host's sans-serif medium face. Each app gets a private display and home. The output folder is printed on startup.

The initial button and toggle comparison used fixed 104 px control widths. Click disabled, Pin and then Theme twice. Compare all straight edges, background and fill pixels and the middle of the selected stripe exactly. Require visible label bounds within one pixel per edge. Exclude glyph pixels and corner antialiasing from exact equality and report all differing pixels separately. The test does not establish intrinsic width, text content equality, hover, focus, keyboard, accessibility, other fonts or scale factors. A change to Blood dimensions may require updating both fixtures and test regions.

**Measured** on Linux in one final Xvfb run with two 472 × 160 clients, 1× scale, Mesa software Vulkan selected, regular and compact rows together. Blood is left in each pair. [Dark](screenshots/parity/dark.png) and [disabled click](screenshots/parity/disabled.png) each differed in 4,350 of 75,520 pixels. [Pin](screenshots/parity/pin.png) differed in 4,350, [light](screenshots/parity/light.png) in 4,330 and [contrast](screenshots/parity/contrast.png) in 4,294. All exact regions and label bounds passed. Dark differences fell from 4,948 to 4,350 after a Linux label baseline adjustment with the same fixture and client capture. Text rasterization and curved edges remain open. No application was changed.

### Switch rows and keyboard activation

**Measured 2026-12-27** · One Linux run of `./visual/check` produced 20 paired states, two 472 × 334 private Xvfb windows at 1× with Mesa software Vulkan selected. The fixtures use the same font family resolved from Fontconfig. Blood is on the left, Rust on the right.

- [Dark](screenshots/rows/dark.png) and [light](screenshots/rows/light.png) show the five button variants, two controlled toggles and four switch rows. The regular and compact rows cover enabled and disabled, on and off, with and without detail. The runner clicks the label, detail, thumb and disabled targets.
- [Tab](screenshots/rows/forward.png) skips the disabled row, [Space](screenshots/rows/space.png) enables Sound and Shift-Tab returns to Notifications. [Enter](screenshots/rows/enter.png) toggles it off. The switch retains keyboard focus after each activation.
- A click on Quiet followed by Tab skips Disabled and reaches [Delete](screenshots/rows/delete-focus.png). Enter changes the linked toggle state. Two more Tabs reach [Pin](screenshots/rows/pin-focus.png), where Space changes it again. Delete is a test label with no destructive action.

All state assertions and exact surface, focus edge and rail interior checks passed. Text bounds must agree within one pixel per edge. The test excludes glyphs and curved outlines from exact equality. The unmasked dark capture differed at 8,666 of 157,648 pixels, and the Space capture at 8,606. These larger scenes supersede the earlier comparison for current behavior. Their pixel totals are not comparable to the original 472 × 160 fixture. A separate gallery smoke run exercised both live switch rows in the application example.

The public `Plasma::switch_row(id, label, detail, checked, enabled, on_change)` uses a Kit Base switch. Pass an empty detail for a single line. The callback receives the requested boolean by reference, the window and the app. Set the application state and notify the view. The sync script extracts rail and thumb dimensions and inset from Blood. On this Linux host Blood's single-line compact row measures 26 px despite a 24 px density minimum. Rust currently applies the observed floor to this control. Retest that assumption with other fonts, scales and hosts.

**API change** · `button` and `toggle` now return `gpui::base::Button`. The higher-level Kit button prevents pointer focus. Base preserves the Blood click-to-Tab order and lets Plasma style focus directly. The common builder calls `.on_click()`, `.tab_stop()`, `.track_focus()` and sizing remain available. Callers with explicit component Button types or component-specific variant methods need to adapt. The standalone Kit `switch` is unchanged.

### In-place focus recovery

**Measured 2026-12-27** · Milestone 1.1 Focus management advanced from missing to partial. Rust moved from 0 complete, 15 partial, 138 missing to 0 complete, 16 partial, 137 missing. This covers mutations within one active group. Nested scopes, stale owner tokens and dialog return paths remain open.

The [Rust policy](plasma/src/focus.rs) follows [Blood FocusScopes.repair](../plasma/scopes.blood). Use stable, unique identities in rendered order. Keep disabled rows in the list and omit removed ones. Give a replacement its own identity even when displayed at the same position. The pure `recovery` function returns `Keep`, `Focus(id)` or `Clear`.

For GPUI, keep one focus handle per control for its lifetime. Pass it to `.track_focus()`. Take a snapshot of `FocusTarget<&FocusHandle>` values before the mutation, update the model, then take the second snapshot. Call `repair_focus(&before, &after, window, cx)` in the same active region's event handler before `cx.notify()`. It reads window focus, leaves unrelated focus alone and issues at most one focus or blur operation. The [Rust fixture](gallery/examples/recovery.rs) retains separate handles for Archive and Review. The [Blood fixture](visual/recovery/main.blood) uses the public Plasma repair operation directly.

A surviving enabled identity stays focused through reordering. A disabled target starts the search from its current position. A removed one gives its former position to a successor or replacement. Search forward first, then backward. Clear focus when there is no enabled target in the group. Controls outside that group participate in ordinary Tab traversal only.

#### Private keyboard checks

Run `./visual/check-recovery` for this fixture or `./visual/check` for all paired suites and the interactive gallery. Use `--preview` while unrelated source changes are pending. The [driver](visual/recovery_check.py) uses the same XTest events in both private windows. Blood appears on the left and Rust on the right.

| Input | Observed result |
|---|---|
| Click [Reset](screenshots/recovery/reset.png), Tab twice | [Inbox](screenshots/recovery/inbox.png) then [Projects](screenshots/recovery/projects.png) receives focus. |
| Enter | Projects stays visible but disabled. Focus moves to [Archive](screenshots/recovery/disabled.png). |
| Shift-Tab, Tab | Focus skips Projects in both directions, reaching [Inbox](screenshots/recovery/reverse.png) then [Archive](screenshots/recovery/forward.png). |
| Space, Enter | [Review replaces Archive](screenshots/recovery/replaced.png) in place. Removing Review transfers focus to [Later](screenshots/recovery/successor.png) in the same slot. |
| Space | Removing Later searches backward past Projects and reaches [Inbox](screenshots/recovery/predecessor.png). |
| Enter, Space | Removing Inbox [clears focus](screenshots/recovery/empty.png). Only the disabled Projects row remains in the group. [Space leaves the scene unchanged](screenshots/recovery/idle.png). |
| Tab, Enter, Tab | Tab reaches [Reset](screenshots/recovery/outside.png) outside the group. [Reset restores the list](screenshots/recovery/restored.png) and keeps focus until Tab returns to [Inbox](screenshots/recovery/again.png). |

**Measured** in two successful paired dark regular-density runs at 472 × 334 per client, private Linux Xvfb, 1×, software Vulkan selected. An intervening run captured an empty first frame. The driver now waits for painted content before input. All 14 comparison PNGs were byte-identical across the two successful runs. The 14 pairs passed exact focus position, row presence, flat color and straight border checks. The driver checks distinct rendered labels in the replacement slot, subsequent activation and label bounds within one pixel. It does not read text from screenshots. The disabled state differed at 4,826 of 157,648 pixels and the replacement state at 4,793. Glyph rasterization and corner antialiasing remain outside the exact comparison.

Five Rust policy tests include reordering, replacement with a disabled control, removal past the end, an entirely empty list and unrelated focus. The native run covers an all-disabled group. Accessibility-tree updates, screen-reader output, performance, additional themes and densities, scaling and other platforms remain unverified for this path. The fixture allocates snapshots on activation. No allocation, idle CPU, memory or release-size claims are made.

**Hold** · Recheck the strict combined command after the newly detected Blood scheduling source has been reviewed and ported in its own mission. The source inventory remains unchanged.

## Native gallery and Blood glyphs

Run `./visual/check-gallery` to drive the native application in a private Xvfb display. It writes the actual window captures to [screenshots/gallery](screenshots/gallery). The example methods use local state and simulated data. The device picker implements Blood's inline previous and next variant. Search, discovery and the searchable popup are separate features. The confirmation example uses GPUI Kit's window dialog stack with Plasma buttons. Escape cancels. Enter follows the focused action. It opens no devices.

[Icons](plasma/src/icons.rs) translates the original [gallery geometry](../examples/gallery/icons.blood) into embedded SVG masks. Use `ui.icon(Icon::Keyboard, ui.palette().muted)` in a named parent control. Override the default 16 px with GPUI's `.size(px(...))`. The source inventory also checks the Blood gallery drawing file. When it changes, translate the paths and compare the new masks before running `python3 sync.py --record-reviewed ../examples/gallery/icons.blood`. Token regeneration alone cannot translate arbitrary canvas code.

Run `./visual/check-glyphs` for [dark](screenshots/glyphs/dark.png) and [light](screenshots/glyphs/light.png) comparisons. It stages the actual Blood gallery icon functions, changing only their namespace in a temporary directory. Blood is left and Rust right. The checks compare each icon's grayscale coverage difference divided by the sum of both ink masks. A value above 0.20 fails. This threshold permits edge antialiasing and does not prove identical paths. The test also checks the status dot, notice stripe interiors, a vertical strip spanning all notice fills and gaps, and title and body bounds within one pixel. Screen reader output, GPU performance and native text rasterization parity remain unverified.

**Measured on 2026-12-27.** One combined Linux debug run passed 19 library tests and one gallery source test. A private 1060 × 800 Xvfb window visited 15 pages and exercised button count, mixed checkbox activation by pointer and Space, segmented selection and Left wrap, a required field, status, picker, Escape and Tab then Enter in a confirmation, activity advance and light mode. See the [checkbox](screenshots/gallery/checkbox.png), [wrapped segment](screenshots/gallery/wrapped.png), [confirmation](screenshots/gallery/dialog.png) and [chart](screenshots/gallery/activity.png). Screenshot assertions check changes in specific regions. The detailed states were also visually inspected.

The paired 472 × 334 scenes covered 16 glyphs in two modes. Maximum normalized ink difference was 0.098 in dark and 0.155 in light. Other new pages have Rust-only smoke coverage. Keep segment focus handles in the host and focus the picked handle on selection. The activity example uses Blood's simulated keyboard and pointer history. The chart accepts English unit text and renders the last 40 samples.

## Window roots and focus layers

Give each window a `RootView<T>` and a stable table of application IDs mapped to GPUI focus handles. Use `new` with a nonzero root key. The lifetime is generated independently of the key. Capture `current()` while building a layer and validate the captured owner when handling its events. The [root](plasma/src/root.rs) keeps the ordered return addresses for nested surfaces. The gallery's [layer example](gallery/src/layers.rs) applies returned focus requests and wraps its content in `render`. GPUI Kit still owns the platform root, traversal and rendering.

- `enter` requires a live opener and at least one enabled child. It returns the initial target. A duplicate key or stale owner has no effect.
- `leave` acts on the top layer. `unmount` removes an ancestor and all descendants, with one return request. `repair` shares the in-place recovery policy. Apply `Recovery::Clear` with `window.blur(cx)`.
- `notify` returns a deduplicated live-region request for the host. Native announcements require a host bridge. `close` clears the stack and history without issuing a focus command.
- `focus_dialog` supplies a viewport barrier and Kit focus trap with a Close action. The caller renders it in the top plane and handles Escape and Close through the same owner. The previous confirmation example still uses Kit's dialog stack independently.

Run `./visual/check-layers` to compare the [Blood fixture](visual/layers/main.blood) with the gallery's `--root-fixture` mode. It builds in temporary Linux staging and uses two private Xvfb displays in sequence. Dismiss and reopen after the covered pointer click so the keyboard cycle starts with a new entry request. A blocked click can clear the focus cue in Blood.

## Layout, text and selection

The adaptive example measures the available logical width after window chrome and padding. `Container::edge` aligns interior physical edges while leaving the outside edges intact. The [roving example](gallery/src/keyboard.rs) keeps a remembered tab stop independent of committed selection. Native Tab order supplies the adjacent stops. The [text example](gallery/src/typography.rs) reports natural single-line metrics from the window's own GPUI text system. GPUI clamps the visible label and the accessibility label retains the original string.

The [search selector](plasma/src/search.rs) owns one editor and persistent option handles for a fixed inventory. Subscribe to editor changes to call `refilter`. Forward requests to `apply` and only commit a returned index. Duplicate names keep distinct source indices. Four rows are visible at once. Wheel paging, live inventory replacement, IME-specific behavior, and assistive popup linkage are open.

**Measured 2026-12-27.** The combined offline debug build passed 32 library tests, one gallery source test and four Python synchronization tests. The private gallery sequence visited 20 pages. It resized the adaptive example from a 1058-pixel capture to 680 and back, moved past a disabled key target, activated Mouse with Space, switched line counts and picked Office mouse after filtering. The requested client size was 1060 × 800. The Xvfb capture returned 1058 × 800 at full width. The text demo uses Symbola when installed, which displays the rocket but renders the joined developer emoji as two symbols on this machine.

The private layer fixture passed 12 states per theme at 472 × 334 per client. [Dark traversal](screenshots/layers/dark-details.png) and [light nested dialog](screenshots/layers/light-nested.png) show Blood on the left. The checks tolerate two pixels at panel edges and one channel step at the background sample. Focus checks cover traversal, the nested single control, and return to the original opener. The backdrop converts Blood's linear-light opacity for the background. One GPUI sRGB overlay cannot reproduce the exact blend over all covered control colors. Differences remain in dark controls under the scrim, pointer-open focus cues, text rasterization and rounding. Other new examples only have Rust gallery coverage. No release benchmarks, native speech tests or external application runs were made.

**Inferred pace** from this single batch of eight newly partial rows is 16 more batches to address 121 missing rows at the same rate, rounded up. No row reached complete. This rate does not establish a path to full parity.

## Composition and native evidence

Run `./run-gallery` and filter by Slot, Portal, Dropdown or Scheduling. The Rust panel shows each example's implementation. The portal and dropdown share the same trigger, placement and return logic. Their source includes that shared code.

* [Slot](plasma/src/slot.rs) validates a closed subtree against the host's window, scope, depth and identity snapshot. Child presses take precedence over fallbacks. Use map_click for explicit composition. In a GPUI builder, compose_press resolves one message before attaching it directly to the child. It never inserts a wrapper tab stop. The host still owns control eligibility and editing.
* [Portal](plasma/src/popup.rs) remembers the scope at open time. Declare the origin in the base stack first. Supply the current declared IDs and a unique destination ID. A stale owner, missing source or duplicate destination rejects the render. The body positions itself relative to the host. The paired Reset action shows detached content. Batch 4 adds the managed trap path and separate Escape and Close requests.
* [Placement](plasma/src/placement.rs) accepts logical coordinates, four preferred sides, start/center/end alignment, direction, gap and inset. It flips toward available space, shifts the cross axis and clamps oversize requests. Popup transfers focus to a supplied child and restores its opener on close. The gallery handles outside press, Escape and Tab. Arrow keys wrap vertically over enabled menu items. Home and End choose the ends. Enter commits. Help exposes its description on hover and focus. Escape dismisses it. Timing, nested menus, checks and typeahead remain open.
* [Scheduling](plasma/src/schedule.rs) uses absolute monotonic nanoseconds. Replace or cancel intervals explicitly. Polling coalesces missed ticks while preserving phase. Start arms a 10 ms interval in the gallery. Advancing 5 ms then 30 ms delivers one tick with the next due at 40 ms. WindowSchedule keeps visual invalidations separate from service work while hidden. GPUI retains its own event loop.
* [Icon](plasma/src/icons.rs) uses the 16 Blood glyphs at 16 logical pixels. Use GPUI size to scale the SVG and pass a palette color for tint. The plain mask is decorative next to text. Supply localized meaning to named_icon for an independent image. Neither variant handles input. Actions belong to a labeled parent button.
* [Separator](plasma/src/popup.rs) uses the Blood seam and border tokens. The existing separator is decorative and horizontal. Use rule with an axis and a meaningful flag for vertical rules and semantic boundaries. Vertical rules need a parent height. Only semantic rules expose an oriented AccessKit Splitter. They are static, with no range, pointer action, keyboard handler or focus stop.

Blood supplies the Slot, scheduling and Portal contracts. Until matching Blood surfaces ship, popup, menu and tooltip geometry combines existing Plasma tokens with GPUI behavior. Keep those rows open for paired comparisons. Review the source inventory separately from the parity score.

### Batch 3 graduation checks

The dedicated native example in [audit.rs](gallery/examples/audit.rs) uses a counting allocator only in that binary. Run `visual/check-audit` on Linux with Xvfb, AccessKit and the AT-SPI services. The [driver](visual/audit.py) uses an isolated session with automatic desktop service activation disabled. It checks the actual GPUI scene snapshot and button traversal. Run `visual/check-glyphs` for the paired Blood and Rust fixture, then `visual/check-gallery` for the interactive pages.

**Measured 2026-12-27** · The debug audit under private Xvfb showed exactly two actionable buttons, one named image and two oriented separators with no actions. The other four SVGs and decorative rules had no accessible nodes. Tab reached Density from Theme. Space changed density and Shift+Tab returned to Theme. The test checked four icon sizes (12, 16, 24 and 32 logical pixels), one-pixel rules and all six mode/density combinations. [Scene and counts](screenshots/audit/measurements.txt) · [Dark](screenshots/audit/dark.png) · [Compact contrast](screenshots/audit/compact-contrast.png)

**Measured** · Across 20 renders, the 19 after warmup each counted 33 allocation calls during construction of four scaled icons, four vertical rules and one named icon including row insertion, and one call constructing the horizontal semantic rule. The counter is process-wide between two reads. It excludes subsequent layout and GPU paint and does not isolate the cost of one icon. During one two-second idle sample the process used 0.03 CPU seconds and the example rendered zero times. This is a baseline for this scene. Release performance, GPU memory, speech output and portability remain unverified.

**Measured** · The paired 472 × 334 Blood and GPUI fixture maps the slotted Theme press, polls the controlled interval and mounts a detached Reset action. Tab traverses past the decorative glyphs to Reset. Enter and direct pointer activation restore dark mode. The maximum normalized ink differences across 16 glyphs were 0.098 dark and 0.155 light against a 0.20 limit. Notice text bounds stayed within one pixel. Text rasterization still differs. [Dark pair](screenshots/glyphs/dark.png) · [Light pair](screenshots/glyphs/light.png) · [Focused Reset](screenshots/glyphs/focus-reset.png)

**Inferred** · Ten newly covered rows per batch would require another 12 batches to start all 111 remaining missing rows. At three completions per batch, 150 unfinished rows would take 50 more batches. These estimates overlap. This one batch does not establish a reliable delivery schedule.

## Batch 4 — dismissal and selection

**2026-12-27.** Filter the live gallery for Radio group, Scrollable list or Anchored select. Each page includes the Rust example. The sidebar also scrolls. The examples use application-owned values and GPUI focus handles.

* [Dismissal](plasma/src/dismissal.rs) translates Blood's layer policy. A base surface needs a fresh nonzero instance per open. A managed dialog takes its lifetime from RootView. Pass through unrelated events. Consume an outside press and validate it again on release. More than four logical points of movement permanently cancels that press. Include owned branches in the geometry. Cancel on resize or lost capture. A request can be rejected by the owner. Recheck its lifetime and policy before closing.
* [Portal](plasma/src/popup.rs) appends detached content after the declared origin. For managed content, trap checks the current owner and destination before constructing the dialog. Use [dialog_actions](plasma/src/layer.rs) to distinguish Escape from explicit Close and revalidate the request. The host supplies current IDs and child layout. The modal example combines these APIs in [layers.rs](gallery/src/layers.rs). The detached Reset action is last in the example's Tab order. [Dark nested dialog](screenshots/layers/dark-nested.png) · [Light nested dialog](screenshots/layers/light-nested.png)
* [Toggle](plasma/src/lib.rs) is a controlled Button. Keep the short visible label stable and pass an expanded accessibility_label for a repeated control. The pressed state uses the selected fill, accent text and bottom marker. The disabled variant retains its state, removes activation and leaves Tab order. Pointer, Enter and Space go through the same handler. [Dark Pin](screenshots/glyphs/dark-pin.png) · [Light Pin](screenshots/glyphs/light-pin.png)
* [Choices](plasma/src/choices.rs) use unique stable IDs and one retained handle per item. Radio uses Blood's segment palette with RadioGroup and RadioButton semantics. Scrollable list uses a tracked vertical viewport and ListBox semantics. Both use one tab stop and skip disabled rows. Home and End reach the ends. Radios accept both arrow axes. For a popup use select_on_focus=false so arrows can explore without committing. Escape cancels and Enter selects. Empty lists take an application-supplied string. These examples do not establish a new Blood visual specification.

Run `visual/check-audit`, `visual/check-glyphs`, `visual/check-layers` and `visual/check-gallery` for isolated checks. The measuring binary counts construction only. The AT-SPI test session activates GPUI's scene tree, without a screen reader. The host bridge and speech output remain separate checks.

**Measured** · In the 472 × 334 paired test the default accent and pressed fill matched at the sampled locations in both renderers. The contrast ratios were 6.46:1 in dark and 5.20:1 in light. The Pin indicator occupied the same two pixel rows. The icon and notice tolerances from batch 3 still apply. The modal fixture checked 12 states in each of two modes, including dismissal, blocked input, nested entry, wrapping and return.

**Measured** · The instrumented GPUI example produced 45 renders. After warmup the two-toggle row recorded 11 or 14 allocation calls per construction, the three-option radio group 24 and the detached Reset surface 5. A single two-second idle sample recorded zero redraws and 0.02 CPU seconds. These process-wide deltas cover the example's construction spans, excluding later layout and painting. The debug scene walk followed ordered child links from the Window node, ending at Reset. Pin device retained the same name in both states. Locked and Unavailable had no Click action. [Native measurements and roles](screenshots/audit/batch4.txt)

**Measured** · The 24 existing pages and three filtered pages ran in the local gallery. [Radio group](screenshots/gallery/radio-next.png) · [Scrolled list](screenshots/gallery/list-end.png) · [Select before commit](screenshots/gallery/select-move.png). The scripted release check keeps the panel open after a drag that returns to the starting point, then dismisses on a separate outside click. The anchored selector preserves the committed value on Escape and accepts the highlighted value on Enter. The two-state button and Portal have direct Blood comparisons. The new selection surfaces remain partial while Blood lacks a matching standalone implementation. Slot still needs native editing and stale-target coverage.

**Inferred** · At the observed rate of four newly covered and two completed entries per batch, reaching the remaining 107 missing entries takes 27 batches and completing the remaining 148 unfinished entries takes 74 batches. These projections overlap and assume uniform effort. They provide no reliable completion date.

## Batch 5 — Selection and scrolling

The gallery now has 29 pages with live examples and source. Filter for Toggle group or Virtual list to find the two new examples. Start with Slot and Popovers to inspect ownership. The slotted field keeps editing keys. F2 checks a binding to the field entity and owning scope. Replace editor invalidates it until Rebind. Keep open vetoes outside release and Escape while Close remains available. [Native exercise](visual/ownership.py). Focus-outside and capture loss remain open.

### Controls

* [Checkbox](plasma/src/checkbox.rs) takes a stable ID, label, CheckState and enabled flag. The host chooses the next state in on_click, including how Mixed resolves. Click anywhere on the label or use Space when focused. Disabled controls retain the mark and skip focus and activation. The fixture ties the wrapped and first rows to the same boolean to make second-line activation observable.
* [Toggle Group](plasma/src/choices.rs) takes a name, stable choices with retained focus handles, ToggleState, axis and item width. Apply ToggleEvent to the host state. Required keeps one selection, Optional lets the user clear it, and Multiple toggles each item independently. Call set_mode when changing policy. One item participates in Tab order. Arrows along the group move focus past disabled choices without pressing. Use Space or click to press. [Vertical example](screenshots/gallery/vertical-next.png).
* List and Select use section starts and per-owner Typeahead state. Prefixes reset after 700 ms. Repeating a single letter cycles enabled matches. In Select, Enter commits and Escape cancels. [Microphone match](screenshots/gallery/typed.png).
* [Virtual list](plasma/src/scrolling.rs) uses fixed-height rows, a retained UniformListScrollHandle and a host-selected index. Click or use arrows, Page Up, Page Down, Home and End. The [gallery](gallery/src/batch.rs) supplies 10,000 labels on demand, a vertical Kit scrollbar and scroll fades. Horizontal behavior, dynamic rows and recycling cost remain open.

### Evidence

Run `visual/check-controls` to compile both fixtures and capture private Xvfb windows. Run `visual/check-gallery` for live demos. Paired controls show Blood at left and Rust at right. [Dark](screenshots/checks/dark.png) · [Light](screenshots/checks/light.png) · [Contrast](screenshots/checks/contrast.png) · [Compact dark](screenshots/checks/compact-dark.png) · [Compact light](screenshots/checks/compact-light.png) · [Compact contrast](screenshots/checks/compact-contrast.png).

**Measured 2026-12-27** · Across eight paired states including six theme and density combinations, sampled fills and wrapped text bounds matched. The center checkmark sample differed by up to 13 of 255 per channel. The test allows 16 for antialiasing. Text pixels differ. The [private scene and allocation trace](screenshots/checks/measurements.txt) records checkbox names and states, a named group with pressed buttons, and absence of disabled activation. This does not certify screen reader output.

**Measured** · One debug run produced 41 renders. After the first frame the four checkbox builders together used 32 or 42 allocation calls and the three-item horizontal group used 27 or 30. A single two-second idle window used 0.01 CPU seconds with zero redraws. These counts exclude layout and paint. Release performance, memory and a comparative Blood benchmark remain open.

**Inferred** · With three new partial rows and two graduations per batch, reaching all 104 missing rows takes about 35 more batches. Finishing all 146 incomplete rows takes 73 at this rate. These projections overlap. The sample is one batch and effort varies by component.

**Hold** · The source review gate detected changed Blood root and scope files and the new stack module during this batch. Keep the review pending until the Rust root can suspend peer panels behind a modal, reject outdated layer requests, dismiss only the top owner and replace a dialog without an intermediate focus return. Recheck the translated behavior in paired fixtures before recording review.

**Measured** · 63 Rust tests passed including the gallery source check, along with four synchronization tests. Private navigation covered 24 sidebar pages and five filtered pages. The scrolling test sampled the thumb position at Home and End and the bottom fade after Page Down and End. The native ownership, composition and scene regression checks passed. The ordinary source gate remains open as documented above.

## Batch 6 — Overlay ownership and split actions

Use the **Focus trap** page for the stack and **Split action** for the two-button device picker. Both show the live implementation and source. The gallery has 30 pages.

### Stack contract

Keep one [RootView](plasma/src/root.rs) per window. [The stack](plasma/src/root/stack.rs) translates Blood's root, scopes and stack files. Each Rust root receives a separate lifetime even if a window key is reused. Separate monotonic counters distinguish peers and dialogs as of batch 7. GPUI uses the scoped dialog key for the modal hit target.

1. Call `show_overlay` on the base with the opener, enabled focus order and an OverlayPolicy. Retain the returned Layer and focus the returned child. Outside release and Escape default to enabled. Focus departure is opt-in. Explicit Close remains available.
2. Paint `overlay_at` entries in ascending order up to `overlay_count`. A dialog suspends all peers. Only `top_layer` can dismiss. When an origin disappears call `forget_overlay` with the original token, even while covered.
3. Call `enter` to nest a dialog. Use `replace_dialog` to swap the top dialog while preserving its original return slot. Both return the new focus target. A failed transition leaves the previous stack intact. Old callbacks cannot close a replacement, including one with the same key.
4. Submit the captured token and reason to `dismiss_layer` with the surviving parent order. None means rejection. Apply the returned Recovery to the host. FocusOutside keeps the destination chosen by the user. Other dismissals prefer the opener, fall back to its surviving neighbor and clear focus when none survives.
5. Close the root on window teardown. A stale token from a closed root cannot act on the next lifetime.

In the [gallery example](gallery/src/layers.rs), Show panel exposes a nonmodal Close panel action. Open dialog hides the peer. Details nests another scope. Replace changes the top scope. Escape returns one level, so only the nested case returns to Details. The paired fixture deliberately keeps the peer small to make occlusion and restoration easy to see.

[Dark parent](screenshots/layers/dark-details.png) · [Light replacement](screenshots/layers/light-replacement.png) · [Peer restored](screenshots/layers/dark-resumed.png). Blood appears at left. Rust appears at right. The two renderers differ in text antialiasing and compositing over colored controls.

### Gallery interactions

* [Dropdown button](plasma/src/popup.rs) has two keyboard stops. Pass a primary action and a separate menu opener with a retained focus handle. Choosing a device changes the pending value. Apply commits it. Type a prefix to move through enabled menu entries. Escape cancels and restores the menu trigger.
* [Popover](gallery/src/batch.rs) listens for committed GPUI focus departure. Tab can leave without a focus jump back to the trigger. An empty focus path alone does not request dismissal.
* Virtual list uses the Short list toggle to shrink 10,000 rows to three, clamp selection and reveal its new position. The host owns both data and selection. The renderer receives only the visible range and any GPUI measurement rows.

Use `visual/check-layers` for the paired stack and `visual/check-stack` for private scene and construction measurements. The scene-audit feature installs a counting allocator in the gallery binary only. Normal builds omit the instrumentation. Construction counts exclude layout, renderer work and callbacks deferred to paint.

### Batch 6 verification

**Measured 2026-12-27** · Private Linux Xvfb, debug GPUI Kit, one gallery process per run. The [stack audit](screenshots/layers/stack.txt) exercised dark, light and contrast in both densities. The active scene reported a Details dialog and an actionable Close. The suspended peer and previous dialog actions were absent. The background group is marked hidden in AccessKit. GPUI's debug dump still lists its descendants and does not expose that flag. Real screen-reader exclusion and speech remain unverified.

* The stack fixture built a parent for 44 allocation calls and a nested dialog for 35 after warmup. The counts include the base fixture. One dark, regular-density idle sample used 0.02 CPU seconds and zero redraws over two seconds.
* [Slot](plasma/src/slot.rs) preserves native text editing. The host can explicitly combine the child action or keep its original action. Disabled controls reject composition. F2 exercises a field shortcut. Replacement invalidates it until Rebind. A live editor entity was tested against separate same-key roots, removal of an ancestor and reopening the same keys. This checks lifetime separation within one process. Moving input between two simultaneous OS windows remains untested.
* The [component audit](screenshots/components/scene.txt) saw the named Source text field with its Keyboard value, an actionable Add two and both separators. Pointer and Space each added two. Disabled presses left the total unchanged. The slot fixture used 31 or 33 allocations during construction after warmup.
* [Virtual List](plasma/src/scrolling.rs) supports fixed-height rows. For simple labels call virtual_list. For custom contents call virtual_rows and return a stable key, accessible name and child element. Pass a retained UniformListScrollHandle and use scroll_to_item for external reveal. Arrow, page and boundary keys update the index through the host. Data replacement and selection clamping belong to the host. The [six-mode run](visual/component_audit.py) saw six visible options ending at selected position 10,000 of 10,000, with at most eight label requests between renders. Construction used 21 or 23 allocations. The last row remained visible after shrinking to three records.
* Each component had one two-second dark idle sample after a two-second settling period. Both recorded 0.03 CPU seconds and zero redraws during the idle interval. The list recorded one settling redraw after scrolling. These observations do not establish release performance.

**Inferred** · With two newly covered and three completed rows this batch, covering 102 missing rows takes about 51 more batches and finishing 143 incomplete rows takes about 48 at those separate rates. Both conditions must hold. At this coverage rate full completion needs at least 51 batches, even if the graduation rate holds. This one-batch extrapolation omits differences in complexity and dependent work.

**Measured** · 66 Rust tests, four synchronization tests, formatting, the 153-row tracker and the full visual preview suite passed. The paired stack covered 17 states in each of two themes. Gallery coverage included 24 sidebar pages and six filtered pages. The test driver used private Xvfb windows. The Rust examples for split actions and virtual rows have no corresponding Blood controls yet. Those screenshots document Rust behavior only.

**Hold** · The batch 5 source review hold is resolved for root.blood, scopes.blood and stack.blood. The new placement.blood was added while this batch was running. The strict source gate stays open pending conversion of its logical edges, viewport insets, scale, anchor lifecycle and collision results and paired validation.

## Batch 7 — Placement and menus

Filter the gallery for **Placement**, **Context menu** or **Menubar**. The live source for each page includes its event handling and app-owned state. The gallery has 33 pages.

### Placement

[PlacementSpec](plasma/src/placement.rs) translates Blood's geometry in logical pixels. Supply a committed anchor and viewport in the same coordinate space, the desired size, host scale, gap and per-edge insets. Start and End mirror with RTL. Above and Below stay physical. The preferred edge wins ties. The cross-axis coordinate snaps to the host pixel grid inside the safe area. Flipped, shifted and shrunk report separate changes.

Use `spec.at(origin, viewport, size)` when an origin can disappear. Invalid dimensions, a fully clipped anchor or no space beyond the gap return None. Honor the offered dimensions with scrolling or reflow, or decline the offer. The original physical-side `place` helper now delegates to this policy and returns a zero-size rectangle on rejection.

### Popup lifetime

* Store a [ManagedPopup](plasma/src/popup/managed.rs) with stable host, trigger and destination IDs. GPUI uses a single destination ID for the panel and its hit target. The root owns the registration. Nonmodal requests carry the peer generation and opening scope. A newer peer invalidates older requests. Dialog identities use a separate serial.
* Take a request when drawing a closed trigger. On activation, check the current placement and supply the surviving parent and child focus orders to open. Apply the returned focus target. Draw the panel last in the local host. Position it with physical offsets, including when the content uses RTL. The host supplies clipping. A modal suspends its registration. Only the top peer accepts dismissal.
* Forward primary pointer events in panel coordinates through pointer, including the trigger and owned branches. Cancel gestures on lost capture, resize and blur. Forward plain Escape through escape and keep modified shortcuts with the editor. Check the captured layer again before applying the request.
* Before removing an opener or losing its offer, call unmount with the last committed focus containment and remaining targets. A suspended popup or a focus departure leaves focus alone. A stale action cannot close a replacement.
* Existing [Popup](plasma/src/popup.rs) callers can use position to re-evaluate committed GPUI bounds with the current window scale. Use close_if_current to avoid reclaiming focus after a trigger or owner change. The [gallery](gallery/src/batch.rs) refreshes an open popup when its trigger bounds change.

### Desktop menus

[MenuEntry](plasma/src/menu.rs) supplies stable identity, an accessible label, a retained focus handle, enabled state and command, check or submenu semantics. The application owns checked values and dispatches Intent events. On the [example pages](gallery/src/menus.rs) right-click Project for a pointer anchor, or use Shift+F10 on the focused button for a keyboard anchor. File and View demonstrate a menu bar. Up, Down, Home and End skip the disabled item. Right opens Recent or Layout. Left and Escape return one level. The example supports one nested submenu.

The [placement comparison](visual/check-anchors) stages the current Blood gallery card and its key handlers directly from the reference checkout. The fixture supplies a private root and a 440 or 240 pixel board. Rust uses the same gallery renderer in its scene-audit build. The sync inventory now watches the gallery placement file as well as the library. The menu pages use Plasma tokens and existing buttons. Blood has no matching menu fixtures yet.

### Batch 7 verification

**Measured 2026-12-27** · [Paired captures](screenshots/anchors/evidence.txt) used two private 472 × 334 windows on Xvfb. Blood is on the left. Rust is on the right. Both implementations used the same procedure. Open from the upper left, move down and right, shrink the available width, expand it, move the origin with the Move button, then use Escape to restore focus. The test also checks both densities in dark, light and contrast. All 13 states agreed on the combined anchor and card bounds. The [flipped and shifted card](screenshots/anchors/shift.png) and [compact light card](screenshots/anchors/compact-light.png) show differences in text rasterization. Equal bounds do not imply equal pixels. Fractional scales and per-edge insets have geometry tests. Live changes between physical monitors remain unverified.

**Measured** · The [debug scene](screenshots/anchors/nodes.json) exposed the expanded Anchor, Placement group and actionable Move and Close buttons. One run recorded 39 renders, with 32 allocation calls during closed board construction and 48 when open after warmup. One two-second idle sample used 0.02 CPU seconds with zero redraws. These are whole fixture builder measurements. They exclude deferred layout, paint and rendering. The host reader, production latency, release size and memory remain unverified.

[Private menu tests](visual/menus.py) exercise two independent opening methods, toggle a pin, open [Recent](screenshots/gallery/recent.png), commit Project B, switch to View, descend into [Layout](screenshots/gallery/layout-sub.png) and unwind two levels. The same suite covers replacement and removal of the Placement opener.

**Inferred** · Two newly covered rows and two graduations in this batch would require about 50 more batches to touch 100 missing rows and 71 to complete all 141 unfinished rows. The estimates overlap. One batch cannot establish a delivery date, and this pace remains slow.

**Measured 2026-12-27** · The locked offline workspace build, 74 Rust tests, five sync tests, formatting, parity audit and private visual/check --preview suite passed. This includes the 14 paired recovery states. An open trigger cannot queue a reopening after dismissal. Held Escape is consumed when focus has returned to the opener. The 33-page gallery includes three new pages with source. Navigation checks cover 24 pages directly and the filtered checks exercise the new examples separately.

Blood extracted shared helpers during verification. Repeating check-anchors and check-layers against that revision passed. The second two-second idle sample recorded 0.01 CPU seconds and no redraws. The review inventory includes the six checked changes. Strict sync remains blocked on one of 31 inputs, the new Blood popover.blood. Resume by porting the modal and nonmodal Popover paths and comparing their focus and dismissal behavior before recording its review.

## Batch 8 — Popover and menu navigation

**2026-12-27** · The [Visible columns page](gallery/src/columns.rs) ports the [Blood example](../examples/gallery/popover.blood). Search for Visible columns or Popover in the Rust gallery. Use View options in the header. Dates and Sizes change the file list. Close, Escape and a click outside restore the opener. Lock options disables the opener. The Nonmodal setting lets Tab leave the panel. The Modal setting wraps Tab and Shift+Tab and blocks input to the background.

### Application contract

* Keep one RootView per window and persistent handles for the trigger, panel, Close and actions. Recreate [Popover](plasma/src/popup/managed/popover.rs) with the same ManagedPopup IDs, mode and close ID. The title names the dialog. The optional description supplies explanatory text. Supply the localized close label and an unused positive focus ID for Close.
* Build the trigger with the actual ID and enabled state. Handle PopoverEvent::Show by recomputing the offer from current window bounds, scale and density. Pass the surviving parent order and enabled body actions to open. Apply its returned focus target. When the requested action is unavailable, focus lands on Close. A missing offer or stale token leaves the root unchanged.
* Render at the end of the window stack. Supply the live host and its declared IDs. Use the modal plane of RootView::render for a modal. GPUI supplies the focus trap. Handle PopoverEvent::Dismiss through dismiss and apply its Recovery. A focus departure keeps the user's new destination. Read the committed focus path after dispatch and compare the captured layer before acting. A missing focus on blur is ignored.
* Forward primary pointer events through pointer. When the opener receives direct input, pass its rectangle to exempt it from nonmodal outside dismissal. The gallery intercepts background presses with a shield and handles the opener as a dismissal on release. Cancel the gesture on window deactivation, resize, exit or loss of the primary button. Call unmount before removing an opener or losing placement. A covered nonmodal registration retires quietly. Removing a modal also retires its descendants.
* For [menus](plasma/src/menu.rs), retain a MenuNavigation per level and reset it on opening. Pass it to navigable_menu. Arrow keys, Home, End and timed prefix search skip disabled items and reveal the focused row. The [gallery](gallery/src/menus.rs) uses separate state for the parent and submenu. File and View switch on hover while a menu is open. Recent shows four of six projects at once.

### Batch 8 verification

[check-columns](visual/check-columns) stages a temporary Blood package. It uses the actual gallery trigger, panel, placement calculation, pointer filter and focus settlement with a fixed 16-pixel header inset. The Rust test uses the same controller, header trigger and panel as the gallery. The fixtures isolate the header and panel from the rest of the file list. The [native gallery test](visual/menus.py) separately exercises the complete Rust page. Run the private test scripts directly, as each owns its heavy lock.

The [paired checks](visual/columns.py) compare client dimensions, open and closed bounds, background samples, focus colors, selection changes, Tab departure and wrapping, Escape, Return, trigger dismissal, outside clicks, and resizing from 472 × 334 to 520 × 360 and back. The [scene](screenshots/columns/nodes.json) records the dialog name, description, expanded opener and toggle states. The debug tree includes the underlying subtree. It cannot establish what a desktop reader announces or filters. The reader bridge, arbitrary capture transfer between clients, fractional monitor changes and release performance remain unverified. Glyph rasterization, the intrinsic width of Close and some dimmed colors differ. Equal panel bounds do not imply equal pixels.

**Measured 2026-12-27** · The gallery grew from 33 to 34 pages. The locked offline build passed along with 77 Rust tests and six synchronization tests. [29 paired states](screenshots/columns/evidence.txt) passed, including [regular dark](screenshots/columns/dark.png), [compact light modal](screenshots/columns/modal.png) and [contrast](screenshots/columns/contrast.png). One debug run produced 67 renders. After warm-up the fixture builder recorded 22 allocation calls with the panel closed, 66 or 69 with a nonmodal panel and 70 with a modal panel. A two-second idle interval used 0.02 CPU seconds with zero redraws. The counter covers construction before deferred layout and painting. Neither allocation bytes nor process peak memory were measured.

A private X11 test interrupted an outside press by moving window focus away and back before release. The panel stayed open. A subsequent click changed Sizes and Close restored the page. The menu tests used a six-item submenu with four visible rows. Moving the scroll viewport inside the frame fixed clipping of the focus ring. Home restored the original image after End revealed the last option. Arrow switching, pointer hover and prefix search on both levels passed.

**Inferred** · There are 140 unfinished capabilities. One graduation per batch would take 140 further batches if new coverage were added alongside graduations. With no movement from missing in this batch, the observed rate alone cannot finish the framework. This is a throughput comparison, not a delivery date.

**Measured 2026-12-27** · The full visual/check --preview suite passed, including the paired control, focus recovery, glyph, layer, placement and popover fixtures, the 24-page gallery navigation sweep and the separate interaction scripts. Formatting and the 153-row audit passed. The reviewed Popover, Portal and gallery example hashes still matched after testing. Strict sync reports three pending sources out of 34. Resume with Blood's focus.blood sizing changes, dialog.blood and alert.blood before recording their review. No application was changed.

## Batch 9 · Dialogs and horizontal tabs

Open Dialog, Alert dialog or Tabs with `./run-gallery`. Each page shows the source for its live example. The [modal example](gallery/src/modals.rs) also shows how to retain the GPUI handles across renders.

* **Dialog.** Give [ModalMount](plasma/src/modal.rs) a declared portal, current root, viewport, trap and scroll handle. Pass DialogSpec a title, optional description, Close label, preferred width (368 by default) and maximum height. The panel fits within the viewport margins. Only its body scrolls. Pass enabled actions in order with their direct row indices. Tab and Shift+Tab wrap through Close and the body actions. Page Up and Page Down scroll without moving focus. Call reveal on focus changes and resize. Close always dismisses the active dialog. Outside presses and Escape have independent policies. Apply the returned focus recovery to the parent.
* **Alert Dialog.** [AlertDialog](plasma/src/modal/alert.rs) accepts ordinary or destructive actions. Keep AlertState in the owner. Open focuses Cancel. A scrim press leaves the decision open. Tab skips a disabled or busy action. Enter or Space activates the focused button. Cancel or Escape can stop a pending attempt. Route requests through handle, run the caller's effect on Start, and pass its ticket to finish. Stop cancels that ticket. Failure announces an alert and enables Retry. Success restores parent focus. Call unmount on removal. Late results from a cancelled attempt are ignored.
* **Tabs.** [Plasma::tabs](plasma/src/segments.rs) takes labels, retained handles, selection, direction and a pick callback. Update selection and focus together on click, Left, Right, Home or End. The caller draws the active content. Tab roles, associated panels, one roving stop, vertical orientation and manual activation remain open.

Run `visual/check-modals` for the private paired scene. For the full gallery run `flock --close "$HOME/.cache/blood-heavy.lock" bash -ec 'cargo build --locked --offline -j 1 -p plasma-gallery && python3 visual/modal_pages.py'`. The ordinary build restores the gallery after the instrumented build.

**Measured 2026-12-27** · The gallery grew from 34 to 37 pages. The locked offline workspace passed 84 Rust tests and seven sync tests. [29 native pairs](screenshots/modals) compare Blood on the left with Rust on the right at 472 × 334 per side. They cover dark, compact light and contrast, panel bounds, scrim samples, paging, focus wrap in both directions, dismissal, retry and success. The full gallery additionally exercises disabled actions, cancellation, late results and tab selection. The instrumented debug run recorded [82 renders](screenshots/modals/evidence.txt). After warmup, fixture construction took 35 allocations closed, 121–122 for Workspace and 72–78 for the alert. One two-second idle interval on the final alert recorded no redraws and 0.00 CPU seconds at process tick resolution.

The scene audit checks named Dialog and AlertDialog nodes, Status, Alert and action availability. Native screen-reader delivery, high DPI and release latency and memory remain unverified. The panel scans agree, but glyphs, intrinsic button widths, focus color on pointer entry and partially clipped shortcut text at the scroll edge differ. Tabs still needs paired Blood captures and native RTL checks.

**Inferred pace** · One missing row gained an implementation and two partials graduated. At those rates the 99 missing rows take 99 more batches to enter coverage. The 138 unfinished rows need at least 69 batches of graduations. These overlap and the slower coverage rate limits completion.

## Batch 10 · Tabs and previews

In `./run-gallery`, filter for Tabs, Tooltip or Hover Card. Each page includes the source of its live example.

* [Tabs](plasma/src/segments.rs) uses Blood’s horizontal automatic selection by default. Pass TabOptions to tab_list to reverse horizontal navigation in RTL, use Up and Down for vertical lists, or move focus independently in manual mode. Space or Enter commits a manual selection. Home and End select the first and last logical entries in automatic mode. Keep the selection and focus handles on the caller. Name the active tab_panel with the same label as the tab. The two nodes still need an explicit accessibility relationship.
* [Preview](plasma/src/preview.rs) owns the state of one mounted trigger. Forward trigger hover, content hover and focus changes to update. Replace any previous timer with the returned wake and call wake when it fires. Escape dismisses until the pointer and focus leave. Reset on unmount or window deactivation. Use placement with current bounds and mount bridge at the viewport root. Keep previews read-only. Use a popover for interactive children.
* The [gallery wiring](gallery/src/previews.rs) uses a 450 ms tooltip delay, 300 ms card delay and 180 ms exit grace period. Focus opens immediately. These timings and sizes are provisional. Blood currently has neither control. Rust uses existing Plasma panel, spacing and placement rules until Blood defines the components.

Run `visual/check-previews` for the [paired tabs](screenshots/tabs) and private gallery audit, and `visual/check-modals` for the dialog regression suite. Each script takes the shared lock. The Blood tab fixture uses the same tab_id focus callback as the Blood gallery tests.

**Measured 2026-12-27** · The gallery grew from 37 to 39 pages. The locked offline build passed 88 Rust tests and seven sync tests. All 36 tracked inputs matched. Eight paired horizontal states covered selection and wrapping in dark plus light and contrast snapshots. The first two [underline positions](screenshots/tabs/evidence.txt) matched at 27 and 93 px. Accounts began at 157 px in Blood and 160 px in Rust. The instrumented fixture recorded 34 allocations on subsequent renders. All 29 modal pairs passed. Applying Blood's focus padding removed the clipped line in the [bottom-row comparison](screenshots/modals/back.png).

The [private gallery audit](screenshots/previews/evidence.txt) exercised pointer delay, crossing, Escape, Shift+Tab entry, a single tab-list stop, vertical wrap and manual activation. The scene exposed a [description](screenshots/previews/shown.json), [named group](screenshots/previews/card-inside.json) and [selected tab and panel](screenshots/previews/activated.json). Four one-second idle samples each recorded zero redraws and 0.00–0.01 CPU seconds in the debug build. Native reader delivery, scaled display placement, diagonal pointer travel under collision, release performance and exact glyph rasterization remain unverified.

**Inferred pace** · One missing capability entered partial. At this rate 98 more batches would cover the remaining missing items. With zero graduations this batch there is no finite projection for full completion.

## Batch 11 · Component gallery

The new controls use Blood’s palettes, spacing, typography and existing controls. All ten remain provisional until the Blood components have native reference states. Run `./run-gallery` and filter by name. Each example includes the code for its pair of components and their retained state.

| Pages | Public API and interaction |
| --- | --- |
| Badge and Tag | [Markers](plasma/src/markers.rs) keep the full count in the accessible status even when the visible count overflows. A tag can be plain, selectable, removable or disabled. Handle selection and removal separately and move focus before removing the focused action. |
| Kbd and Button Group | [Keys](plasma/src/keys.rs) formats shortcuts for Linux, Windows and macOS. The host supplies the binding. Retain a handle for each button. Arrow keys, Home and End move focus. Activation is separate from movement. |
| Group Box and Description List | [Details](plasma/src/details.rs) names related controls and renders ordered term and value pairs. Narrow the example to exercise wrapping. |
| Collapsible and Accordion | [Disclosure](plasma/src/disclosure.rs) uses caller-owned expanded state and lazy bodies. Use stable, distinct section IDs. Up, Down, Home and End move between enabled headers. Enter and Space activate a header. |
| Progress and Aspect Ratio | [Meters](plasma/src/meters.rs) clamps measured values and displays a static centered mark when the total is unknown. A validated aspect ratio uses the available width to determine height and clips overflowing children. |

Run `visual/check-components` to capture the private gallery, inspect the accessibility tree and restore the ordinary build. The audit uses the shared lock.

**Measured 2026-12-27** · The gallery grew from 39 to 49 pages. The combined workspace passed 100 Rust tests and seven sync tests. [36 native captures and scene extracts](screenshots/components) cover the ten pages in dark, changed and light states plus six additional interactions. Xvfb provided a 1060 × 800 display and the client rendered at 1058 × 800. The frame measured 256 × 144 and 256 × 256. The accordion skipped a disabled header. The badge exposed 100 while showing 99+. Removing Audio retired its action, and the progress indicator omitted its numeric value for an unknown total. Scaled displays, native readers, full contrast and density sweeps and release performance remain open.

**Inferred pace** · At ten new partials per batch, nine more batches would cover 88 missing items. With zero graduations, this rate does not project a completion date.

## Batch 12 · Hover surfaces and panels

Blood’s [surface examples](../examples/gallery/surfaces.blood) define the appearance and state transitions. Run `./run-gallery` and type a page name in the filter. Each page includes its live demo and source. All state belongs to the host. Keep a separate controller per mounted surface.

* **Tooltip** uses [Preview](plasma/src/preview.rs) with `PreviewKind::Tooltip`. Give the trigger its accessible description even while hidden. Keyboard focus shows the tip immediately. Pointer hover waits 500 ms. Escape and activation dismiss until hover and focus clear. The visual hint has no separate focus stop or repeated announcement.
* **Hover Card** uses the same controller with `PreviewKind::HoverCard`. Open after 300 ms of hover or on focus. Activate Studio to enter the Pin workspace action. Escape returns focus. Pass pointer motion through the overlap corridor for up to 500 ms and allow 180 ms to close outside it. Keep the returned timer, replace it on input, and check root ownership before calling `wake`. See [event routing](gallery/src/previews.rs).
* **Sheet** uses [Sheet::new](plasma/src/sheet.rs) with Above, Below, Start or End, a requested extent, host direction and dismissal flags. Supply stable handles for the opener, close action, body controls and focus trap. The header stays fixed. The [example](gallery/src/sheet.rs) scrolls the focused control into view, wraps Tab and Shift+Tab, and restores the opener on Escape or an allowed outside press.
* **Drawer** uses [DrawerSpec and Drawer](plasma/src/drawer.rs) to constrain snap points to the viewport and track a single pointer. The [Activity example](gallery/src/drawer.rs) owns the modal presentation. Drag the handle, tap to cycle or use arrows, Home and End. Cancel a drag before dismissing. The library still needs a reusable mount for the whole panel.
* **Item** and **Empty** use [content primitives](plasma/src/content.rs) with optional media, detail and separate actions. Select a profile or create and remove one. **Spinner** and **Skeleton** use [loading primitives](plasma/src/loading.rs) with one accessible status per operation. Change Loading and Reduce motion independently. These four pages use shared tokens while awaiting Blood fixtures.

Run `visual/check-surfaces` for private Xvfb captures under the shared lock. It restores the normal gallery build on exit. [Paired captures](visual/surfaces.py) use regular dark and compact light for the four Blood surfaces. The four provisional pages use regular density in both themes. [Compact](visual/surface_keys.py) uses high contrast. The [dark](screenshots/surfaces/paired-dark.png) and [light](screenshots/surfaces/paired-light.png) comparisons use unscaled crops of Blood’s saved wide references on the left and fresh Rust captures on the right. The viewports differ, so the drawer handle label centers at different horizontal positions. Text metrics and rasterization differ. These are visual checks of individual panels.

**Measured 2026-12-27** · The gallery grew from 49 to 55 pages. [Combined results](screenshots/surfaces/evidence.txt) cover 116 Rust tests, seven sync tests and isolated native runs. One dark debug sample per open surface recorded 12 allocator calls for Tooltip, 23 for Hover Card, 64 for Sheet and 38 for Drawer. The global counter surrounded the overlay construction path after page content creation. It includes audit overhead and possible concurrent allocations. All four samples had zero additional gallery draws over one second each. Screen-reader output, release performance, scaled windows and exact text rendering remain unverified.

Rust moved from 15 complete, 50 partial, 88 missing to 18 complete, 53 partial, 82 missing. **Inferred** · At six newly covered rows and three completions per batch, first coverage would take 14 more batches and completion would take 45 more batches. These estimates overlap and assume constant throughput. Strict sync remains open for the pending notification route, Toast, Toast Queue, Button, Button Group and Toggle Group.
