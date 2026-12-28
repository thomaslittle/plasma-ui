# Hover surfaces and side panels

Open **Button → Surfaces** or filter the gallery for a control name and open Button. The [gallery](../examples/gallery/surfaces.blood) owns the timers, focus order, workspace data and dismissals. All channel and activity data are local examples.

| Control | Try it | Contract |
| --- | --- | --- |
| [Tooltip](tooltip.md) | Hover on Save for half a second or Tab to it. Press Escape and keep the pointer still. | The hint stays dismissed until hover and focus leave. The button carries the explanation. The floating copy passes pointer input through. |
| [Hover Card](hover-card.md) | Move from Studio into the preview. Alternatively, Tab to Studio and press Enter to reach Pin workspace. | A bounded grace period covers the gap. Enter moves focus to the action. Escape returns it to Studio. |
| [Sheet](sheet.md) | Open Details, Tab to Show peak levels and press Space. Tab again to reach Close. | The body scrolls independently. Focus stays inside until dismissal, then returns to Details. |
| [Drawer](drawer.md) | Open Activity. Tab to Resize drawer. Drag, use Up or Down, or jump with Home and End. | The bottom sheet uses three stops at 44%, 65% and 88%. The controller supports a single captured pointer, without momentum. |

## Private gallery checks

**Measured on 2026-12-27** with Blood 0.0.25 on Linux. The [scene tests](../examples/gallery/surfaces_tests.blood) combine two widths, three themes and both densities. Each of four paths warmed up for 20 redraws and recorded zero additional Blood heap allocations in 100 forced redraws. This counter excludes native library allocations.

The [private Xvfb driver](../scripts/native/theme/surfaces.py) uses the optional AT-SPI adapter to locate controls and XTest to move the pointer, click, type and drag. The [capture index](screenshots/README.md#hover-surfaces-and-side-panels) pairs wide and narrow views for each theme. The separate Orca check reads synthesis commands for Save and its description. It does not test audible output or certify the other controls for every reader.

Run each command separately from the repository root, under the shared Blood lock.

```bash
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build plain
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --surfaces
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --surfaces-speech
```

**Measured in private windows.** All six combinations passed at 820 × 486 and 480 × 470 with dark regular, light compact and high contrast regular settings. The tests timed the hint, checked Escape suppression, moved into and out of the Studio card, exercised its keyboard action, wrapped Sheet focus through the setting, expanded the drawer with End, dragged it back one stop and checked modal focus return. Orca emitted “Save”, “button.” and “Save a local copy of the mix.”

Each wide window stayed idle for three seconds per open control. Across 12 samples the accessible process recorded zero presentations, zero failures and one or two wakeups per sample. The largest sample used 1.01 ms of process CPU. Process-wide allocation requests remained zero on Tooltip and Hover Card. Sheet recorded 45–100 requests (2,544–5,648 bytes) and the expanded drawer recorded 0–2 requests (0–56 bytes). Their source within the process was not isolated.

## Plain release comparison

**Measured on private Xvfb** with the same Blood 0.0.25 toolchain. The baseline was the local Alert Dialog gallery immediately before adding these controls. Binary size is the executable length. The idle probe used one run per build, followed by the same timed simulation in each window. CPU percentages are fractions of one core expressed as percentages.

| Metric | Before | With four controls |
| --- | ---: | ---: |
| Release bytes | 1,800,656 | 1,837,520 |
| Initial RSS, KiB | 233,440 | 233,648 |
| Idle CPU, 3 seconds | 0.00628% | 0.00675% |
| Running CPU, 2.5 seconds | 2.42337% | 2.47926% |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

The executable grew 36,864 bytes. The single samples cannot establish a CPU or memory trend.

The [startup probe](../scripts/native/theme/metrics.py) timed process launch to first presentation with one discarded warm-up pair, then ten pairs in alternating order. Median elapsed time was 679.45 ms before and 669.41 ms after. The ranges overlapped (498.26–770.55 ms and 548.67–793.72 ms). The difference does not establish a speedup.

## Compatibility

The combined gallery passed 186 tests, `blood check` and both Plasma and gallery lints on Blood 0.0.25. The [working-tree consumer check](../scripts/test-overlay) passed 67 tests and the private Xvfb demo against staged Plasma. It leaves the consumer's snapshot untouched. The separate Git package check used the earlier committed `f2beeb2`. Resolution of these four controls from a Git revision remains unverified.
