# Placement and collision

## Coordinate contract

**Measured by source inspection on Blood 0.0.24.** In `pkg/ui/step.blood`, `Scene.rect_of` checks the current declaration and presented ID at the same index. It returns the last stepped rectangle in logical points or no value. `Scene.vp` supplies the logical viewport. A draw can be a pruned input probe. Read committed geometry after stepping, outside the declaration callback.

[Placement](../plasma/placement.blood) has two inputs for the same solver. Call `spec.at(scene,id,size)` for a committed window trigger. Recompute on geometry, scale or direction changes. Discard a missing result and remove the owned surface. If a scroll container clips the trigger, intersect its clip with the usable viewport or suppress a hidden trigger in the owner. The scene lookup cannot infer independent occlusion or app visibility.

Call `spec.place(anchor,viewport,size)` for a known rectangle. Both rectangles must share an origin and units. Controlled hosts can use the next layout offer for both the button and its surface in one declaration. A subregion can have a nonzero origin. Keep that origin in window coordinates when positioning in the root. `Placed.layout()` maps the result to physical left and top in a left-to-right root Portal. Give the body the returned width and height. A local stack uses local coordinates instead.

Keep all dimensions, the nonnegative gap and physical insets in logical points. Supply the scale in pixels per point. Only the cross-axis origin snaps to the nearest pixel, bounded by the exact safe edges. The primary axis keeps the exact requested gap. Below and Above align Start to the reading edge and End to the trailing edge. Inline Start and End mirror the side in RTL and align from top to bottom. Center is symmetric. Pass the trigger's resolved direction. Inherit uses the LTR default.

An exact fit or tie keeps the preferred side. Otherwise flip only when the opposite side offers more room. Shrink to the chosen side and available cross span, then shift inside the safe area. A shift records collision, excluding ordinary pixel snapping. A shrunk offer requires wrapping, scrolling or declining the placement. A missing or wholly outside anchor, exhausted side pair, invalid rectangle, nonpositive content or invalid scale returns no result. Negative or nonfinite inset and gap values become zero. Placement owns no timers, input, focus or semantic nodes.

## Geometry checks

**Measured on 2026-12-27.** The first five [geometry tests](../examples/gallery/placement_tests.blood) passed with all 144 gallery tests. They cover exact fits and ties, asymmetric insets, partial and full exclusion, a disappearing committed trigger, oversized offers, invalid inputs and logical mirroring. The cross-axis grid test covers 180 combinations of four edges, nine anchor positions and five scales from 0.75× through 2×. These are scene and arithmetic checks. Physical fractional-scale rendering is separate.

## Private gallery

**Measured on 2026-12-27.** Blood check and the four lint targets passed. The final gallery suite passed all 146 tests. The live [gallery fixture](../examples/gallery/placement_tests.blood) runs all three palettes, both densities and 820, 480 and 676 point widths. It checks the presented gap, bounds, keyboard traversal, adjacent corners and focus recovery. Another fixture anchors a root Portal to a committed RTL source and checks the actual detached panel rectangle and accessible action.

Open **Focus trap → Placement → Anchor**. Use the arrow keys with Anchor, Move or Close focused. Move cycles between adjacent corners. Edge selects a preference, Align sets cross-axis alignment and RTL mirrors logical sides. On the card, Escape focuses Anchor. A second Escape returns to Placement. This is a controlled gallery example. Popup lifetimes, outside dismissal and focus policies are the next framework work.

The first [private window check](../scripts/native/theme/placement.py) caught a diagonal jump from the lower right to the upper left. Move now changes one axis at a time. The new regression visits all four corners and checks the focused ID on each step.

