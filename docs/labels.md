# Labels, type and links

Open **Status → Labels**. All interactions stay in the gallery. Back returns focus to Labels and resets this example. The channels and notes are local sample data.

| Component | Try it | Expected result |
| --- | --- | --- |
| [Badge](badge.md) | Choose Mark read, then Mark unread. | The unread count switches between 0 and 99+. The reader gets the exact count of 128. The adjacent status badge changes with Music. |
| [Tag](tag.md) | Select Voice or use its × button. | Selection and removal are separate actions. Removing Voice moves focus to Music. Add voice restores the tag and focuses it. Aux is disabled. |
| [Kbd](kbd.md) | Press Ctrl+M on Linux. | Music toggles without moving focus. Two passive hints show the Linux and Mac spellings. Only the host's primary accelerator is bound. |
| [Link](link.md) | Tab to View mix notes, press Enter and activate Return to mix. | Focus returns to the visited link. Archive remains disabled. No browser opens. |
| [Typography](typography.md) | Compare the notes at both widths. | The display title and section heading expose heading roles. The body wraps above a monospace example and caption. |

The [application](../examples/gallery/labels.blood) owns the state and validates requests against the current page. The [tests](../examples/gallery/labels_tests.blood) cross three themes, both densities and two widths. The [Linux checks](../scripts/native/theme/labels.py) use test-owned Xvfb, XTest and the optional AT-SPI adapter.

## Reproduction

Use the [local setup](../README.md#verify) for Blood 0.0.25.

```bash
flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --labels
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --labels-speech
flock "$HOME/.cache/blood-heavy.lock" scripts/native/atspi/check
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build labels
flock "$HOME/.cache/blood-heavy.lock" build/native/labels
flock "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

## Private checks

**Measured on 2026-12-27.** Six private configurations passed at 820 × 486 and 480 × 470 in dark regular, light compact and high contrast regular. The [24 captures](screenshots/README.md#labels-type-and-links) show the capped badge, removed tag, notes page and visited link. AT-SPI exposed both exact counts and both expanded shortcut names. Ctrl+M toggled Music. The reader action followed the link. Pointer activation, keyboard return and disabled controls also passed. The Linux font lacked the Mac Command symbol in the first capture. The final gallery uses portable key names. The optional symbols mode is covered by declared-byte checks, without a host glyph guarantee.

**Measured with Orca.** One private dark run captured Speech Dispatcher commands. Orca announced the pressed Voice toggle, separate Remove voice action and unpressed Music toggle on focus recovery. It announced View mix notes and Return to mix as links, then identified View mix notes as visited. Physical audio and unbridged desktop speech remain unverified.

For each wide reader window, the driver waited three seconds with Music focused, then pressed Space eight times. CPU per key divides total process CPU by eight and includes presentation. Native allocation counts include the window and reader integration.

| Theme | Idle frames | Idle wakes | Idle allocations | Frames for eight toggles | CPU per toggle (ms) | Presentation per toggle (ms) | Native allocations for eight toggles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 10.372 | 9.158 | 2020 |
| Light | 0 | 1 | 0 | 8 | 11.116 | 9.960 | 2024 |
| Contrast | 0 | 1 | 0 | 8 | 9.276 | 8.249 | 2020 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/labels.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The three paths switch the capped count between 128 and zero, remove and restore Voice while toggling Music, or navigate to the notes page and back. Times include application dispatch, focus commands and scene updates. They exclude platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Counts | 102.868 | 0 |
| Tags | 104.818 | 0 |
| Links | 92.954 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local milestone 3.3 release immediately before this batch. The new executable grew by 28,672 bytes. Each build ran once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With Labels |
| --- | ---: | ---: |
| Release bytes | 1,944,016 | 1,972,688 |
| Initial RSS in KiB | 233,632 | 233,748 |
| Idle CPU as percent of one core | 0.00637 | 0.00698 |
| Running CPU as percent of one core | 2.84471 | 2.81287 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed scene tests also measured zero new Blood heap allocations across 100 forced redraws with changing labels and destinations. These counters cover a narrower scope than process-wide native allocations.

## Compatibility

The combined tree passed `blood check`, both lints and 243 gallery tests. The independent [Linux bridge checks](../scripts/native/atspi/check) passed the Blood test, ATK role changes and live AT-SPI checks. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
