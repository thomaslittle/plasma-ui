# Theme resolution

## Contrast by palette

**Measured from the built-in color values, 2026-12-28.** Each cell gives the lowest contrast ratio across Lilac, Blue, Mint, Amber and Rose for one mode. The last column is the minimum used by the [gallery assertions](../examples/gallery/state_tests.blood). For example, accent text on a hovered light control has a minimum ratio of 4.76 to 1.

| Foreground / background | Dark | Light | High contrast | Minimum |
| --- | ---: | ---: | ---: | ---: |
| `text` / `surface` | 16.00 | 17.74 | 19.91 | 4.5 |
| `muted` / `control` | 6.61 | 5.43 | 12.52 | 4.5 |
| `accent` / `hover` | 5.82 | 4.76 | 7.72 | 4.5 |
| `active_thumb` / `accent` | 7.67 | 6.17 | 11.15 | 4.5 |
| `warning_text` / `warning` | 9.72 | 6.54 | 12.56 | 4.5 |
| `danger_text` / `danger_fill` | 4.99 | 4.99 | 4.99 | 4.5 |
| `focus` / `surface` | 12.18 | 6.14 | 12.94 | 3.0 |
| `focus` / `hover` | 9.08 | 4.74 | 9.46 | 3.0 |
| `thumb` / `track` | 4.19 | 4.61 | 8.19 | 3.0 |

Run `python3 scripts/check-contrast-table` from the checkout. The [checker](../scripts/check-contrast-table) reads the [base palettes](../plasma/controls.blood) and [accent overrides](../plasma/theme.blood). It linearizes sRGB, computes relative luminance and divides the lighter luminance plus 0.05 by the darker plus 0.05. It compares unrounded values with the limits before printing two decimal places.

These 135 comparisons cover opaque token pairs. Transparency, antialiasing, custom colors and the surrounding pixels can change a rendered control. Inspect those states separately. Density changes spacing and leaves these colors alone.

## Preference and scope checks

[Theme](../plasma/theme.blood) is a value containing the requested mode, accent and density. The default is Dark, Lilac and Regular. A saved choice supplies the root. Each scoped override replaces only its specified axes, including an explicit return to System. Passing a scoped value to a subtree leaves the parent and other siblings unchanged.

Explicit modes take precedence over the desktop. In System mode, a high contrast preference selects Plasma's high-contrast dark palette. Otherwise a light desktop selects Light. A dark, missing or unspecified scheme uses Dark. This fallback never replaces the saved System choice. Unknown desktop values count as unspecified.

**Measured on Blood 0.0.24.** The [preference tests](../examples/gallery/theme_tests.blood) passed in the initial 75-test gallery suite. All 40 combinations of four modes, five accents and two densities round-tripped. Seven invalid codes were rejected. Twenty combinations of system scheme and contrast inputs covered unknown and extreme values. Nested overrides retained independent sibling and parent values. The desktop monitor and file store belong to the host application.

## Linux gallery

The [ordinary gallery](../examples/gallery/main.blood) and [accessible gallery](../examples/accessible/main.blood) share the same [appearance loop](../examples/gallery/appearance.blood). Select System to follow the desktop. Left and Right move focus and selection together. The bottom row can display its own light or dark palette. Inherit restores the parent theme. The row keeps the selected accent and density, and its override lasts only for this session.

The [Linux host](../examples/gallery/appearance_linux.c) reads the Settings portal's `org.freedesktop.appearance` namespace with `ReadAll` and handles `SettingChanged`. The installed interface defines unsigned `color-scheme` values 0, 1 and 2 for unspecified, dark and light, and `contrast` 1 for higher contrast. Other keys are ignored. A desktop accent never overwrites the user's choice. Blood's Linux window API sets the clear color and native tint. The gallery supplies appearance detection separately.

The adapter uses libsystemd's sd-bus interface when its headers are available at build time. Blood links it through the gallery's optional dependency. Only System opens a connection. The handler watches the session descriptor with an epoll descriptor and a one-shot Blood watch. It drains at most 32 messages per turn, rearms after dispatch and respects the bus deadline. It drops the watch in a fixed mode. A portal restart triggers a fresh read. Missing headers, missing session address, unavailable service and unknown settings fall back to dark. After full session-bus loss, reselect System or restart the gallery. The tests cover portal service loss within a running session bus.

The gallery writes only a changed choice, accent or density to `$XDG_CONFIG_HOME/plasma-ui-gallery/appearance` or `$HOME/.config/plasma-ui-gallery/appearance` when the XDG path is absent or relative. It replaces the file via a private temporary file in the same directory. A malformed setting falls back to defaults without writing at launch. If a write fails, the selection remains active in memory and the Appearance page shows a warning. No preference file, portal grant or new dependency is required by `plasma` or its consumers.

## Private interaction checks

**Measured in private Xvfb at 1280 × 1024, 96 dpi and 1×.** The [native runner](../scripts/native/theme/check.py) owns the session bus, test portal, home directory and input. It uses the actual gallery executable, XTest, an external AT-SPI reader and intercepted presentation counts. The portal is a controlled implementation of the desktop interface. No preferences on the user's desktop were read or changed.