**Measured on the corrected build.** Private Xvfb, 96 dpi, 1×, XTest input and AT-SPI checks passed in dark Regular and light Compact. The example opened under its trigger, flipped and shifted above it at the bottom right, then followed the trigger from 820 × 486 down to 480 × 470. Focus remained on Move. Tab reached Close. Escape restored Anchor and removed the card actions from the tree. The pointer moved the anchor, changed edges, changed alignment, mirrored the reading direction and dismissed the card. Returning to the first page restored Placement. The [20 captures](screenshots/README.md#placement-and-collision) include the immediately preceding stack release and the corrected release. All 14 after images postdate the final accessible executable. No owner display, preferences or personal data were used.

## Native costs

**Measured on the accessible release.** The [native samples](placement-native.csv) use the same private 820 × 486 host, one three-second idle sample for each state and theme, then a repeated sequence of keys. All six idle samples reported one poll wake, zero presentations and zero allocation requests in the process probe. Each active key produced one successful presentation with zero failures.

| New card, four directional keys repeated three times | Dark Regular | Light Compact |
| --- | ---: | ---: |
| Idle CPU, % of one core | 0.00819 | 0.00646 |
| Resident memory, KiB | 238,316 | 238,396 |
| Process CPU per key, ms | 11.553 | 9.587 |
| CPU in presentation per key, ms | 10.134 | 8.497 |
| Native requests over 12 keys | 5,115 | 5,115 |
| Requested bytes over 12 keys | 326,736 | 326,736 |

The preceding gallery had no moving card for comparison. The matched path opens the existing parent dialog and repeats Tab, Return, Escape, Escape and Return three times.

| Existing modal, before → after | Dark Regular | Light Compact |
| --- | ---: | ---: |
| Idle CPU, % of one core | 0.02543 → 0.02200 | 0.02947 → 0.01987 |
| Resident memory, KiB | 238,036 → 238,124 | 238,052 → 238,272 |
| Process CPU per key, ms | 15.231 → 14.062 | 16.420 → 12.395 |
| CPU in presentation per key, ms | 9.753 → 9.251 | 10.364 → 8.140 |
| Native requests over 15 keys | 106,764 → 107,799 | 106,860 → 107,895 |
| Requested bytes over 15 keys | 2,422,627 → 2,442,036 | 2,424,196 → 2,443,669 |

**Inferred.** The added Placement button changes the underlying page and accessible tree. The native probe saw 1,035 more requests per 15 keys in each theme. The [glibc counter](../scripts/native/idle/count.c) covers the whole process, including the native bridge and renderer. These single samples cannot assign the increase to an individual component or establish a speedup. Presentation CPU is client-side CPU inside the call. Neither GPU execution time nor physical display latency was measured.

## Release probes

**Measured.** The plain release grew from 1,726,928 to 1,743,312 bytes. The accessible release grew from 1,751,568 to 1,767,952 bytes. Each increased by 16,384 bytes. These figures include the new gallery view. [Ten alternating pairs](placement-startup.csv) of accessible launches after a discarded warm-up pair reached the first observed successful presentation in a median of 647.729 ms before and 641.170 ms after. Host load and software presentation contribute to the timing.

**Measured.** The [moving-card probe](../scripts/native/placement.blood) uses an 820 × 486 headless release gallery and verifies focus and quiescence after each of four arrow keys. Each theme uses 20 warm-up cycles and five batches of 1,000 four-key cycles. All 40,000 measured moves recorded zero Blood heap requests and zero bytes. The [same run](placement-cycles.csv) includes 10,000 twelve-key [stack cycles](../scripts/native/stack.blood). The [paired regression probe](placement-headless.csv) ran six existing keyboard paths for 1,000 cycles per path on each build in five alternating trials. Those additional 70,000 cycles also recorded zero Blood heap requests. These measurements include input, declaration, layout, access-tree and scene work and exclude the native bridge, renderer and presentation.

The first pass showed wide timing variation. Dark card batches ranged from 263.660 to 424.653 µs per four moves. The system reported a one-minute load average of 33.71 with 24 logical CPUs available just after the probes. The Blood lock serializes cooperating Blood jobs only. Both the original and the CPU-bound repeat are retained below.

**Measured repeat.** After sampling CPU activity over one second, the repeat bound all headless subprocesses to logical CPU 8 with `taskset`. Other work was still free to run there. One-minute load averages were 29.90 at entry and 33.00 at exit. The [four-key and stack samples](placement-cycles-affinity.csv) and [alternating keyboard comparisons](placement-headless-affinity.csv) again reported zero Blood heap requests and bytes across every measured cycle.

| Median elapsed µs per cycle | First pass | CPU 8 repeat |
| --- | ---: | ---: |
| Placement, four keys, dark Regular | 347.786 | 462.083 |
| Placement, four keys, light Compact | 407.111 | 410.088 |
| Full stack, twelve keys, dark Regular | 901.441 | 687.080 |
| Full stack, twelve keys, light Compact | 922.024 | 731.358 |
| Existing modal, before → after | 508.679 → 470.239 | 454.420 → 503.400 |
| Existing inline, before → after | 336.139 → 321.314 | 330.033 → 332.418 |
| Cancel, before → after | 373.347 → 414.252 | 349.312 → 402.477 |
| Disable, before → after | 295.821 → 318.624 | 293.902 → 302.830 |
| Delete, before → after | 149.676 → 167.993 | 163.822 → 172.569 |
| Remove, before → after | 377.565 → 447.792 | 409.761 → 453.463 |

**Measured.** In the first pass, median whole-process CPU time for the focus executable changed from 772.748 to 757.546 ms. Management changed from 1,229.455 to 1,221.016 ms. On CPU 8 the same totals changed from 786.338 to 791.936 ms and 1,210.723 to 1,231.348 ms respectively. Each executable runs all its paths in the same process, so the CPU column repeats for each path in a trial and must only be counted once.

**Inferred.** Wall time rose on all four management paths in both sets. The solver is only invoked in the placement view, and the measured process CPU changes disagree in sign across runs. Host contention makes it hard to isolate a regression. The added gallery entry does cost native allocations on the matched modal path. Repeat on an otherwise quiet host before treating CPU cost as unchanged or attributing the timing shift to a specific change.

## Compatibility

**Measured.** The offline [package check](../scripts/test-package) at `4e9fd11a471af02175bb52bb55af2bf39d815fab` resolved the committed dependency, checked and built its matching gallery and observed zero, six and zero presentations in the private idle, running and stopped phases. This verifies the older committed 0.2.0 source. The local Placement API is absent from that Git revision.

In an isolated copy, [Input Overlay](../scripts/test-overlay) passed 67 of 67 tests, built the desktop program and passed its private Xvfb demo against the working-tree Plasma sources. The overlay's four Linux overrides remained in its temporary staging tree. Neither consumer worktree nor pin was changed. LinX was not run here.

The [Orca regression](../scripts/native/theme/stack.py) on the same accessible binary passed all 11 existing dialog-stack focus steps, including the named confirmation and the final return through See groups to Show tip. The moving card was checked through the scene and the private AT-SPI tree. Direct Orca speech for the new position readout was not measured.

## Reproduction

Use the pinned Blood 0.0.25 and run each command under the shared Blood lock, one at a time. Preserve the preceding release separately before building the candidate. The private window checks write captures into the repository.

```sh
flock --close "$HOME/.cache/blood-heavy.lock" ./run.sh --test
for probe in plain accessible placement stack focus management; do
  flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/build "$probe"
done
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --placement
flock --close "$HOME/.cache/blood-heavy.lock" build/native/placement
flock --close "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --stack-speech
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-package HEAD --native
flock --close "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

Pass the preserved accessible executable as a second argument to `--placement` to check the old gallery and capture its baseline. Use `--layer-startup` with the same executable to alternate launches. Pass the directory containing the old focus and management binaries to [compare-root](../scripts/native/compare-root) under the same lock for the paired headless paths.
