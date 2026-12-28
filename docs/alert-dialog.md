# Alert Dialog

## Contract

Use a short question, a required explanation and a specific action. Give Cancel initial focus. An outside click cannot confirm or dismiss. Escape cancels. Keep Cancel available while a cancellable request is pending and block repeated acceptance. In the gallery the request operates on simulated history only. No external data changes.

A window owner and a revision identify each interaction. Opening, starting work and receiving a failure change the valid set of messages. Only the active request may finish. On failure announce the result, return to Cancel and let the user choose Retry. On success or cancellation restore the opener or a surviving neighbor. A host that tears down the owner must also stop its work. The controller schedules no frames.

**Source finding on Blood 0.0.24 and 0.0.25.** The role list in `pkg/ui/a11y.blood` includes Dialog and omits Alert. The public flags omit Busy. `View.describe_dialog` in `pkg/ui/window/surface.blood` sets the generic dialog mark. The installed Linux ATK headers provide ATK_ROLE_ALERT and ATK_STATE_BUSY. Use the optional bridge for those semantics. Keep the heading, explanation, status, disabled action and cancel-first navigation available in the ordinary scene. Leave the legacy `plasma.confirmation` and its existing consumers unchanged.

## Controller checks

**Measured on Blood 0.0.24.** The gallery suite passed all 164 tests on Linux x86-64, including the merged Tabs test. The package check and lints for the library, gallery, accessible host and Linux bridge passed. The [controller and scene tests](../examples/gallery/alert_tests.blood) verify both directions of keyboard use, cancellation, invalid explanations, disabled actions, duplicate acceptance, stale replies, retry, removal and restoration to a surviving neighbor. An independent [window ownership test](../examples/gallery/root_tests.blood) rejects messages sent from another window or a previous opening.

The [controller](../plasma/alert.blood) reuses the modal barrier and heading behavior of Dialog. The message handler accepts a request captured in the current phase and emits one ticket per attempt. Failure consumes the old ticket before enabling Retry. Cancel while pending returns the ticket to the host for cancellation. The host must actually stop the operation. Use synchronous confirmation for an irreversible commitment that cannot be aborted.

The [example](../examples/gallery/alert.blood) uses a one-shot deadline on the existing interruptible poll. The test advances synthetic time across the deadline, checks that a cancelled request cannot fire later and verifies that a stationary alert needs no frame. It covers all three palettes at both densities. The [contrast tests](../examples/gallery/state_tests.blood) require at least 4.5∶1 for the explanation, status, error and destructive action text and 3∶1 for focus against the surrounding surfaces. A raw UTF-8 label comparison preserves the ellipsis in the pending status. Blood's test-only Access.speak helper substitutes question marks for non-ASCII bytes.

**Measured during development.** The first redraw test found 200 Blood allocation requests over 100 updates. A string conversion also tripped the explicit zero-allocation budget. Validation now decodes borrowed UTF-8 in place with `std.text.decode_char`. The original byte comparison treated nonbreaking and ideographic spaces as visible text. The new checks reject a blank title or explanation before mounting a panel or moving focus. The test passes without relaxing the budget.

## Private gallery

