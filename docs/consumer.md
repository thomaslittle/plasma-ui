# Consumer proof on Linux

Input Overlay consumes Plasma from the `blood/` directory on the `blood` branch of the `input-overlay` repository. Follow the [project rules](../AGENTS.md) and run each check separately.

| Check | Where to run it | What it verifies |
| --- | --- | --- |
| `./scripts/test-package` | Plasma root | Blood resolves the exact Git revision (HEAD by default) and checks its matching gallery. Add `HEAD --native` to build and run it. |
| `./scripts/test-overlay` | Plasma root | The overlay builds and runs against local 0.2.0 in a temporary workspace. The consumer checkout stays unchanged. |
| `./run.sh --build` then `tests/private.sh` | Input Overlay's `blood/` directory | The app builds and runs its private demo with its verified local 0.2.0 snapshot. |

To exercise the workspace dependency in the local linked worktree, run the following commands.

```sh
cd "$HOME/git/input-overlay-blood/blood"
./run.sh --build
tests/private.sh
```

## Verified Git dependency

Use the [dependency entries](../README.md#use-plasma-in-a-blood-package) with a full Git revision and `path: "plasma"`. Keep the lockfile with your application. A release tag is unnecessary for this pin.

**Measured on 2026-12-26 with Blood 0.0.24.** The [package test](../scripts/test-package) created a local bare clone and an empty package cache. It locked a separate consumer containing only the matching gallery, verified all 11 dependencies offline, compared the fetched library byte for byte with the Git archive and passed `blood check gallery`. The test uses local Git transport. It does not test access to GitHub.

| Resolved field | Measured value |
| --- | --- |
| Package | `plasma` 0.2.0 |
| Revision | `83417068f1538f90747603e361b09aa798187ba3` |
| Path | `plasma` |
| Hash | `blake3:4fbc4449a14052a2b6d8fb35ba0555461aee2a9e6766abd7d23702b55867aeac` |
| Capabilities and FFI | `[]` and `false` |

The library decides which announcements to send. The [gallery host](../examples/gallery/main.blood) calls the native API through its direct UI grant. This keeps the package usable without granting FFI to Plasma.

With the [Linux prerequisites](../README.md#linux-prerequisites) and [native test tools](native.md#repeat-locally) installed, reproduce the check from the repository root.

```sh
flock --close "$HOME/.cache/blood-heavy.lock" ./scripts/test-package 83417068f1538f90747603e361b09aa798187ba3 --native
```

**Measured in one private Xvfb run.** The native step built the release gallery from the resolved package using the [temporary Linux workspace](#historical-blood-0024-workspace). It recorded zero presentations during three idle seconds, six during the 2.5-second simulation and zero in the three seconds after stopping. A separate clean checkout at the same revision passed both lints, all 60 gallery tests and the native build. The direct external Linux build still needs the SDK header issue resolved.

## Local 0.2.0 compatibility check

Run `./scripts/test-overlay` in Plasma to check a trusted copy of the current Blood consumer with this working tree. It builds a temporary native workspace, runs the app tests, compiles the Linux host and runs the private offline demo. The recording of the active frame is written to `build/overlay-demo.png`. The real consumer files, Git revision, lock and executable remain unchanged. The individual component pages and the [offline session](sessions.md) exercise the public APIs in isolation and together.

The [compatibility script](../scripts/test-overlay) copies the consumer’s workspace manifest and lockfile into a temporary directory. It places the current library in the copy’s `build/plasma` slot. Blood verifies the frozen lock offline. The script checks the UI release tag, resolves each cached package with `blood pkg info` and checks its path and commit before staging it. A missing or mismatched dependency stops the check.

The separate native build uses the locked ABI, color, GPU, motion and UI packages, including the UI subpackages. It takes only `shell_linux.c`, `shell_linux.h`, `wayland_linux.c` and `x11_linux.c` from the overlay’s `pkg/ui/linux`. The overlay supplies its local HTML, HTTP, schedule, TLS and verify packages. No old tracked UI or ABI package is copied wholesale.

**Measured on 2026-12-27 with Blood 0.0.25.** The working-tree compatibility check passed 67 of 67 tests and the private Xvfb demo. The consumer's own verified five-file snapshot separately passed 67 of 67 tests, both checks and both lints. Its own build and private offline demo passed. With the same app sources and snapshot, one Linux release build per compiler produced byte-identical 1,849,856-byte executables on 0.0.24 and 0.0.25. Each recorded three wakes and zero presentations in one five-second private Xvfb idle sample. With a fresh cache the consumer fetched from the local 0.0.25 clone, verified all ten dependencies offline and left its lockfile unchanged. See the [migration checks](#current-blood-0025-workspace).

**Measured after both workspaces migrated to Blood 0.0.24.** Frozen verification passed for all ten packages at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`. All 67 app tests passed. The Linux host built and the private Xvfb demo passed. Before and after comparisons matched for the consumer’s Git index, sources, manifests, lockfile, Plasma snapshot and verified binaries. This exercises the working-tree Plasma library. The [Git dependency test](#verified-git-dependency) runs separately.

**Measured in the local checkouts.** Input Overlay's `plasma.sha256` identifies the five Blood files in the earlier 0.2.0 snapshot. The current workspace adds `focus.blood`, `scopes.blood`, `keyboard.blood`, `announcements.blood` and the local [mixer controls](slider.md#level-indicators) in `slider.blood`, `toggle.blood` and `level.blood`. The [Sound Map trial](gestures.md) adds `drag.blood`. The verified Git revision above excludes the three mixer files and the drag session. It changes `selection.blood` to use its shared barrier and updates `forms.blood` and `controls.blood` for accessibility. A future review must include the complete Plasma package. Copying selection alone would omit a dependency. Existing verified copies in the app's `build/plasma/` remain usable. A clean overlay bootstrap from this updated Plasma directory will fail checksum verification until the overlay lead reviews and adopts it. The app's launcher checks the expected version, source, dependencies and capabilities. Its first build needs the matching sibling sources or an existing verified snapshot. A fresh checkout without either cannot obtain this version from Git.

**Historical check before the consumer migrated.** The isolated check compiled the current Plasma sources and the consumer’s own vendored packages with the 0.0.24 compiler. All 67 overlay tests passed, the executable built and the private offline demo passed. The consumer workspace still specified 0.0.23 when copied. This proves source compatibility for that combination only. The overlay’s toolchain change and any later Plasma snapshot adoption are independent.

**Measured in the [combined session pass](sessions.md#overlay-resource-measurements).** All 48 consumer tests and the private offline demo passed with each library, first using the earlier verified snapshot and then the current Plasma sources. The applied UI and test files matched the isolated copies. The package checksum, launcher's snapshot and Git dependency state stayed unchanged.

**Measured in an earlier pass on 2026-12-26.** A run during the overlay's device refactor encountered duplicate declarations, then a second run encountered moved values in the hotplug tests. After the consumer edits, separate compatibility runs passed all 24 tests in the staged snapshot and all 29 in the working tree. Both built the native executable and passed the private Xvfb demo. The working tree's app and Linux source checksums were unchanged across that run. These checks use an isolated workspace and synthetic events. They do not establish a Git pin, physical capture or rendering in OBS.

### Next pin for Input Overlay

**Target Plasma 0.2.0 on Blood 0.0.25.** The overlay adopted an earlier snapshot of this Plasma version as a local workspace member. Upgrading Plasma’s toolchain does not refresh that snapshot. Its last Git pin was 0.1.0 at `1771878ac298af335713c837e619cc9ba0d2c393`. The [tested 0.2.0 revision](#verified-git-dependency) is available for a separate consumer migration. The overlay's lock covers external packages. Its checksums separately identify Plasma.

1. Run `./scripts/test-package 83417068f1538f90747603e361b09aa798187ba3 --native` in Plasma. Check the resolved version, commit and subtree hash.
2. With the overlay lead, change the dependency in `app/package.blood` to a Git source with the approved full revision and `path: "plasma"`. Remove the local workspace member. Replace the launcher's snapshot bootstrap with a frozen fetch and verification of the Git source. Keep the version check and direct UI grant.
3. Use the same `BLOOD_PKG_OFFICIAL_REPO` for all commands. Run `blood pkg lock`, inspect `blood pkg info plasma` and the lock diff, then test a fresh checkout without a pre-existing snapshot. Run `./run.sh --check`, `./run.sh --test`, `./run.sh --build` and `tests/private.sh` in the consumer.

## What Blood 0.0.23 resolves

**Measured locally.** The existing [library manifest](../plasma/package.blood) at revision `1771878ac298af335713c837e619cc9ba0d2c393` already declared `plasma` version `0.1.0`, with no entry or host capabilities. Run `./scripts/test-package 1771878 --tag` to repeat the temporary tag check. The gallery is now under `examples/gallery`.

The local [package test](../scripts/test-package) provides a throwaway Git tag, runs Blood's resolver in a workspace containing only the gallery, verifies a frozen offline fetch, compares the fetched subtree and checks the application. Blood reported the following values for the tag and for the overlay's former exact revision pin.

| Lock field | Value |
| --- | --- |
| Package and version | `plasma` 0.1.0 |
| Path | `plasma` |
| Commit | `1771878ac298af335713c837e619cc9ba0d2c393` |
| Hash | `blake3:27789d1e4fe019ecb29cc2842d1cced63e79c41f46f4b49085f3e919258ba9d1` |
| Dependencies | `ui` |
| Capabilities and FFI | `[]` and `false` |

The installed `blood guide packages` documents Git tag, branch and revision selectors. An exact revision or tag can be recorded in the generated lock. A public tag has not been created. The smoke test needs the original commit in local history.

## Native link boundary

### Current Blood 0.0.25 workspace

The [launcher](../scripts/blood-env) reads the compiler version from [workspace.blood](../workspace.blood). The Linux activation probe and gallery staging use that version too. The SDK checkout must match the pinned revision. The workspace upgrade leaves the existing Input Overlay Plasma snapshot intact.

**Measured by source inspection.** The 0.0.24 and 0.0.25 Git tags share the same `pkg/` tree, `2f5a9d0e31ab1065cc2deb005fead09d1b0fc37d`. This includes the four Linux files checked by the [activation adapter](activation.md). The release commit changed to `427981f4d5a53da52eaa1f70b75170bd23c2de46`. Regenerate the dependency lock through Blood even when the package contents match.

**Measured on 2026-12-27, Linux x86-64.** Blood verified ten dependencies offline for each workspace. The commits and package hashes match. Only the gallery depends on `ui.tokens` directly, so only its lock includes the tag on that entry. All 164 gallery tests and four lints passed. See the [dark and light private captures](screenshots/README.md#blood-0025).

**Measured with one release build per compiler and one five-second idle sample per build.** The 0.0.24 baseline used Plasma `f2beeb2`. The 0.0.25 build used the same gallery with the new footer. Each executable was 1,800,656 bytes. Each private Xvfb run recorded three wakes, zero failed frames and zero presentations while idle. Process CPU was 0.00696% → 0.00680% of one core and RSS was 233,816 → 233,812 KiB. In a second 0.0.25 run the simulation presented six times in 2.5 seconds and stopped presenting during the following five seconds. These samples check idle behavior only.

**Measured separately with the committed library.** On Blood 0.0.25, `./scripts/test-package f2beeb2 --native` resolved `plasma` and `plasma.typeset` from the same local Git commit, verified 12 dependencies offline and ran the private gallery. The activation probe also built and passed its test. The staging guard rejected changed SDK inputs and refused to overwrite an existing host. These checks cover neither a new published package nor live Wayland activation.

**Cache setup.** Blood keys a package receipt by its source URL and revision. A frozen check with the default source rejected receipts from the local mirror. Run `blood pkg fetch` once with the intended source and keep that source for `blood --frozen pkg fetch --offline`. This preserves the checked-in lock.

### Historical Blood 0.0.24 workspace

**Measured locally.** Blood resolved the then-current lockfile to v0.0.24 at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`. A frozen offline fetch verified all ten packages. The gallery names `ui.tokens` directly. The library needs only `ui`. Color, GPU and motion are transitive UI dependencies. The [focus layer](../plasma/focus.blood) opens the scrim and panel as linear groups and closes them in reverse order. This avoids the new compiler’s `call_aliases` rejection when a nested callback captures the dialog body.

With the local wgpu-native wrapper, `blood --frozen build gallery.main` refused `webgpu/webgpu.h` outside the external UI package root while compiling `linux/wayland_stubs.c`. The [native staging helper](../scripts/blood-env) selects the matching SDK and copies the Linux UI dependency graph, including `color`, `gpu`, `motion` and the test dependency `verify`, into a temporary workspace. The compiler store for this workspace is removed with it. The real manifests and package cache stay unchanged during staging.

**Measured without the wrapper.** A frozen direct build linked successfully. Its ELF dependencies omitted `libwgpu_native.so`. The executable exited with status 2 on private Xvfb and reported that it was built without the wgpu-native v29 renderer. The [stock Linux host](https://github.com/anomalyco/blood/blob/v0.0.24/pkg/ui/linux/shell_linux.c#L786-L792) rejects window creation in that configuration. The staged build links the renderer and opens successfully.

**Measured on 2026-12-26.** Both the frozen external package tests and the staged gallery tests passed all 49 cases. The default launcher and explicit release build produced identical binaries. The private Xvfb run exercised nested and inline Tab traversal, disabled items and Escape restoration in both themes. Each of the four focus states recorded zero presentations in a single settled three-second interval. One release probe timed 1,000 modal and 1,000 inline cycles after 20 warm-ups each. Blood reported zero heap allocations on each path. These are scene checks and short idle samples. They do not establish input or GPU latency.

[Dark modal](screenshots/blood-0.0.24/dark-modal.png) and [light modal](screenshots/blood-0.0.24/light-modal.png) show the 820 × 486 release window on a private 1280 × 1024 Xvfb display at 96 dpi and 1× scale.

### Historical Blood 0.0.23 evidence

**Measured locally.** A separate consumer that referenced only `plasma.Palette.light()` passed `blood check`. With the lab's wgpu Clang wrapper, `blood build` refused `webgpu/webgpu.h` outside the external `ui` package root. Without the wrapper, compilation stopped at `pkg/ui/linux/shell_linux.c:12` with `GNU-style inline assembly is disabled`. The ELF `UI_LINUX_DEP_LIB` macro at `pkg/ui/linux/ui_linux.h:75` uses inline assembly. The v0.0.23 compiler applies `-fno-gnu-inline-asm` to external packages in `compiler/emit/native/compile.blood`.

Mixing a local UI workspace with the external package graph also failed to lock. Blood reported `abi` with an unexpected path on a workspace dependency. An earlier overlay kept a linear socket in window state, which conflicted with the `Discard` constraint on `ui.dispatch_with`. The current app keeps descriptors in its outer loop and dispatches to the model.

The gallery builds with the trusted Blood v0.0.23 source as temporary workspace members. The overlay verifies its Plasma snapshot and stages the same files with its local UI for native builds. A Git pin would remove the snapshot bootstrap. Removing the Linux staging step also needs a supported native link declaration and SDK header path in Blood. Verify a direct locked native build before removing staging.

## Component migration map

**Measured in source on 2026-12-26.** The overlay's `app/view.blood` uses all four controls. The [gallery captures](screenshots/tightening/README.md) show simulated examples. The two device selection patterns have different layouts.

| Need | Current consumer | Remaining limit |
| --- | --- | --- |
| Exclusive plugin versions | `segments` selects one profile. The app converts the index and routes focus through `segment_id`. | Labels must fit the row. The caller owns focus routing. |
| Read-only state and counters | `setting_row(..., .Disabled)` keeps the value and event count visible. | The new working tree treats height as a minimum, with room for multiline text. The overlay still uses the earlier snapshot. |
| Device selection | The app now uses `search_select` in its review screen. Its messages carry an inventory revision. The gallery uses [`search_select_editor`](api.md#searchable-device-lists). Both wrap full names. | The application must validate identity and reject stale revisions. The consumer still uses the string callback, so the gallery allocation result does not extend to this picker. |
| Warnings and review | The app uses `notice`, `confirmation` and `.Warning`, focuses Cancel and routes focus after either decision. | Consent, device checks and focus restoration still depend on the host. |
| Child composition | A local [Slot](api.md#slot) adds a description or focused shortcut to one control while keeping its control path. | The pinned snapshot predates Slot. Keep editor keys and field editing with the child. Register any parent binding before drawing the next sibling. |
| Detached surfaces | The local [Portal](api.md#portal) mounts a controlled card or modal outside the owner’s clip. | The pinned snapshot predates Portal. Keep a stable source ID, retire dependent scopes on source loss and keep desktop activation and tray windows in the host. |
| Popup | The local [Popup](api.md#popup) registers an anchored peer with focus handoff, dismissal and trigger retirement. | Keep the pinned picker unchanged. Applications own live targets, stable IDs and reflow. Grouped search and multi-selection are separate capabilities. |
| Alert Dialog | [Explicit decisions](api.md#alert-dialog) support cancel-first focus, destructive styling, disabled actions, cancellable attempts, failures and Retry. | The current pin predates this API. Keep the existing privacy warning, countdown and application-owned consent checks. Only use the pending flow when work can be cancelled. |
| Dialog | The [controlled dialog](api.md#dialog) adds a named header, optional description, bounded scrolling, keyboard reveal and dismissal policy. | The pin predates Dialog. Keep the reviewed consent flow until a separate migration is approved. |
| Number Input and Form | [Decimal drafts, bounded steps, validation and submission](number.md) support editable settings. | The consumer still owns its existing drafts and effects. Adoption needs a scale, separator and per-form owner ID. Verify its actual reader path before changing the pin. |
| Labeled inputs | [Field, label, input, group and textarea](inputs.md) support validation, clear actions and bounded notes. | The overlay keeps its existing fields. Adoption needs application-owned editor state, label routing and a fresh reader check. |
| Feedback and loading | [Inline alerts and loading indicators](api.md#feedback-and-loading) can report scan state, failure and recovery. | The overlay still owns discovery and retry policy. Supply a real task total or use indeterminate progress, and cancel the visual clock on completion. |
| Content layout | [Card, Group Box, Item, Empty and responsive layout helpers](api.md#content-layout) can group device details and keep selection separate from row actions. | The overlay still uses its own panels and blank states. Migration needs a new dependency revision and a check of focus recovery after a device disappears. |
| Labels, type and links | [Badge, Tag, Kbd, Typography and Link](api.md#labels-type-and-links) support exact counts, selectable filters, shortcut hints and local navigation. | Keep the current snapshot. If adopted, map physical keys to the host accelerator and handle navigation in the consumer. |
| Icons and images | [Vector icons, reader labels, images and avatars](api.md#icons-and-images) separate graphics from the accessible control name. | The existing snapshot stays in place. Keep uploads window-local and release handles on teardown if adopted. |
| Binary and exclusive choices | [Switch, Checkbox, Radio and Radio Group](api.md#binary-and-exclusive-choices) support inline switches, bulk selection and exclusive navigation. | The snapshot keeps its existing settings rows. For a future radio group, supply stable IDs and both Tab neighbors. |
| Actions and grouped controls | The local [Button, Button Group and Toggle Group](api.md#buttons-and-action-groups) add named glyphs, busy actions and grouped navigation. | The overlay keeps its existing snapshot and IDs. Adoption requires mapping native focus targets and keeping disabled states in sync with each group. |
| Notifications | [ToastQueue and Toast](api.md#notifications) handle bounded delivery, pause, Undo and accessible dismissal. | No consumer change. If adopted, attach the queue to a window, use a monotonic clock and clear pending messages on teardown. |
| Hover surfaces and side panels | The local [Tooltip, Hover Card, Sheet and Drawer](api.md#hover-surfaces-and-side-panels) use application-owned timers, focus order and input routing. | Keep the consumer snapshot unchanged. Check the trigger description, keyboard focus return and drawer capture in the consuming window before adoption. |
| Popover | The local [Popover](api.md#popover) provides a named, anchored panel with optional explanation, actions, focus return and modal or nonmodal traversal. | Keep the pinned consumer unchanged. The host owns application data, the enabled order, geometry and retirement. Searchable result rows and multi-selection remain separate work. |
| Anchored surfaces | [Placement](api.md#placement-and-collision) resolves a known or committed trigger, flips to the roomier edge and constrains the rectangle to the usable viewport. | The existing snapshot predates placement. Keep the current picker inline. The owner still supplies stable IDs, visibility and focus. |
| Surface priority | The local [window stack](api.md#overlay-and-dialog-stack) suspends nonmodal peers, isolates nested dialogs and restores a surviving opener. | The pin predates the stack. Retire a departing peer by its lifetime and supply the current enabled order when removing a dialog. Keep explicit consent in the application. |
| Outside dismissal | [Dismissable Layer](api.md#dismissable-layer) can close one transient surface while protecting covered actions. | The pinned snapshot predates this API. Keep consent and destructive confirmations explicit. A click outside must never grant consent. |
| Window root | The local [Root View](api.md#root-view) passes the current palette to content and the active surface. It owns focus restoration and one live region. | The consumer retains its existing snapshot and review flow. On adoption, keep the render key `shell` and existing control IDs, choose a distinct lifetime ID per window and retain application-owned consent and tray logic. |
| Appearance and forms | The overlay uses the Plasma palette, `card_style` for dashboard and device cards, and `field_style` for the address, port and source name. | `field` fixes the editor key to `input`. The host pairs each visible label with a native field to preserve `endpoint/ip/addr`, `endpoint/port/number` and `client/name` under `shell/root`. It owns validation, saved settings, the application mark and the action IDs. |
| Activity | The [session example](sessions.md) passes the inner width to `activity` for one canvas. The overlay still draws a responsive canvas with its own status and scale. | The overlay's verified snapshot lacks the width argument. Its flexible chart cost more per update in a paired trial. Recheck chart parity and timing when adopting the new snapshot. |
| Responsive layout | The [adaptive container](api.md#adaptive-layout) selects the axis from inner width and applies insets once. The gallery session preview uses a 420 point inner threshold for two input switches. | The external overlay still owns its layout and pin. A migration must supply the actual parent offer, preserve the control keys and test the app’s minimum window separately. |
| Motion | The working tree offers an opt-in [geometry track](api.md#motion) driven by the host's monotonic clock and preference. Existing controls stay static by default. | The pinned consumer has no track. A future opt-in host must merge its wakeup with existing deadlines and cancel it when hidden. No snapshot or pin changed. |
| Static text | The optional local [prepared Linux label](api.md#prepared-linux-text) measures mixed scripts, uses installed fallback fonts and preserves a full accessible name under truncation. | Use only for selected static labels if needed. It requires PangoCairo and a window-owned texture. Editable fields still use Blood's native text host. No pin or package change for the overlay. |
| Localization | The local [label catalog](api.md#localization) supports a custom filter name for both picker APIs and translated error, action and activity copy. The free functions default to English. | Keep the existing pin. Before migrating, check the singular sample count and grouping on large readings. The host owns device names and translated content. |
| Direction | [Window and subtree direction](api.md#reading-direction) now controls arrow keys, switch placement and slider travel. The default root remains left to right. | Keep addresses and source identifiers in explicit LTR scopes if a future localization changes the root. No pin or consumer layout changed. |
| Density | [Shared metrics](density.md) replace per-control heights. Explicit button and switch sizes still work, and slider travel is unchanged. | Before repinning, inspect app-defined row sizes, the formerly fixed `setting` helper and space around content-sized actions. The compatibility test uses a private copy. |
| Theme tokens | The [local token API](api.md#theme-tokens) preserves the overlay's palette defaults. The app can pass one scoped palette through controls, cards and dialogs. | App-owned layout constants and custom canvas geometry remain separate. Existing pins lack the token API. |
| Theme | The [working-tree theme API](api.md#theme-and-size) resolves modes, accents and density to an existing `Palette`. The gallery owns Linux preferences. | The overlay retains its own theme selection and pin. The new API has no verified consumer Git revision. |
| Accessibility | The [optional package](api.md#optional-linux-screen-reader-bridge) links Plasma field notes, exports mixed states and delivers live announcements. Input Overlay uses `field_style` with its own editor IDs, so it retains its own feedback. | The current consumer uses [stock Blood](native.md#linux-accessibility). Keep its feedback visible. The opt-in package requires a host integration and its own native grant. No consumer pin changed. |

### Minimum window and tray

**Measured on the verified Plasma 0.2.0 snapshot.** One isolated `tests/hotplug.sh --tray` run exercised both themes at 480 × 440 on a private Xvfb display. It used a private D-Bus watcher, synthetic keyboard and mouse FIFOs, temporary preferences and a loopback receiver. The test compares the rendered header across editing, diagnostics and review, checks tab focus colors, and cancels full-keyboard consent before opening any device. With the mouse denied, Disconnect, Stop and review and Hide to tray all fit. The dark run restored access and disconnected while hidden. The light run hid and restored the degraded window, then stopped the session and returned to review.

| Private test window | Dark | Light |
| --- | --- | --- |
| Degraded input | [Dark](screenshots/tray/dark-degraded.png) | [Light](screenshots/tray/light-degraded.png) |
| Full keyboard consent | [Dark](screenshots/tray/dark-full-keyboard-warning.png) | [Light](screenshots/tray/light-full-keyboard-warning.png) |

**Measured with the same consumer source.** Both app and Linux lints were clean. All 55 app tests and the private demo passed with each library, the reviewed snapshot and the working tree. The tray run above used the snapshot only. In one separate `TIMED_TEST=1 tests/private.sh` run on that release build, Cancel test took focus during countdown. The loopback receiver measured 5.02 seconds to connect after arming, 30.00 seconds to close and no reconnect during the next 2.5 seconds. This exercised synthetic data only.

### Full device names

The old overlay shortened long names before drawing. The current `app/devices.blood` keeps the trimmed name and event suffix, falling back to “Input device” only when the name is empty. Device identity remains separate from the display label.

Blood 0.0.23 lays out ordinary button text on one line. The wrapping probe in `pkg/ui/slab/layout.blood` applies to flexible-height text and multiline fields. Plasma uses a native button for focus, activation and the complete accessible name. A decorative text node sizes the same stack to the wrapped label. Let the caller's layout grow vertically. The [tests](../examples/gallery/consumer_tests.blood) check the last line's hit area and compare the full UTF-8 bytes in Blood's semantic tree. The test formatter `Access.speak` replaces non-ASCII bytes with question marks, so its output alone cannot verify names with accents.

## Remaining work in priority order

**Inferred from the local source and [screenshots](screenshots/README.md).** These are recommendations. The sizes describe the scope of verification and changes, with no delivery dates implied.

| Priority | Constraint on an application today | Recommended mission and completion check |
| --- | --- | --- |
| First | A clean overlay still requires its matching local snapshot. Linux native linking still depends on staging. | **Medium, across both repositories.** Coordinate [adoption of the verified revision](#next-pin-for-input-overlay) with the overlay lead. Demonstrate the locked build and offline demo from a cold checkout. Retain the documented Linux staging until Blood supports a direct link. |
| Second | Input Overlay checks inventory revisions, but its picker still passes owned strings on each edit. | **Medium, consumer integration.** With the overlay lead, adopt the model-owned editor and single-canvas chart. Repeat the hotplug, cancellation and identity tests and measure filtering and running updates in the app. |
| Third | Stock Blood 0.0.25 leaves Linux accessibility disabled. The [private host](semantics.md#assistive-activation) supports a tested subset of actions. Private X11 measurements cannot establish physical screen latency. | **Large, native platform work.** Test text, selection, caret access and Orca output on the private host. Integrate bus readiness into the host wait set before considering default use. Compare frame delivery on a real compositor when a test display is available. |

Keep Haiwire's charcoal surfaces and minimal separators, Jawjack's lilac selection color and the independent focus outline. Use LinX for compact grouped controls and aligned status readouts. The [framework roadmap](PARITY.md) sets the interaction and completeness bar. Keep testing text wrapping and keyboard navigation at narrow widths. Further shrinking every hit target would make the short controls harder to use.

## Gallery and overlay measurements

The [idle audit](idle.md) separates idle wakeups, successful presentations and CPU use. It also covers static diagnostic tabs during background sampling. The [combined session report](sessions.md) measures the preceding control and layout changes. The measurements below describe earlier stages of development.

The [native gallery measurements](native.md) separate input to X11 pixels, GPU pass duration, presentation, resize and allocation costs. The earlier fake-shell layout measurements below cover a different part of the pipeline. The new keyboard outlines require no changes to the 0.2.0 API. This pass leaves the overlay dependency and the approved release process unchanged.

### Adaptive controls in local 0.2.0

**Measured on 2026-12-26.** [Before and after captures](screenshots/tightening/README.md) show the release builds in private Xvfb. The gallery now permits 480 × 470 windows. Below 680 points it narrows the sidebar, puts appearance help below the controls, stacks the session switches and gives the open picker the full pane width. A setting row's requested height is a minimum. The text sets its final height. The independent switch rail stays centered. Compact layout reduces the row minimum and the search field height.

**Filter and focus.** The [new control](api.md#searchable-device-lists) indexes 128 simulated device names on first visit. It draws at most four results with original device indices and a visible position range. The limit applies to rows. Pixel height varies with the text. Wrapped names can require more vertical space, so leave scrolling available in the parent. A query change starts at the first result. Rebuild the index after a device rescan. Check the identity again before capture.

For the gallery's [measured edit path](filtering.md), store a `ui.TextField` alongside `plasma.Search`. Create it with `plasma.filter_editor()` when opening a new session and forward native changes to `Search.apply_edit`. The original `search_select` callback still accepts a string. The overlay has since added filtered review through the string callback. Neither the model-owned editor nor the private AT-SPI experiment is part of a verified Git release.

The gallery moves focus from the trigger to the filter. For a long result list, one wheel handler stays on the panel. Treat `.Open` while already expanded as a request to focus the filter and leave the query and offset intact. Initialize the selection and results only when the panel was closed. Tab moves to the first visible option, Shift+Tab returns to the filter, and disabled controls stay out of the sequence. The wheel advances by one row per event. Arrow keys wrap. Page keys advance through results. Home and End jump while an option has focus. Enter picks and Escape cancels. Both restore the trigger. The host must still wire the effects. Blood exposes options as buttons. Native Linux screen-reader delivery remains blocked as described above.

**Measured in the earlier adaptive pass.** The independent overlay compatibility check passed 32 tests, built the native application and exercised the private offline demo. That revision of the app still used a cycle picker. It did not test search against live devices or verify a Git dependency.

### Tightening measurements

**Measured on 2026-12-26.** Both snapshots declare Plasma 0.2.0. The baseline is the unchanged local release behind the earlier [gallery captures](screenshots/README.md). The updated build includes searchable devices, adaptive settings and a persistent scroll container. Blood 0.0.23 release executables ran one at a time under the shared lock on Linux x86-64. The private Xvfb window was 820 × 486. No overlay rebuild was included in these timings.

| Median gallery cost | Before | After |
| --- | ---: | ---: |
| Startup to visible swatches | 297.88 ms | 281.37 ms |
| Idle CPU, percent of one logical core | 0.00% | 0.00% |
| Idle RSS | 157.23 MiB | 157.27 MiB |
| Idle PSS | 81.09 MiB | 81.21 MiB |
| Idle private memory | 60.66 MiB | 60.77 MiB |
| Executable bytes, one build each | 1,534,488 | 1,567,256 |

Six launch pairs alternated order after one warm-up per binary. The probe sampled the lilac and mint swatches every 2 ms. After one second to settle, each idle sample covered four seconds of process CPU ticks. RSS, PSS and private clean plus dirty memory came from Linux `smaps_rollup` at the end of each sample. The gallery loads the inventory on the first visit to Device picker.

**Inferred.** The startup ranges overlapped (278.10–340.21 ms before and 275.23–301.50 ms after). There is no clear launch regression. A CPU tick represents 0.25 percentage points, so smaller costs are unresolved. The executable grew by 32 KiB with the new control, Unicode filtering and example code. These samples do not measure peak memory while indexing or GPU time.

| Median update and layout cost | Before, µs | After, µs |
| --- | ---: | ---: |
| Exclusive selector | 35.28 | 37.36 |
| Setting rows | 37.31 | 40.39 |
| Picker, same 128-device inventory | 272.22 | 51.27 |
| Warning confirmation | 40.39 | 41.51 |
| Simulated session chart | 51.05 | 55.12 |

**Measured.** Each page used ten release runs with 20 warm-ups and 500 timed updates per run, using `ui.dispatch_with`, `Scene.step_with`, `FakeShell` and `OutlineText`. These costs cover application update, view construction and layout only. The original three-device picker took 46.11 µs. For the scale comparison a disposable copy of the original page took the same prebuilt 128 names as the updated gallery. Its original `select` rendered every row. This additional baseline ran separately after the alternating pairs. The new control renders the search field, range and at most four options. All the warmed redraw workloads recorded zero new Blood heap allocations.

**Measured separately.** Ten runs of 500 alternating `clavier` and `ÉDIT` edits, after 12 warm-ups each, took a median 2.44 µs per filter operation. This excludes field rendering and the initial inventory index. The first implementation allocated 64,250 times across 500 edits in a development run. The final run used 250 allocations totalling 18,000 bytes per 500 edits. The model keeps a lowercase copy of each name, trading retained memory proportional to the inventory for less repeated work.

**Measured tradeoff.** Small pages took between 1.13 and 4.07 µs more per update in the paired comparison. The picker now renders an editor, a range indicator and four options instead of three. At equal inventory size the updated picker uses about 81% less CPU time per view update. This is a layout measurement and excludes native frame delivery.

A second experiment ran ten rounds of four alternating variants with the same 500-update workloads. Only temporary builds had features removed. All figures below are measured median µs per update.

| Page | Original | Updated with fixed rows and plain column | Updated with adaptive rows and plain column | Final with scrolling |
| --- | ---: | ---: | ---: | ---: |
| Setting rows | 37.00 | 38.74 | 40.13 | 39.97 |
| Session chart with two settings | 50.85 | 52.46 | 54.92 | 54.97 |
| Exclusive selector | 35.72 | 36.67 | 36.34 | 36.69 |
| Confirmation | 40.73 | 40.71 | 42.26 | 41.43 |

**Inferred.** Measuring wrapped setting text accounts for part of the cost on the switch and session pages. Removing the scroll container did not produce a consistent gain. The remaining small differences include the responsive gallery layout and measurement noise. Their individual causes are unresolved. Keeping a stable scroll owner across the width breakpoint also fixed a reproducible loss of filter focus.

### Overlay controls in the gallery before tightening

**Measured locally on 2026-12-26.** The baseline is the saved local 0.2.0 gallery just before this control pass. It already had the indexed selector, disabled `switch_row`, a single-line selector and a confirmation dialog. Both release builds used Blood 0.0.23 on Linux x86-64 with the same 820 × 486 window and matching toolchain sources. These timings cover the gallery only.

**Native method.** A private Xvfb session shared an isolated graphics cache. After one uncounted launch per build, six pairs ran sequentially in alternating order. Startup measures process spawn to the first visible lilac and mint swatches, polled every 2 ms with X11. It excludes compilation. Each process settled on Appearance for one second before a four-second idle sample. Memory comes from `smaps_rollup` at the end of each sample. Private memory is private clean plus dirty pages. CPU uses process user and system ticks as a percentage of one logical core.

| Measured gallery cost | Baseline | Updated |
| --- | ---: | ---: |
| Median time to painted controls | 299.8 ms | 295.4 ms |
| Median idle CPU | 0.00% | 0.00% |
| Median idle RSS | 157.35 MiB | 157.25 MiB |
| Median idle PSS | 86.50 MiB | 86.52 MiB |
| Median idle private memory | 60.62 MiB | 60.68 MiB |
| Release executable, excluding shared libraries | 1,501,720 bytes | 1,534,488 bytes |

**Inferred.** The executable grew by 32 KiB. The launch ranges overlap and the private memory difference is smaller than the variation across runs. Neither establishes a material change. The CPU counter resolves 0.25 percentage points per sample. A zero median leaves smaller costs unresolved.

**Layout method.** Ten alternating release runs per build and page each used 20 warm-ups and 500 timed updates. The harness dispatched a synthetic timer message and stepped a Blood scene with `FakeShell` and `OutlineText`. Only the chart advances its sample history. The control examples redraw a stable state. Measurements cover update, view construction and layout. They exclude scheduling, host font shaping and GPU presentation. Native frame latency and physical device behavior remain unmeasured.

| Measured page | Median µs/update before | Median µs/update after | Blood heap allocations per 500 updates, before → after |
| --- | ---: | ---: | ---: |
| Three plugin versions | 49.16 | 35.03 | 1,500 → 0 |
| Switch rows | 52.74 | 36.85 | 1,500 → 0 |
| Expanded device list | 57.26 | 45.28 | 1,500 → 0 |
| Confirmation open | 54.65 | 39.50 | 2,000 → 0 |
| Running chart | 65.73 | 49.36 | 0 → 0 |

**Measured during development.** The first wrapping picker took 60.93 µs per update against a 57.80 µs baseline in a separate paired run. The final gallery reuses the sidebar list when the active page, theme, accent, icons, density and query are unchanged. Search editing remains live. The examples also store their snippet lines directly to avoid splitting text on each draw. The final picker workload includes longer labels and more lines than the baseline.

**Measured in private Xvfb.** In both Dark and Light, pointer input selected each plugin version, locked and unlocked the keyboard setting, picked a wrapped keyboard name, and exercised cancellation and acceptance. The locked row stayed unchanged after a click. The focused device retained its outline across both lines. The [scene tests](../examples/gallery/consumer_tests.blood) cover keyboard navigation, full accessible names, focus restoration, sidebar updates and warmed allocations. These checks use simulated data.

### Earlier gallery and overlay comparison

**Measured locally on 2026-12-26.** Both builds used Blood 0.0.23 on Linux x86-64 and the same Input Overlay application. The comparison starts with the earlier local 0.2.0 worktree, immediately before the denser layout, selector, confirmation dialog and chart changes. Each release was built one at a time from a temporary workspace. Both overlay builds used the working library and the existing compatibility calls. The installed overlay pin stayed at 0.1.0.

| Release executable | Earlier | Updated | Change |
| --- | ---: | ---: | ---: |
| Gallery | 1,481,240 bytes | 1,501,720 bytes | +20 KiB |
| Input Overlay | 1,702,424 bytes | 1,702,424 bytes | 0 |

The updated release builds took 3.67 s for the gallery and 4.20 s for the overlay. These are single `blood build --release` timings with warm toolchain caches, excluding workspace preparation. Executable sizes exclude shared libraries.

**Default windows.** Medians of three runs per application and revision under private Xvfb. Each revision used a fresh test home and graphics cache shared across its three rounds. Each window settled for two seconds per state. CPU is the process's user and system ticks over five seconds as a percentage of one logical core. Memory comes from Linux `smaps_rollup` at the end of that interval. Idle means Appearance or the disconnected demo. Active means the gallery's 450 ms synthetic timer or the overlay's offline demo. In each run the captured frames changed during activity.

| Application and state | CPU, earlier → updated | RSS, MiB | PSS, MiB |
| --- | ---: | ---: | ---: |
| Gallery idle | 0.0% → 0.0% | 159.6 → 157.4 | 73.1 → 106.8 |
| Gallery active | 3.98% → 2.40% | 162.3 → 159.4 | 88.2 → 107.5 |
| Overlay idle | 0.0% → 0.0% | 155.7 → 155.8 | 83.7 → 104.7 |
| Overlay active | 4.98% → 4.39% | 156.4 → 156.4 | 103.2 → 104.9 |

The gallery default shrank from 900 × 584 to 820 × 486. The overlay stayed at 480 × 440. A 0.0% median means the interval was below the CPU counter's resolution. RSS includes shared pages and PSS apportions them among processes. Active gallery PSS alone ranged from 67 to 147 MiB in the earlier runs.

**Matched windows.** A second series paired the two builds per application in one isolated display and cache, reversing order in the middle round. Each active window settled for 1.5 seconds after the first demo capture. These are medians of three five-second samples per build. Private memory sums `Private_Clean` and `Private_Dirty`.

| Active window | CPU, earlier → updated | Private, MiB | PSS, MiB |
| --- | ---: | ---: | ---: |
| Gallery, 910 × 590 | 2.99% → 2.80% | 96.89 → 96.38 | 108.08 → 107.50 |
| Overlay, 480 × 440 | 4.59% → 4.59% | 92.28 → 92.33 | 102.70 → 102.90 |

**Inferred.** At matched sizes, private memory changed by less than 1 MiB for both programs. The smaller gallery window likely contributed to the lower CPU readings at defaults. The matched gallery CPU difference is about one tick over five seconds, too small to establish a speedup.

**Measured in isolation.** At 820 × 486, a release harness ran 20 warm-up ticks and measured 500 more with `ui.dispatch_with`, `Scene.step_with`, `FakeShell` and `OutlineText`. Blood's heap counters recorded 2,500 allocations totaling 528,000 bytes before and zero after. The gallery now generates samples in a fixed array and uses indexed nodes for chart bars. The [regression test](../examples/gallery/consumer_tests.blood) checks for zero new allocations in this scope. The measurement excludes the native renderer, real font shaping, timer scheduling and the standalone overlay.

## Original 0.1.0 findings

| Need | What the consumer did with 0.1.0 |
| --- | --- |
| Three or more exclusive options | `choice` takes two labels. The three plugin versions use Plasma buttons and Blood selection metadata. |
| Disabled switch with value and detail | Switches become passive status and count rows while running. The model prevents edits. |
| Button sizing and emphasis | Buttons hug their content at height 27. Full-width actions and a warning variant are missing. The live confirmation uses Danger. |
| Device picker and long labels | Buttons cycle through devices. The app retains its device-name truncation. There is no picker, overflow tooltip or full-name disclosure. |
| Labelled fields, validation and alerts | Plasma supplies a style. Blood handles fields, labels, layout, warning text and validation feedback. |
| Confirmation and action layout | The app composes review screens and button groups with Blood rows and columns. |
| Panels, badges and semantic colors | The app uses Blood surfaces, Plasma status for mode and local mint and amber values. The fixed danger ink cannot be themed. |
| Graph, icon and resizing | The existing activity graph and mark use Blood canvas. The plot is fixed at 404 logical pixels when the window widens. |
| Window and linear resources | Blood owns the loop. The Linux host uses the app's two pre-existing `?Discard` bounds. |

**Scope.** Private Xvfb tests covered demo, device review without confirming real input, and synthetic WebSocket traffic to localhost. They do not establish physical input, OBS rendering, Wayland behavior or latency. The app remains disconnected at launch.

## Historical 0.1.0 overlay costs

**Measured locally.** Linux x86-64, Blood 0.0.23, one build or renderer at a time. The baseline is the Blood overlay saved before Plasma integration at `$HOME/git/blood-lab/projects/input-overlay/build/pre-plasma/release`. The lab's later `build/release` already uses Plasma. Release builds used fresh workspace directories and warm toolchain/package caches. New timings include the launcher's lock verification and workspace preparation.

| Measurement | Before | Plasma 0.1.0 |
| --- | ---: | ---: |
| Release wall time, seconds | 4.13, 4.57, 4.35 | 4.31, 4.39, 5.52 |
| Median wall time | 4.35 s | 4.39 s |
| Executable, excluding shared libraries | 1,690,136 bytes | 1,698,328 bytes |
| Median idle PSS | 144.1 MiB | 143.6 MiB |
| Median idle RSS | 208.1 MiB | 206.8 MiB |

The overlay's `tests/compare.sh` took three paired samples from Linux `smaps_rollup` in disconnected demo windows. Each process used a fresh graphics cache, settled for three seconds and ran ten more seconds before measurement. A preliminary shared-cache run was excluded because the second process could reuse the first renderer's work.

**Inferred.** The executable grew by 8 KiB. With three samples, treat the build time and memory as similar. These measurements do not support a speed or memory advantage.
