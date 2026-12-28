# Accessibility semantics

[Public API](api.md#accessible-fields-and-checks) · [Live announcements](api.md#live-announcements) · [Milestone tracker](PROGRESS.md) · [Audit](PARITY.md#12-accessible-controls-and-screen-readers)

**Measured on 2026-12-26.** The local Plasma 0.2.0 gallery on Blood 0.0.24 now offers [Linux screen-reader access](api.md#optional-linux-screen-reader-bridge) through `./run.sh --accessible`. The ordinary gallery and both consumers keep their existing dependencies. Stock Blood still reports `CAP_A11Y=0`. The earlier diagnostic results below describe how this package was developed.

## Linux package verification

**Measured on 2026-12-26 with Blood 0.0.24.** The [accessible gallery](../examples/accessible/main.blood) uses the same gallery model, views and handlers. The [Linux adapter](../linux/atspi/) is a separate local workspace package. The app grants native access explicitly. The SDK retains its 64-byte node and its disabled Linux capability. The temporary Linux workspace still supplies wgpu-native and the matching public C headers. The previous experiment's SDK patch, private 72-byte record and replacement event loop are retired.

### How the package works

- The [Blood side](../linux/atspi/bridge.blood) calls `pack_full` on attachment and `pack_update` for subsequent committed diffs. Reusable buffers hold nodes, removed IDs, text and parallel description IDs. A field splits its name from its help or error only when the declaration path and complete UTF-8 label match the visible siblings. Other fields keep their names. Caret and selection publication also runs on paint-only changes.
- The [host](../linux/atspi/host.c) shares an application root, UI-thread GLib context and epoll descriptor. Each window has its own one-shot Blood watch and distinct frame and node table. GLib retains context ownership across the blocking wait so its D-Bus thread can wake the window. There is no periodic bridge tick. The host resolves X11 origin on demand for screen-space requests. Querying display geometry every idle turn initially cost 63 intercepted heap calls in one five-second sample. The final idle intervals below had none.
- The host watches the session's `org.a11y.Bus` or an explicitly configured AT-SPI address. Without either bus environment variable the adapter stays inactive. Discovery is asynchronous. An unavailable registry suspends export. A failed connection retries with backoff from 250 ms to 30 seconds. These are configured bounds. A user interface still runs offline. Reconnection publishes current state without replaying obsolete notifications.
- **Measured failure and fix.** The old diagnostic gallery stayed alive after the private bus died but disappeared from an independent reader. Reconnecting while retaining the old ATK root left invalid parent links. Recreating the root, frames and child objects and exporting a full snapshot restored traversal. This works on an idle scene, without requiring another input event.

### External checks

The [platform suite](../scripts/native/atspi/platform_checks.py) restricts service activation to a private session, starts test-owned services and closes the processes after each run. All results below use a release build. Desktop services and the user's settings were outside the test.

| Condition | Measured result |
| --- | --- |
| Missing configured bus, then registry loss and complete bus loss | XTest changed pages while offline. Independent readers found the same 67-node Switch tree, including parent links, indices, names, roles and focus, after both restarts in the same gallery process. |
| Late session service | With no explicit address the gallery accepted input before the service started and exposed that page when the service appeared. |
| Two X11 windows | Identical control IDs operated independent counters. After closing First, Second moved to index zero and still accepted an assistive click. Both windows closed cleanly. The two-window fixture alternates bounded waits solely for this test. |
| Private KWin Wayland, 1280 × 1024 at 1×, no X display | The external client saw an 820 × 486 window and Add item at (193, 115), 70 × 27. It checked containment and the resulting counter change. Screen positions returned the unavailable coordinate sentinel while widths and heights remained available. |
| Private Xvfb, 1280 × 1024 at 96 dpi and 1× | Both [dark](screenshots/bridge/dark-switches.png) and [light](screenshots/bridge/light-switches.png) passed 25 checkpoints each, plus AT-SPI-only actions before XTest. [Orca](#window-lifecycle-and-orca-speech) passed nine speech intervals per theme. The checked Session active switch retained focus while Keyboard was disabled. Validation was spoken once. |

**Limits.** These checks cover the opt-in Linux package and the displayed control contracts. Orca speech ran on private X11. The Wayland check used a separate libatspi client. Real desktop combinations, fractional display scaling, assistive text editing and IME preedit remain unverified. The [slider reader](slider.md#linux-slider-reader) adds private X11 checks for the Slider role and range. The [later Toggle check](toggle.md) verifies pressed-state speech through the optional bridge on private X11. Global positions are unavailable on Wayland. The stock Blood capability remains off. Apps using only the core package retain visible feedback and normal keyboard behavior.

### Cost of the optional host

**Measured in private Xvfb at 1×.** The [raw idle intervals](atspi-package.csv) alternated three fresh launches of each build. Each measured the 820 × 486 Appearance page for five seconds after registration and 1.2 seconds of settling. The no-bus run used one launch. No speech service was running. Values are medians per condition. CPU is a percentage of one core. RSS covers the application process.

| Release | File bytes | CPU | Main thread | RSS, KiB | Timed poll returns/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous diagnostic host | 1,608,144 | 0.00590% | 0.00223% | 235,116 | 0.60 |
| Opt-in package | 1,604,112 | 0.00716% | 0.00315% | 235,308 | 0.60 |
| Same package without either bus | 1,604,112 | 0.00510% | 0.00144% | 233,244 | 0.60 |

All seven intervals recorded zero presentations, failures and intercepted glibc heap calls. **Measured** CPU rose by 0.00126 percentage points and RSS by 192 KiB versus the diagnostic host. **Inferred** some extra work is consistent with the independent service monitor and one-shot watch. The samples cannot establish causality or long-run drift. The default release stayed at 1,587,664 bytes. Its direct ELF dependencies omit ATK, ATK Bridge, GLib, GIO and GObject. The optional release adds 16,448 executable bytes over that baseline. This excludes the shared libraries. The local SHA-256 prefixes were `582568605bd2` for the diagnostic build, `cdd33b5e15c1` for the opt-in package and `3f756853a7bd` for the plain release.

**Measured active updates.** The [edit probe](../scripts/native/atspi/updates.blood) alternated empty and valid names on the gallery field. One process ran four blocks of 1,000 edits with 20 warm-ups apiece in off, on, on, off order. The means were 42.933, 63.723, 66.393 and 43.519 µs/edit. Median block means were 43.226 µs for the scene alone and 65.058 µs with publication, a 21.832 µs increase. Each block measured zero Blood heap allocations. The connected path includes packing, field description checks and ATK tree updates. It excludes native allocation counts, GLib dispatch, reader and speech work, the GPU and presentation. Native strings and objects can allocate during updates.

**Measured checks.** Blood check and five lints passed. All 72 gallery tests, 67 isolated Input Overlay tests and its private offline demo passed. The working-tree core source digest stayed at `230a848f588e79e5744f183339d02226dc5433356dc44c63e4ae125902199daf`. The separate Git dependency test checked the earlier committed core at `4e9fd11a471a`. It cannot verify the uncommitted optional package.

## Scene contracts

The [public control tests](../examples/gallery/semantics_tests.blood) exercise the reusable view functions alongside the existing [consumer suite](../examples/gallery/consumer_tests.blood). The theme matrix covers dark, light and high contrast at regular and compact density. [Palette tests](../examples/gallery/state_tests.blood) check text, focus and selection contrast across the built-in accents. These are color and scene checks. Native captures below use default density.

| Control | What the checks establish | Limit or convention |
| --- | --- | --- |
| `button`, `button_with`, `actions` | Named buttons support keyboard activation. Disabled buttons stay visible and skip input. Cancel precedes confirmation. | Applications own the action. |
| `choice`, `segments`, `nav_button` | Selected buttons retain names, positions or [shortcut hints](../examples/gallery/keyboard_tests.blood). Disabled keyboard targets are skipped. | Selectable buttons do not implement the Radio Group contract. |
| `setting`, `setting_row`, `switch_row` | The control is a named switch. Its checked flag, disabled flag and detail survive redraw. The painted track and repeated caption are decorative. | An unchecked switch has a clear checked flag. |
| `checkbox`, `checkbox_with` | [State tests](../examples/gallery/checkbox_tests.blood) cover a dash, tick and empty box, Space, Enter, pointer release, Tab skipping, disabled activation and a stable name. The gallery parent tracks both enabled children. | Blood uses a switch role. A clear checked flag plus the value `mixed` means indeterminate. The ordinary off state has the value `unchecked`. A native checkbox role is still a separate gap. |
| `field` | [Paired fields](../examples/gallery/field_tests.blood) retain their own help or error, editor contents and placeholder. Corrections, note-only changes, UTF-8 bytes, empty notes and removal of a focused field are covered. | The label and note share the accessible name. The app chooses the next focus target after removal. A caller using `field_style` alone must supply its own accessible name. |
| `status`, `notice`, `rule` | A readable status label, notice heading and body remain in the tree. The passive dot, stripe and divider add no nodes. | Dynamic announcements require the owner to pass the changed text to its live region. |
| `picker`, `select`, `search_select`, `search_select_editor` | Previous and Next include the group name. Expanded triggers, selected positions, a named filter field, [filtered focus](../examples/gallery/adaptive_tests.blood) and complete UTF-8 item names are checked. | The inline picker uses buttons and a field. Popup links and dedicated combobox semantics remain in Search and selection. |
| `focus_trap`, `confirmation` | [Focus tests](../examples/gallery/focus_tests.blood) verify a titled dialog, heading, background isolation, dismissal and focus return. | Blood carries the panel title in the dialog value. Dedicated alert semantics and description links remain open. |
| `activity` | A label and visible text give the current value, sample count and peak. The decorative bars are omitted in both drawing paths. | There is no general chart navigation contract yet. |

**SDK dependency.** In the locked Blood source at `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`, `pkg/ui/view.blood` uses the field label as the empty placeholder. The committed `Sem` structure in `pkg/ui/a11y.blood` has no description relation. Calling `describe` with the error would replace the semantic value. The [field helper](../plasma/forms.blood) checks the immediate field mark and extends its name over the note bytes in the declaration buffer. The error prefix and body use a single text node. If the SDK layout check fails the visible note remains. Rerun the paired field tests on any SDK change. This fallback does not create a native described-by relation.

**Announcement lifecycle.** The [gallery loop](../examples/gallery/main.blood) observes committed updates outside draw. [Tests](../examples/gallery/announcement_tests.blood) cover replacements, changes of priority, repeated updates, clearing and a headless host. New long messages may allocate once for retention. No retry is scheduled after a failed post.

## External client

**Measured in a private session.** The [stock probe](../scripts/native/check-a11y) reported D-Bus headers present, capability zero and the dormant adapter sending a session-bus `sii` signal. The [ATK adapter](../linux/atspi/tree.h) translates the mixed convention to ATK indeterminate and uses ATK's priority-aware notification signal. The release gallery has no direct ATK, ATK Bridge, GLib or GObject dependency according to `readelf -d`.

In the initial run, the [external libatspi client](../scripts/native/atspi/client.py) passed 13 checkpoints on a separate accessibility bus. It observed all of the following through the host boundary.

- Focus, locking, filtered selection and removal still passed. The accented device name remained intact.
- Select all was focused and indeterminate, then checked without the indeterminate bit after Space. Protected files remained disabled.
- The focused entry's name changed from help to error and back on correction. Another invalid edit did not repeat the announcement. The entry disappeared after navigation.
- It received one assertive “Enter a source name.” and two polite updates, “Connected” then “Connecting”. A second GIO connection saw `Announcement`, `ChildrenChanged` and `StateChanged` with signature `siiva{sv}`.

## Assistive activation

The host uses the SDK’s existing input queue. [Bridge.open](../linux/atspi/bridge.blood) binds the current window handle to its adapter. Enabled buttons and switches offer a click action. The adapter checks the index, enabled state and live host before posting `UI_EV_A11Y_ACTION` with `UI_A11Y_ACT_PRESS` and the two halves of the control ID. Blood reconstructs the ID in `pkg/ui/window/core.blood`. The normal dispatcher in `pkg/ui/step.blood` looks up the current control. Removing a node clears its host handle before detaching it.

The [client](../scripts/native/atspi/client.py) runs this part before starting the XTest driver. It uses names, roles, state and actions from the accessibility bus. The later keyboard and pointer checks still use XTest.

**Measured in the isolated action trial.** The client opened Button and invoked the disabled Unavailable button and an invalid action index on Add item. ATK reported success for both calls even though the disabled control advertised zero actions. The visible count stayed at zero. A single valid press raised the count to one. The client moved to Confirmation, retried the removed Add item object and opened the review dialog. Only Cancel and Start test were reachable. A request through the old background handle left that set unchanged. The client cancelled and returned to Button, where the count was still one. The test checks both results and the resulting accessible tree because the bus acknowledgement alone is insufficient.

## Unicode field access

**Measured in private Xvfb on 2026-12-26.** The [external client](../scripts/native/atspi/client.py) passed all 22 checkpoints in each theme, including 13 focused-field and focus-transition checkpoints. Both runs also passed the assistive activation checks before the XTest driver started. The test-owned clipboard supplied the pasted fixture. An independent GIO connection observed `TextChanged`, `TextSelectionChanged` and `TextCaretMoved` with the standard `siiva{sv}` event signature. The client received the original single validation alert and two status announcements.

| Operation | External result |
|---|---|
| Clear the source name | The empty value had zero characters and caret offset zero. Placeholder and validation text stayed out of the value. |
| Paste `Aé🚀éZ` | The client read six Unicode scalars from eleven UTF-8 bytes, with the caret at six. The final accent is a combining mark. |
| Select forward | The half-open range [1, 3) returned `é🚀` and the caret was at three. |
| Replace the selection with `q` | The client saw deletion of two characters at one, then insertion of one at one. The unchanged suffix stayed intact. |
| Select backward by two graphemes from the end | The half-open range [2, 5) returned `éZ` with the caret at two. |
| Blur, refocus, move Right at the end | Blur cleared the selection and exposed no active caret. Refocus restored the caret at five. A redundant Right produced no text, caret or selection event. |
| Leave the page | The old entry became defunct and the client could no longer retrieve its text. |

**Measured host boundary.** In Blood 0.0.24, `pkg/ui/a11y.blood` sends a 64-byte `UiA11yNode` with UTF-8 label and value slices. Neither caret nor anchor is present. A selection-only change can leave the semantic tree untouched. The [publisher](../linux/atspi/bridge.blood) reads the focused field after presentation and skips identical field, value and selection snapshots. The [entry adapter](../linux/atspi/entry.h) translates byte offsets to character indices and emits the changed portion of a replacement. Only entry nodes advertise Text. The [native tests](../scripts/native/atspi/entry_test.c) reject stale IDs, out-of-bounds positions and offsets inside multibyte characters. They also verify that a retained field handle loses its contents if its ID is reused for a button.

**Visual gap.** In the [dark](screenshots/bridge/dark-selection.png) and [light](screenshots/bridge/light-selection.png) captures the rocket appears as a box. Libatspi returned U+1F680 for the same position. Fontconfig listed Symbola, Noto Emoji and Noto Color Emoji as covering it. Blood's Linux text renderer in `pkg/ui/linux/text_linux.c` chooses a single fallback face, preferring DejaVu Sans. **Inferred** from the captures and renderer source, fallback coverage needs a separate investigation. The test keeps the failing glyph visible.

**Field limits.** The reader covers committed single-line text, including empty values. It does not implement assistive editing, word or line navigation, character geometry or IME preedit. The [platform suite](#external-checks) now covers multiple windows.

## Idle with the accessibility bus

The event-driven diagnostic version combined the GLib descriptors and nearest deadline with the existing display and wake pipe inside the temporary SDK. The [current host](../linux/atspi/host.c) instead registers a public one-shot Blood fd watch. The application retains its two-second idle deadline.

**Measured on 2026-12-26.** The [nine samples](atspi-idle.csv) used a fresh process for each five-second interval, three per condition, under the shared Blood lock. The scene was the static Appearance page in an 820 × 486 release gallery on private Xvfb at 1×. With the bus connected, the runner confirmed that the gallery registered before measuring. The disconnected condition started without a D-Bus session or AT-SPI address. This is a startup check. The later [platform tests](#external-checks) exercise recovery.

| Median per condition | Blocking poll returns/s | CPU as % of one core | Main thread % | RSS in KiB | Presents | Intercepted heap calls |
|---|---:|---:|---:|---:|---:|---:|
| Original 8 ms timeout with text support | 123.7949 | 0.30233 | 0.29884 | 234,908 | 0 | 0 |
| Event-driven, connected | 0.6000 | 0.00601 | 0.00250 | 235,028 | 0 | 0 |
| Event-driven, no bus | 0.6000 | 0.00529 | 0.00150 | 233,328 | 0 | 0 |

The [runner](../scripts/native/idle/check.py) reads the process CPU clock, the main thread's scheduler time and RSS. The [interposer](../scripts/native/idle/count.c) counts blocking main-thread polls containing at least two descriptors, surface presentations and failures. Every counted poll return in these intervals was a timeout. No interval recorded a successful or failed presentation. The glibc-only probe checks for activity at startup, then counts successful nonempty `malloc`, `calloc` and `realloc` calls across threads. No intercepted calls or bytes occurred during the idle intervals. Other allocators, GPU memory and total scheduler wakeups are outside this measurement. The connected median RSS was 120 KiB higher after the change. These short runs do not establish a sustained memory trend.

**Measured build boundary.** Both diagnostic builds were 1,604,048 bytes. The earlier periodic binary is an uncommitted test baseline. The final version also clears retired field handles on role changes. The ordinary gallery was 1,587,664 bytes with no direct ATK, ATK Bridge, GLib, GObject or AT-SPI dependency. Its separate three-second idle check saw zero presentations. The stock probe still reported `CAP_A11Y=0`. Workspace check, lint for Plasma and both examples, all 72 standard gallery tests and the private native tests passed. The staged changes do not turn on screen-reader support in consumer builds.

## Window lifecycle and Orca speech

**Measured on 2026-12-26.** The private gallery ran on Xvfb at 1280 × 1024, 96 dpi, 1×. [Dark](screenshots/bridge/dark-validation.png) and [light](screenshots/bridge/light-validation.png) captures show the focused invalid field. The gallery used the same application messages and validation rules in both runs.

### What the reader caught

The earlier bus test correctly counted one assertive notification. Orca 50.3 sent the error to the synthesizer twice. It spoke “Enter a source name.” and then the updated name “Source name, Error: Enter a source name.” The changed name and the live notification independently triggered speech. The initial name notification also repeated the newly focused device filter. A mixed checkbox generated both “partially checked” and “mixed”.

The [field publisher](../linux/atspi/bridge.blood) keeps “Source name” stable and links the field to its visible help or error with an AT-SPI described-by relation. Changing the note retargets the relation. Only the live notification announces the new validation error. The [adapter](../linux/atspi/tree.h) announces name changes on attached nodes and represents the mixed state once. A focused field still exposes its exact current text, caret and selection.

**Historical ABI boundary.** The prototype extended the 64-byte node to 72 bytes to store a description target. The [current package](#how-the-package-works) carries the ID alongside the stock node. The SDK, release gallery, core library and consumer pins retain their original layouts.

### Evidence

- The [external client](../scripts/native/atspi/client.py) verified activation, deactivation, destruction and removal from the desktop registry. It moved the window from (0, 0) to (71, 49) and resized it from 820 × 486 to 880 × 540. The Keyboard row kept its window origin (193, 96) and grew from 611 to 671 pixels wide. The client checked both coordinate spaces and hit boundaries. Blur cleared focus. Returning restored the active state. An assistive focus request on Keyboard preserved the checked value.
- A [fresh libatspi process](../scripts/native/atspi/reconnect.py) connected at four checkpoints per theme. Its traversal matched the existing reader for a modal dialog, the moved window, the filtered picker and the committed selection. Both verified parent links, sibling indices, names, roles and focus. Each fresh process exited before input resumed.
- The [native tests](../scripts/native/atspi/entry_test.c) checked nested bounds at 2×, insertion before a surviving sibling, a full permutation, reparenting with the focused ID intact, retirement and image, radio and embedded roles. The [component adapter](../linux/atspi/component.h) composes parent-relative bounds before scaling. The 2× case is a numeric test. Native captures used 1×.
- The [private reader](../scripts/native/atspi/reader) ran Orca 50.3 with Speech Dispatcher 0.12.1 and eSpeak NG 1.52.0. It used its own session, socket, settings and ALSA file sink backed by a null device. The [speech assertions](../scripts/native/atspi/speech.py) checked commands sent to the synthesis module and nonzero PCM in nine input intervals per theme. They checked focus, mixed and checked states, help, an invalid edit, another invalid edit and status changes. Each run had one spoken validation error, one filter name and one mixed state. Interval bytes can include other speech such as key echo. They do not measure speech latency or intelligibility. The test deletes the audio on exit.

**Scope of this earlier check.** Reconnecting a reader left the registry running. The [package checks](#external-checks) cover replacement of the registry and accessibility bus independently.

### Lifecycle cost

**Measured under private Xvfb.** The [raw intervals](atspi-lifecycle.csv) alternate the previous event-driven release and the new diagnostic release, with three fresh launches per build. The idle probe verified registration with libatspi and waited 1.2 seconds before sampling the static Appearance page for five seconds. The separate missing-bus run used one launch. The speech reader and synthesizer were off during these measurements.

| Gallery process | CPU, one core | Resident memory | Timed poll returns/s |
| --- | ---: | ---: | ---: |
| Previous diagnostic, median | 0.00641% | 234,988 KiB | 0.60 |
| New diagnostic, median | 0.00632% | 235,136 KiB | 0.60 |
| New diagnostic without bus, single sample | 0.00532% | 233,336 KiB | 0.60 |

All seven intervals recorded zero presentations, presentation failures and intercepted glibc heap calls. This covers idle time only. The measurements exclude GPU memory, speech processes and active tree updates. The short samples cannot establish a sustained CPU or memory change. The diagnostic release grew by 4,096 bytes from 1,604,048 to 1,608,144. The prior local executable had SHA-256 prefix `a8f16f308600` and the new one `582568605bd2`. Neither diagnostic executable is a published package.

**Measured verification.** Blood check, the three lints, 72 gallery tests, 67 isolated Input Overlay tests and its private offline demo passed. The stock capability probe reproduced the disabled Linux path. The public Plasma source digest stayed at `230a848f588e79e5744f183339d02226dc5433356dc44c63e4ae125902199daf` using `(cd plasma && sha256sum *.blood | sha256sum)`. Consumer checks exercise that source without any diagnostic extensions.

## Gallery captures

**Measured in private Xvfb.** These are full 820 × 486 gallery windows on a 1280 × 1024 display at 96 dpi and 1× scale. The [driver](../scripts/native/idle/check.py) resets each example, checks keyboard focus and state colors and closes the test window. Select all starts mixed. Space selects both enabled rows, Enter clears them and Tab reaches each option. In Text field, clear the name and type a character to restore help. In Status, activate Next state to request a polite update.

| Example | Dark before | Dark after | Light before | Light after |
| --- | --- | --- | --- | --- |
| Checkbox | [![dark checkbox before](screenshots/semantics/before/dark-checkbox.png)](screenshots/semantics/before/dark-checkbox.png) | [![dark checkbox after](screenshots/semantics/after/dark-checkbox.png)](screenshots/semantics/after/dark-checkbox.png) | [![light checkbox before](screenshots/semantics/before/light-checkbox.png)](screenshots/semantics/before/light-checkbox.png) | [![light checkbox after](screenshots/semantics/after/light-checkbox.png)](screenshots/semantics/after/light-checkbox.png) |
| Field | [![dark field before](screenshots/semantics/before/dark-field.png)](screenshots/semantics/before/dark-field.png) | [![dark field after](screenshots/semantics/after/dark-field.png)](screenshots/semantics/after/dark-field.png) | [![light field before](screenshots/semantics/before/light-field.png)](screenshots/semantics/before/light-field.png) | [![light field after](screenshots/semantics/after/light-field.png)](screenshots/semantics/after/light-field.png) |
| Status | [![dark status before](screenshots/semantics/before/dark-status.png)](screenshots/semantics/before/dark-status.png) | [![dark status after](screenshots/semantics/after/dark-status.png)](screenshots/semantics/after/dark-status.png) | [![light status before](screenshots/semantics/before/light-status.png)](screenshots/semantics/before/light-status.png) | [![light status after](screenshots/semantics/after/light-status.png)](screenshots/semantics/after/light-status.png) |

## Performance

**Measured in release builds.** Each [paired update series](semantics-updates.csv) alternated execution order over five pairs of processes. Each process ran 20 warm-ups and 1,000 timed updates per example. The [probe](../scripts/native/semantics.blood) dispatches the same messages into an 820 × 486 scene and steps it with FakeShell and OutlineText. The updated gallery includes the live region decision. The baseline predates that API and omits those calls. Times below are medians of the per-process means. The heap counters measure Blood allocations. The results exclude the OS, AT-SPI, text editor input routing, rendering and GPU latency.

| Example | Before, µs/update | After, µs/update | Before → after, allocated bytes per 1,000 updates |
| --- | ---: | ---: | ---: |
| Toggle Hidden files | 37.268 | 43.674 | 0 → 0 |
| Alternate empty name and demo | 37.818 | 38.475 | 32,000 → 0 |
| Cycle connection state | 36.561 | 37.657 | 0 → 0 |

**Measured with the original gallery held constant.** A second series used the same original examples and dispatch code with each library. Checkbox took 37.455 → 36.761 µs, field 38.279 → 37.845 µs and status 36.371 → 36.348 µs. The original field allocated 500 times per 1,000 updates. Using the updated library removed all 500 allocations. All updated paths in both series recorded zero measured heap allocations after warm-up.

**Inferred.** The main extra cost comes from the expanded gallery example. The checkbox preview now draws four rows, a divider and a longer code sample and recomputes selection. The original one-row example showed no comparable slowdown with the new library. The field and status pages also changed their snippets or feedback logic. The small time differences do not isolate an individual instruction or predict a frame rate.

**Measured at idle.** The [raw samples](semantics-idle.csv) cover one three-second interval each on Appearance and the three examples in both themes, seven intervals per build. The field was blurred after correction so caret animation was excluded. Across roughly 21 seconds per build, [WGPU counters](../scripts/native/idle/count.c) saw zero presentations, zero failures and eight timed poll returns on each build. Median process CPU as a percentage of one core was 0.01081% before and 0.01008% after. Median RSS was 232,092 KiB before and 231,772 KiB after. Both release executables were 1,542,608 bytes. These short samples establish idle behavior only. The diagnostic AT-SPI host is excluded.

## Repeat locally

**Measured during the earlier scene pass.** Blood check, both lints, the normal gallery build, all 60 gallery tests and all 67 tests in the isolated overlay copy passed. The private overlay demo passed. The consumer's manifest checksums, lock and verified Plasma files matched before and after. Its pinned copy still predates these changes.

Use the [Linux prerequisites](native.md#repeat-locally) and the [private AT-SPI setup](filtering.md#linux-screen-reader-boundary). The optional host needs ATK 2.50 or newer, ATK Bridge, GIO and the SDK headers. The Wayland test also needs KWin. The idle allocation probes require glibc. The dark and light checks save switch, field selection and validation captures. The optional speech run requires Orca, Speech Dispatcher with its eSpeak NG output module and ALSA file and null plugins. The test uses the installed English speech and log formats. It refuses to replace an existing Orca instance. Omit `env PLASMA_ORCA=1` for the bus and geometry checks alone. Run the client without a theme argument to skip capture. These commands reproduce the current side of the comparison. The original uncommitted baseline has no Git revision.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" blood check
flock --close "$lock" blood lint plasma
flock --close "$lock" blood lint examples/gallery
flock --close "$lock" ./run.sh --test
flock --close "$lock" ./run.sh --build
flock --close "$lock" scripts/native/build semantics
flock --close "$lock" build/native/semantics
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --semantics build/native/semantics-captures --seconds 3
flock --close "$lock" scripts/native/check-a11y
flock --close "$lock" ./run.sh --accessible --build
flock --close "$lock" scripts/native/build windows
flock --close "$lock" scripts/native/atspi/platform
flock --close "$lock" scripts/native/build updates
flock --close "$lock" scripts/native/atspi/check updates
flock --close "$lock" env PLASMA_ORCA=1 scripts/native/atspi/check dark
flock --close "$lock" env PLASMA_ORCA=1 scripts/native/atspi/check light
flock --close "$lock" scripts/native/idle/run --bridge --gallery build/native/accessible --home-only --seconds 5
flock --close "$lock" scripts/native/idle/run --no-bus --gallery build/native/accessible --home-only --seconds 5
flock --close "$lock" ./scripts/test-overlay
```