The [driver](../scripts/native/theme/alert.py) uses a private 1280 × 1024 Xvfb display at 96 dpi and 1×, a separate D-Bus session and an isolated home. Windows measure 820 × 486 and 480 × 470. The [capture index](screenshots/README.md#alert-dialog) pairs Dark Regular and Light Compact at both sizes. No real history, audio or input devices participate.

The first pointer test found that clicking outside the old and new panels cleared the focused action while leaving the panel open. The [host filter](../plasma/alert.blood) now consumes the outside press and release before Blood can clear the focus. A separate check suppresses held activation and Escape keys while keeping Tab and unrelated inputs available. The saved Dialog build is the baseline for the shared keyboard paths. The protected outside click is a candidate-only assertion.

**Measured with Orca.** The [speech test](../scripts/native/theme/alert.py) recorded utterances sent to a private Speech Dispatcher sink. Both variants announced an alert with the question, explanation and Cancel. The destructive sequence announced the clearing status and failure, then Retry on Tab. Escape returned to the Clear history opener. An independent [AT-SPI suite](../scripts/native/atspi/client.py) also opened and cancelled through the accessibility bus, rejected stale actions and confirmed that a reconnected reader saw the same hierarchy, names, roles and focus.

**Implementation boundary.** The optional [Linux bridge](../linux/atspi/bridge.blood) uses the named panel, designated description and Cancel action to recognize a Plasma alert. The [ATK adapter](../linux/atspi/tree.h) publishes Alert and Modal, links the explanatory label through DescribedBy and derives Busy from the live pending label. A sparse child update or removal can change that state even when the parent itself did not change. The extra identifiers are private to the packed bridge copy. No Blood SDK symbols, installed host or consumer snapshot changed. Other platform readers and physical displays remain unverified.

## Native costs

**Measured on Blood 0.0.24.** The [private Xvfb samples](alert-native.csv) use the accessible release at 820 × 486. Each row covers one three-second idle interval and six keys per build. Reopen repeats Escape and Return three times. Traverse repeats Tab and Shift+Tab in the ordinary alert. Retry measures the same traversal after a simulated failure. All ten idle intervals had one wake, zero presentations and zero intercepted allocations. All 60 keys produced one successful presentation each.

| Dialog → candidate | Idle CPU, % of one core | Process CPU, ms/key | CPU in present, ms/key | RSS after input, KiB |
| --- | ---: | ---: | ---: | ---: |
| Reopen, dark | 0.00491 → 0.00511 | 14.31 → 14.86 | 7.79 → 8.00 | 238,884 → 239,020 |
| Reopen, light | 0.00527 → 0.00493 | 14.98 → 15.42 | 8.44 → 8.25 | 238,916 → 238,704 |
| Traverse, dark | 0.01864 → 0.01244 | 9.10 → 8.71 | 8.21 → 8.02 | 238,896 → 239,032 |
| Traverse, light | 0.01788 → 0.01186 | 8.81 → 9.04 | 8.04 → 8.26 | 238,928 → 238,716 |
| Retry, dark, candidate only | 0.00496 | 8.70 | 7.99 | 239,352 |
| Retry, light, candidate only | 0.00473 | 8.79 | 8.08 | 239,080 |

**Measured.** Reopening added 2,065 process-wide allocation requests across six keys in each theme, alongside 0.55 ms more CPU per key in dark and 0.44 ms more in light. Ordinary traversal held at 1,111 requests per six keys in both builds. Retry traversal used 1,271 requests in dark and 1,429 in light. These counters include host, renderer and accessibility activity. They cannot identify the caller or establish retained memory. One sequence per condition is insufficient to establish sustained CPU impact or physical display latency.

## Release probes

**Measured on Linux x86-64 with Blood 0.0.24.** The saved Dialog gallery and the candidate each measured 1,800,656 bytes plain and 1,821,200 bytes with the optional bridge, one release build per configuration. The candidate includes the merged Tabs change and the label validation fix. The comparison covers the entire gallery.

**Measured with the [headless probes](alert-cycles.csv).** Both use a fake shell with outline text at 820 × 486. Each process warms up for 20 cycles per condition. Each trial averages 1,000 cycles. The [alert probe](../scripts/native/alert.blood) checks the final decision, restored focus and lack of outstanding frame demand. Ordinary accepts a test session. Retry advances two synthetic deadlines through failure and recovery. These timings exclude the user's wait and native rendering.

| Scenario | Trials per theme and build | Dark Regular, median µs/cycle | Light Compact, median µs/cycle |
| --- | ---: | ---: | ---: |
| Ordinary, candidate only | 5 | 128.2 | 218.1 |
| Retry, candidate only | 5 | 536.2 | 299.3 |
| Shared stack, Dialog → candidate | 10 | 575.7 → 515.0 | 547.7 → 827.4 |
| [Shared stack on CPU 8](alert-pinned.csv), Dialog → candidate | 10 | 1,008.8 → 523.9 | 698.8 → 608.8 |

**Measured.** All 20,000 alert cycles and 80,000 shared stack cycles in these two files recorded zero Blood heap requests and zero allocated bytes. The [stack probe](../scripts/native/stack.blood) opens nested panels, changes a pin and unwinds to the original control. The unpinned process order was baseline, candidate, candidate, baseline. The pinned pass reversed that order. Even pinned, the dark baseline ranged from 554.8 to 4,092.8 µs/cycle.

**Measured in a separate [CPU comparison](alert-cpu.csv).** Four paired stack runs on logical CPU 8 of a Ryzen 9 5900X alternated which build went first. Each process measured 10,000 cycles split equally between themes. Median user plus system CPU per process was 5,472.3 → 5,342.7 ms (−2.4%). Median elapsed time was 5,598.4 → 5,470.5 ms. The candidate used less CPU in three pairs. These whole-process measurements include launch, warm-up and exit. All 80,000 timed cycles in this pass also recorded zero Blood allocations.

**Measured at [startup](alert-startup.csv).** After one unrecorded warm-up pair, the accessible releases alternated launch order across ten pairs on private Xvfb. Median time to the first presentation was 654.4 → 617.5 ms. The median paired change was +11.4 ms, with the candidate slower in seven pairs. Median process CPU was 590.5 → 588.9 ms, with a paired change of +2.3 ms.

**Inferred.** The wall-clock comparisons are sensitive to background load. The light stack difference reversed direction on the pinned pass. The startup medians also differ in direction from the paired changes. These runs do not establish a consistent speedup or slowdown.

## Compatibility

**Measured on Linux x86-64.** Both Blood 0.0.24 and 0.0.25 passed the workspace check, four lints, all 164 gallery tests, the accessible release build, the dark and light keyboard and pointer checks, and the private Orca sequence. The independent AT-SPI suite and performance comparison used 0.0.24. The [version guide](getting-started.md#blood-0025) distinguishes these checks from the earlier Windows run.

For 0.0.25, the release archive matched its SHA-256 manifest. A temporary copy used the candidate library and gallery, with the workspace and launcher selecting 0.0.25 and SDK commit `427981f4d5a53da52eaa1f70b75170bd23c2de46`. A fresh lock and offline fetch verified ten dependencies. Both SDK revisions have the same Git tree for `pkg/`. Linux staging supplies the local wgpu-native and PangoCairo build settings to the native packages. The checked-in workspace, launcher and lock remain on 0.0.24.

**Measured with a fresh Git consumer on 0.0.24.** The first current-revision check exposed a conflict between the local `plasma.typeset` member and the fetched `plasma` package. Blood's `compiler/drive_core/workspace/authority.blood` rejects local and external packages under the same name prefix. The [package test](../scripts/test-package) now fetches both from one local bare repository at the same revision, compares both directories with their Git archives and stages both fetched directories for the native build. The frozen offline fetch verified 12 dependencies. The candidate library hash was `blake3:9db513a526d9172df0c75ea795674868569e66513018c4ce4b50f508f8421e2b`. The gallery passed checking and the private release demo recorded zero idle, six running and zero stopped presentations with no failures.

**Measured separately with the working tree.** The [isolated Input Overlay check](../scripts/test-overlay) passed all 67 tests and the private offline demo on 0.0.24. Its [existing Git pin](consumer.md#verified-git-dependency) predates Alert Dialog. No consumer migration, new tag or release was tested.

## Reproduce

Use the pinned Blood 0.0.25 on Linux. The recorded baseline used 0.0.24. Set `BASE` to a directory holding the saved Dialog executables. The baseline was a local build made before the Alert Dialog work and the Tabs merge. Its exact source tree has no separate Git revision here. Without those binaries, the candidate checks still run independently. Use an available logical CPU for the pinned pass. To repeat the process CPU comparison, run four pairs of the pinned stack commands, alternating which build starts each pair. Record elapsed time and the change in child user and system CPU with `time.monotonic()` and `resource.getrusage(resource.RUSAGE_CHILDREN)` in a dedicated Python process around each `taskset` invocation under the lock.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" ./run.sh --test
for probe in plain accessible stack alert; do
  flock --close "$lock" scripts/native/build "$probe"
done
flock --close "$lock" scripts/native/theme/check --alert-speech
flock --close "$lock" scripts/native/atspi/check
flock --close "$lock" scripts/native/theme/check --alert
flock --close "$lock" scripts/native/theme/check --alert "$BASE/accessible"
flock --close "$lock" scripts/native/theme/check --popover-startup "$BASE/accessible"
for probe in "$BASE/stack" build/native/stack build/native/stack "$BASE/stack" build/native/alert; do
  flock --close "$lock" "$probe"
done
for probe in build/native/stack "$BASE/stack" "$BASE/stack" build/native/stack; do
  flock --close "$lock" taskset -c 8 "$probe"
done
flock --close "$lock" scripts/test-package HEAD --native
flock --close "$lock" scripts/test-overlay
```