- Keyboard activation selected System. Light, dark and high contrast updates kept focus and selection on System. Ten identical appearance signals and one unrelated setting caused zero further presentations. The settings file's modification time stayed unchanged across desktop changes.
- Losing the portal reverted to dark and reclaiming it restored light. Explicit mode ignored desktop changes. The [scoped example](screenshots/theme/scoped.png) verified light controls in a dark window.
- A new process restored System, Mint and Compact while the local override reset to Inherit. The ordinary launcher also restored a saved light preference and stayed usable with invalid and unwritable storage.
- The first minimum-size layout placed the preview outside the focusable area. The revised layout [fits at 480 × 470](screenshots/theme/narrow.png). Scene checks cover widths 480, 539, 540, 680 and 820 at height 470 with both densities. The tests assert visible segment bounds, selected semantics and keyboard focus across palette changes.

| Private gallery | Dark | Light |
| --- | --- | --- |
| Before | [Original dark](screenshots/theme/before-dark.png) | [Original light](screenshots/theme/before-light.png) |
| After | [System and preview](screenshots/theme/after-dark.png) | [System and preview](screenshots/theme/after-light.png) |

## Release measurements

**Measured on 2026-12-26.** The [raw intervals](theme-performance.csv) cover three alternating pairs of plain Linux gallery builds and three launches of the new gallery following a private portal. Each run used a fresh process, private test data and an 820 × 486 window on the same Xvfb display. Startup runs from launching the child until the external probe observes a successful wgpu surface presentation, sampled every millisecond. In System mode this can precede the desktop reply. The idle sample begins after 1.2 seconds and a check of the resulting theme. The table reports medians over three five-second intervals per condition. CPU uses the process clock as a percentage of one core. RSS includes the renderer.

| Gallery | First observed presentation | Idle CPU | RSS | Idle presentations | Intercepted idle heap calls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prior manual theme | 488.636 ms | 0.00508% | 231,112 KiB | 0 | 0 |
| New manual theme | 481.322 ms | 0.00527% | 231,148 KiB | 0 | 0 |
| New System mode | 493.709 ms | 0.00501% | 232,148 KiB | 0 | 0 |

All nine intervals had three timed poll returns each and no failed presentations. The first System implementation made three intercepted allocations totaling 72 bytes per five-second interval in all three trials. After checking the watched descriptor and the sd-bus deadline before processing, the repeat showed zero intercepted calls in every interval. The [interposer](../scripts/native/idle/count.c) covers glibc malloc, calloc and realloc across the child process.

**Measured during manual changes.** After idle, each manual run warmed both modes then alternated 20 Right and Left inputs. The driver verified the resulting color after each key. Every run produced 20 presentations. Median CPU per change rose from 8,567.41 to 8,626.92 µs, an increase of 59.51 µs. Both builds recorded 2,438 intercepted native heap requests per 20 changes. Median requested bytes went from 533,664 to 533,680. This includes input dispatch, drawing and presentation on Xvfb. It does not measure display latency. **Inferred** the new preview and writing changed preferences both add work. These samples do not isolate their shares or establish a sustained startup improvement.

**Measured build sizes.** The regular release grew by 16,384 bytes from 1,587,664 to 1,604,048. The previous executable's SHA-256 prefix is `3f756853a7bd` and the new one's is `637562d49405`. The optional screen-reader gallery measured 1,620,496 bytes. These counts exclude shared libraries. The installed sd-bus dependency is in the gallery alone. No hardware desktop, GPU latency or physical input device was measured.

**Measured headless changes.** The [theme probe](../scripts/native/theme.blood) uses the real Appearance view with a fixed light preview, a fake shell and outline text. It alternates light and dark system readings. Each change is followed by the same reading to assert that duplicate input requests no redraw. Three release processes each performed 20 warm-ups and 1,000 measured changes per density. Regular measured 92.670, 89.359 and 88.084 µs per change. Compact measured 88.564, 88.148 and 87.464 µs. The medians were 89.359 and 88.148 µs. Every block measured zero Blood heap calls and bytes. This excludes native display, portal and filesystem work.

**Measured verification.** Blood check and the five workspace lints passed. The gallery passed all 77 tests and the separate AT-SPI suite. All 67 tests and the offline demo passed in a temporary Input Overlay workspace. The Git dependency check used the earlier committed core at `4e9fd11a471a`. The new Theme API is local and absent from that pin. The working-tree core digest from `(cd plasma && sha256sum *.blood | sha256sum)` was `84c5ba7a3207c73d003dd63a2a7b756868d8b5374bcd7bfa75ad61f6382b56bd`.

## Repeat locally

Use the [Linux prerequisites](../README.md#linux-prerequisites), [private accessibility tooling](semantics.md#repeat-locally), libsystemd development headers, PyGObject and Pillow. This runner starts an isolated test portal. The interaction test requires a build with desktop support. The normal gallery retains manual options without those headers.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/build accessible
flock --close "$lock" scripts/native/theme/check
flock --close "$lock" scripts/native/build theme
flock --close "$lock" build/native/theme
flock --close "$lock" scripts/test-overlay
```

For the paired run, supply the path of an earlier trusted release as the only argument to `scripts/native/theme/check` under the same lock. The captured baseline is a working-tree binary without its own Git revision. Use the [idle capture runner](../scripts/native/idle/run) with `--gallery build/native/plain --readme build/theme/current --seconds 3` to capture the regular 820 × 486 windows. The private interaction test also refreshes the scoped and narrow captures.
