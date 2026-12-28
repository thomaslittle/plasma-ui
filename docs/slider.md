# Controlled slider and mixer trial

The [public API](api.md#controlled-slider) takes a value and a formatted description. The [gallery](../examples/gallery/slider.blood) supplies the decibel scale, the silent stop and the lock on Monitor. No audio devices, backend or timer are involved.

## First LinX handoff

The first local test revision is `4e9fd11a471af02175bb52bb55af2bf39d815fab` plus [plasma/slider.blood](../plasma/slider.blood) at SHA-256 `867bad368f37e5147cfa0c358a80b2cd53ed406a58af1c29236157f4aa9da688`. The LinX lead received this source identifier, example, test results and limits on 2026-12-26. This identifies a working tree. The existing Git dependency omits the new file.

| First gallery trial | Dark | Light |
| --- | --- | --- |
| Keyboard focus after increasing Voice by one step | [![Dark](screenshots/slider/dark-slider.png)](screenshots/slider/dark-slider.png) | [![Light](screenshots/slider/light-slider.png)](screenshots/slider/light-slider.png) |

**Measured on 2026-12-26.** Blood 0.0.24 passed check and both lints. All 68 gallery tests and the 67 isolated Input Overlay tests passed, including the private overlay demo. The [input scenes](../examples/gallery/slider_input_tests.blood) cover motion outside the track, release, cancel, keyboard, wheel and mirrored horizontal controls. The [range tests](../examples/gallery/slider_tests.blood) cover disabled input, a rejected change, uneven final steps, formatted values and the 480 × 470 layout across three themes and both densities. The [idle regression](../examples/gallery/idle_tests.blood) checks 120 simulated ticks.

## Desktop accessibility

**Measured in the test scene.** On the same Voice node, the declaration contains a slider mark with minimum −60, maximum 0 and current −12. After activation the mark contains −11. The generic desktop tree says `Voice, button, -11 dB`. At the lower bound the application supplies `Silent`. The disabled Monitor node remains named and dimmed and cannot activate. Focus skips it.

**Reproduction.** Run the range test above. In the matching SDK, `pkg/ui/view.blood` emits `MARK_SLIDER` from `View.describe_range`. The `Role` enum and `Sem` record in `pkg/ui/a11y.blood` lack a slider role and numeric range fields. The Android exporter reads these marks separately. The desktop tree retains this fallback. The optional Linux adapter reads the same marks as the Android exporter.

### Linux slider reader

**Launcher detection.** After copying the complete `linux/atspi` directory, check the staged sources for the v1 feature marker. This works even when both bridge versions report Plasma 0.2.0.

```sh
if grep -Fxq '#define PLASMA_ATSPI_SLIDER_VALUE_V1 1' "$stage/atspi/slider.h" 2>/dev/null; then
    native_slider=1
else
    native_slider=0
fi
```

With v1, keep the accessible name stable and supply the formatted value separately, including special stops such as `Silent`. The bridge exposes the slider role, signed bounds, current value and formatted text through ATK. Older copies without this marker can retain their button fallback. This is a build-time capability check. It does not guarantee a connected reader or support for setting the value through AT-SPI.

The [bridge](../linux/atspi/bridge.blood) recognizes `MARK_SLIDER` on the committed button. It copies the three f32 bit patterns into the private packed node. The [ATK slider](../linux/atspi/slider.h) implements `AtkValue` and keeps the application's units or special value text. It publishes change notifications after updating the range and text. The same accessible object keeps focus as the value changes. A disabled slider remains readable and rejects focus. Meters and ordinary buttons keep their roles.

Blood 0.0.24 omits the mark from its semantic diff. The bridge remembers the last ranges per window and uses the usual sparse update when it includes the changed slider. When the rounded text hides a change, or the slider mark appears or disappears, it repacks the committed tree, including removals. The SDK and the application's focus IDs stay unchanged.

**Measured on 2026-12-27 in the private Xvfb gallery with Blood 0.0.24.** The [reader test](../scripts/native/theme/slider.py) found five sliders. Voice exposed −60 to 0, current −12 and text `-12 dB`. Monitor was disabled at −36. Balance exposed −50 to 50 with text `Center` at zero. Orca read `-11 dB`, `Silent` and `0 dB` after Up, Home and End. Tab focused Mute voice and Shift+Tab returned to Voice. The [ATK tests](../scripts/native/atspi/entry_test.c) cover fractional changes with identical text, duplicate suppression and retirement.

**Measured with Blood 0.0.25 on private Xvfb.** From 0 dB, Home followed immediately by Tab and Shift+Tab returned focus in 0.76 seconds in one run. Orca spoke “Voice, slider, Silent” without repeating the old value. It also announced “−100 percent” at the lower bound.

**Reader limitation.** On initial focus the installed Orca also spoke “−20 percent” for −12 dB. Its `ax_value.py` computes current divided by the span without subtracting the lower bound. The bridge preserves the signed numbers. Setting values directly through AT-SPI requires host support beyond Blood's desktop press and focus actions. Physical devices, Wayland slider speech and the LinX console are outside this gallery check.

**Measured against the previous accessible gallery at `f2beeb2`.** One Linux release build per version grew from 1,821,200 to 1,829,392 bytes. In one private Xvfb run per build, ten alternating Up and Down presses on Voice produced ten successful presentations each. Process CPU per key was 10.45 → 11.19 ms, including 9.31 → 9.91 ms in presentation. RSS after input was 236,744 → 236,924 KiB. The native interposer counted 1,921 active allocation requests per run. Each three-second focused idle interval recorded one wake, zero presentations and zero allocations. These short samples do not establish a sustained cost. The [mark test](../linux/atspi/slider_tests.blood) also checked a change from −12 to −12.25 with identical text, mark removal and zero Blood allocations in 100 warmed cache scans.

To reproduce, save the previous accessible executable as `$BASE`. Run each command under the shared lock. The AT-SPI check stages a temporary SDK copy for the Blood tests and runs the ATK checks before opening a private window.

```sh
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" scripts/native/build accessible
flock --close "$lock" scripts/native/atspi/check
flock --close "$lock" scripts/native/theme/check --slider-speech
flock --close "$lock" scripts/native/theme/check --slider-cost "$BASE"
flock --close "$lock" scripts/native/theme/check --slider-cost
```

## Measurements

**Measured with the first trial**, one Linux x86-64 release build per revision and one five-second interval per state. The [private Xvfb driver](../scripts/native/idle/check.py) used a 1280 × 1024 display at 96 dpi and 1× scale with an 820 × 486 gallery. It checked focus, Home, End, midpoint click, wheel, drag outside the track, the locked channel and horizontal balance in both themes.

| Release and state | File bytes | RSS in KiB | CPU as % of one core | Successful presentations |
| --- | ---: | ---: | ---: | ---: |
| 4e9fd11 Appearance | 1,542,608 | 231,068 | 0.00456 | 0 |
| With Slider, Appearance | 1,571,280 | 231,032 | 0.00475 | 0 |
| Dark Slider | 1,571,280 | 231,684 | 0.01829 | 0 |
| Light Slider | 1,571,280 | 231,812 | 0.00728 | 0 |

The release grew by 28,672 bytes for the control, gallery and navigation changes combined. Short CPU and RSS samples cannot establish a trend. No pre-existing Slider page was available for a direct comparison.

**Measured with the [release probe](../scripts/native/slider.blood)** using 20 warm-up events and 1,000 measured changes per input. Drag averaged 64,532 ns per change, wheel 59,996 ns and arrows 59,113 ns. Blood reported zero heap allocations and zero bytes for each loop. These include event routing, model update and the entire gallery scene with text and semantics. OS delivery, display latency and GPU work are outside this probe.

## Mute toggle

The [Linux Toggle follow-up](toggle.md) adds a verified native role and pressed state to the optional AT-SPI bridge. The original handoff and hashes below predate this change.

The local [Toggle](api.md#controlled-toggle) adds `plasma/toggle.blood` at SHA-256 `2051c485ebec6ed10689f433fd2a9a171cea48b0651ccb8949a0d0eb5d00df04`. [Scene tests](../examples/gallery/toggle_tests.blood) cover stable per-channel names, externally controlled state, mouse, Space, Enter, accessibility activation, focus, skipped disabled targets, both densities and three themes. [Contrast tests](../examples/gallery/state_tests.blood) require at least 4.5 to 1 for the accent label on the selected fill in all 15 theme and accent combinations. The button carries Blood’s checked state. The SDK has no separate pressed bit for the desktop bridge.

| Native test | Dark | Light |
| --- | --- | --- |
| Voice at −11 dB and Music muted | [![Dark slider](screenshots/mixer/dark-slider.png)](screenshots/mixer/dark-slider.png) | [![Light slider](screenshots/mixer/light-slider.png)](screenshots/mixer/light-slider.png) |
| Space mutes Voice without changing gain | [![Dark toggle](screenshots/mixer/dark-toggle.png)](screenshots/mixer/dark-toggle.png) | [![Light toggle](screenshots/mixer/light-toggle.png)](screenshots/mixer/light-toggle.png) |

**Measured with Mute added.** The release executable was 1,575,376 bytes, 4,096 more than the Slider trial. All 70 gallery tests passed. One five-second sample per state in the same private environment recorded zero presentations. The dark mixer used 231,748 KiB RSS and 0.02218% of a core. The light mixer used 231,888 KiB and 0.01086%. After 20 warm-ups, 1,000 changes per route averaged 68,014 ns for drag, 67,151 ns for wheel, 67,409 ns for arrows and 61,952 ns for Space on Mute. All four loops reported zero Blood heap allocations. The mixer scene now draws four more controls. The single measurements do not isolate the contribution of each control.

## Level indicators

The [meter API](api.md#level-indicators) uses one timeless canvas per bar. The [gallery example](../examples/gallery/slider.blood) uses synthetic channel levels to demonstrate input, mute and threshold changes without accessing audio. Each stereo pair is decorative. The horizontal output has a read-only label, value and range. [Scene checks](../examples/gallery/level_tests.blood) verify that the bars cannot take focus, the named output has no live-region mark and the scene requests no frame or deadline after an update.

The first combined trial used `4e9fd11a471af02175bb52bb55af2bf39d815fab` plus the three library files described here. [level.blood](../plasma/level.blood) has SHA-256 `a4b7d338d48353c3074ae585c7115bce64a413f51cd4dca4bf250bdaa81bb80f`. On 2026-12-26 LinX received the combined API, limitations and the measured manifest digest `d2eaa8c1f4a4ca941af01ea64892d35f0f9fce289528718939c03c722cad16bc` from `(cd plasma && sha256sum *.blood | sha256sum)`. The console lead confirmed that digest matches.

| Final gallery | Dark | Light |
| --- | --- | --- |
| Voice focused | [![Dark slider](screenshots/levels/dark-slider.png)](screenshots/levels/dark-slider.png) | [![Light slider](screenshots/levels/light-slider.png)](screenshots/levels/light-slider.png) |
| Voice and Music muted | [![Dark mute](screenshots/levels/dark-toggle.png)](screenshots/levels/dark-toggle.png) | [![Light mute](screenshots/levels/light-toggle.png)](screenshots/levels/light-toggle.png) |

The [minimum window](screenshots/levels/light-narrow.png) is 480 × 470 on the same isolated display. Keyboard focus and both controls remain visible on all four channels. The [XTest driver](../scripts/native/idle/check.py) checks track positions, peak, hold, all three bands, mute, the locked row and focus indicators. Dark and light runs use real input on a private X server.

**Measured on 2026-12-26.** The final release gallery was 1,587,664 bytes, 45,056 bytes larger than the baseline for the three controls, gallery and navigation combined. Both lints and `blood check` passed. All 71 gallery tests and all 67 isolated overlay tests passed. The private overlay demo used the local sources without changing the consumer pin.

| Final state | RSS in KiB | CPU as % of one core | Successful presentations in one five-second sample |
| --- | ---: | ---: | ---: |
| Appearance | 231,272 | 0.00478 | 0 |
| Dark mixer | 231,940 | 0.01569 | 0 |
| Light mixer | 232,080 | 0.00833 | 0 |

**Measured with the release probe**, 20 warm-ups and 1,000 updates for each path. Each run reported zero Blood heap allocations and zero bytes.

| Scene | Mean ns per update |
| --- | ---: |
| Mixer with drag input | 83,930 |
| Mixer with wheel input | 83,234 |
| Mixer with arrow input | 82,029 |
| Mixer with Space toggling Mute | 77,463 |
| Eight independent stereo pairs, 16 bars | 24,276 |

The full scene now updates eight channel bars and one output bar in addition to the controls. Drag, wheel and arrow means rose by about 16 to 23 microseconds over the first Slider trial. **Inferred** from the additional work and isolated bar timing, meter drawing contributes to the increase. These single runs cannot attribute the difference to one call. They measure neither a physical display nor desktop audio processing.

## LinX console

**Measured by read-only inspection on 2026-12-26.** The local LinX prototype in `beacn-link-linux/experiments/blood-console/console/view.blood` calls `plasma.slider` with the channel name and a −60 to 0 dB range, a separate `plasma.toggle` for Mute and `plasma.level` for both vertical stereo sends and horizontal returns. The LinX model owns its samples, normalization and pause state. The LinX lead reported a successful compile and clean lint. The Plasma checks above do not validate physical routing, real-time audio quality or the full LinX conversion.

### LinX presentation cost

**Measured by the LinX lead on 2026-12-26.** The initial Blood 0.0.24 console trial used the local Slider and Toggle above with LinX's own synthetic meter drawing. It predates the switch to `plasma.level`. The lead reported clean check and lint, four passing console tests and successful interaction on private Xvfb. The trial covered four independent faders and mute buttons, silent stop, drag and cancellation, wheel, keyboard, both themes and pause. No API blocker was reported for these controls. The native Slider role remains open.

**Measured from the saved LinX logs.** Recomputed medians from `native.jsonl`, `native-2.jsonl` and `native-3.jsonl` in the console's local `build/` directory. Each state had three five-second samples at 840 × 548. CPU is process CPU time divided by elapsed time, expressed as a percentage of one core. There were no failed presentations in any sample.

| State | Median presentations/s | Median CPU |
| --- | ---: | ---: |
| Active | 30.4 | 29.60% |
| Paused | 0 | 0.008% |

**Measured separately.** The LinX `adapter.c` probe used the calling thread's CPU clock around the wgpu functions. On Vulkan with an RTX 3080, `probe-stderr.log` recorded these mean CPU costs over 150 frames after discarding the first 15.

| Operation | Thread CPU per frame |
| --- | ---: |
| Acquire a surface texture | 11.2 µs |
| Submit the queue | 25.5 µs |
| Present the surface (`wgpuSurfacePresent`) | 9.408 ms |

**Inferred.** At the observed median rate, 9.408 ms × 30.4 presentations/s is about 28.6% of one core. This is consistent with presentation accounting for most active CPU in this Xvfb setup. The samples came from separate runs. Subtracting them cannot establish UI cost. Keep the headless scene timings above separate from process CPU, GPU execution and display latency. A matched native desktop and Rust/GPUI comparison remains open.

### LinX with Plasma Level

**Measured by the LinX lead on 2026-12-26 using the original combined package `d2eaa8c1…16bc`.** Four sliders and four named Mute toggles were tested with eight vertical meter rails and four horizontal returns. LinX maps −60 to 0 dBFS into the unit interval, places the warning and danger thresholds at −18 and −6 dBFS and suppresses markers for missing or floor readings. The lead reported that all six console tests, check, lint and release build passed. The private interaction trial covered both themes, drag, wheel, keyboard, mute, pause and reset.

The saved `bench-level.log` records **83.114 µs per update and zero Blood heap allocations** over 1,000 headless updates after 20 warm-ups. The LinX benchmark measures the whole 840 × 548 scene, including synthetic readings, smoothing, layout and accessibility. It excludes native presentation and GPU work. The [isolated bar probe](#level-indicators) measures a smaller workload.

**Measured from the LinX logs** `native-level.jsonl`, `native-level-2.jsonl` and `native-level-3.jsonl`. Recomputed medians for three five-second intervals per state on private Xvfb at 840 × 548. No presentations failed.

| State | Median presentations/s | Median CPU as % of one core |
| --- | ---: | ---: |
| Active | 30.2 | 30.53% |
| Paused | 0 | 0.0094% |

The earlier presentation diagnostic used a different executable. The new results do not isolate the cost of the meter change or establish native desktop, hardware audio or Rust/GPUI performance.

### Slider alignment

The later local package digest is `c8086124fc8b370c3b0ddf2ad1d008ff900a75f1ac9c34842696fc6f65d2ae28` using the same whole-package command above. [Slider](../plasma/slider.blood) exposes the end inset and travel distance used to [align the gallery meters](../examples/gallery/slider.blood).

```blood
let travel = plasma.slider_travel(length)
let y = plasma.SLIDER_END_INSET + travel * j.to_f32() / 20.0
let meters = plasma.LevelSpec { vertical: true, length: travel }
```

The tick example uses 20 equal intervals from top to bottom. Center the meter beside the full-length slider. [Input tests](../examples/gallery/slider_input_tests.blood) check the two endpoints and quarter positions on both axes, plus short, invalid and default lengths. [Layout tests](../examples/gallery/level_tests.blood) check the actual top and bottom offsets across three themes and both densities.

**Measured on the alignment revision.** The gallery passed check, both lints and all 72 tests. Its Linux release remained 1,587,664 bytes. All five fresh private Xvfb captures matched the [original meter captures](#level-indicators) byte for byte, including the 480 × 470 window. Both themes had zero presentations in one three-second idle interval each. The [release probe](../scripts/native/slider.blood) repeated 20 warm-ups and 1,000 measured updates per path. Drag, wheel, arrows, toggle and the eight stereo pairs each recorded zero Blood heap allocations.

**Measured consumer checks.** In a disposable LinX console copy, the tick formula used `plasma.SLIDER_END_INSET + plasma.slider_travel(length) * j.to_f32() / 20.0` and the meter builder used `level_spec(plasma.slider_travel(length))`. The console passed check, lint and all six tests. The independent Input Overlay compatibility check passed all 67 tests, the native build and its private demo. Neither consumer checkout nor its pin was edited. The earlier LinX native timing samples belong to the previous package.

## Repeat locally

Use the [native dependencies](native.md#repeat-locally). Run from the Plasma root. The current probe and screenshots reflect the latest gallery, which can include later controls.

```sh
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/build slider
flock --close "$lock" build/native/slider
flock --close "$lock" scripts/native/build plain
flock --close "$lock" scripts/native/idle/run --gallery build/native/plain --slider build/slider/current --seconds 5
flock --close "$lock" ./scripts/test-overlay
```

## LinX mixer raster cost

**Measured by LinX on 2026-12-27.** In the initial paired release comparison on a private 1280 × 800 Sway output with Mesa software Vulkan, LinX reported about 30 Blood submissions per second at 2.38 client CPU cores and about 28 GPUI submissions per second at 0.98 cores. The 192 smoothed readings matched to 0.01 dB and each idle run submitted zero frames. LinX reported different visuals. Run duration, per-thread attribution and repeat counts were unavailable in the handoff. The figures apply to that mixer trial only. No LinX program was run here.

**Measured by inspecting Blood 0.0.24 at `41b020de`.** `pkg/ui/window/shell.blood` passes the encoded buffers to `WindowHost.present_frame`. In `pkg/ui/linux/wgpu_linux.c` the render pass uses `WGPULoadOp_Clear` and draws both base and overlay. The `View.canvas_static` and `View.memo` paths can replay declarations, including the stored strokes. No public retained raster or partial damage switch was found in this path. Redrawing the meters alone would erase the omitted scene.

[Level](../plasma/level.blood) uses `Ctx.line` in `pkg/ui/canvas.blood` for tracks, spans and markers. The Linux `stroke_fs` path in `pkg/ui/linux/shaders.wgsl.inc` calls the same five-iteration nearest-point solver for straight strokes and curves. The stroke vertex stage bounds the area shaded. **Inferred.** The line computation is worth isolating, but the source cannot establish its share of frame CPU. Compare worker CPU per successful submission with fixed inputs and with only meter ink suppressed for diagnosis. Preserve the same output, scene geometry, update cadence and presentation count. Test any proposed renderer specialization against antialiased edges, markers, caps and fractional scales. No shader or SDK change was made.

**Measured by LinX in a subsequent private trial.** With Plasma `c2bba980`, eight paired trials at 1280 × 800 on software Vulkan separated client main-thread CPU from named llvmpipe workers. All threads were accounted for. CPU time summed across workers can exceed elapsed frame time.

| Active scene | Blood main / workers, ms per submission | GPUI main / workers, ms per submission |
| --- | ---: | ---: |
| Mixer | 0.55 / 74.98 | 1.82 / 28.47 |
| Picker | 0.54 / 66.52 | 9.33 / 32.85 |

**Inferred.** Software rasterization is the dominant observed cost in these samples. The result does not isolate a particular primitive, driver shader or hardware GPU cost. LinX later reported a separate background rendering optimization. The table preserves the earlier matched pair. No live audio or hardware GPU participated.

**Measured by LinX in the Level ablation.** On Blood 0.0.24 `e480e909`, Plasma `d61bc4a0` and private 1280 × 800 Sway with llvmpipe, the consumer ran two order-reversed rounds of five-second samples. Each completed 151–152 submissions. All worker threads were accounted for. Summed llvmpipe CPU per submission was 75.983 ms moving, 76.232 ms with fixed readings and normal redraw, and 70.958 ms with Level ink cleared at the end of its staged painter. LinX verified all 12 meter regions disappeared with no outside pixel changes.

**Inferred.** Clearing the meters saved about 5.0 ms of worker CPU per submission relative to the moving sample, or 6.6% in this run. This isolates the complete meter ink in that scene, including any changed overdraw. It cannot assign the difference to a particular shader. No library renderer change follows from that result.

**Measured by LinX in the background comparison.** On that same software-rendered setup, painting only the exposed header, footer, margins and three gaps reduced summed llvmpipe CPU from 75.983 to 54.326 ms per submission. LinX reported 302 successful active frames per version and byte-identical fixed-reading Sway PNGs. **Inferred.** Skipping background paint behind the four opaque strips saved 28.5% of worker CPU in this scene. This was an application painting change. Plasma Level and Blood stayed unchanged.
