# Gallery and development

[Plasma UI](../README.md) · [Run the gallery](#build-and-run-the-example) · [Linux prerequisites](#linux-prerequisites) · [Package setup](#use-plasma-in-a-blood-package) · [Project status](#project-status) · [Verify](#verify)

The [gallery](../examples/gallery/) is a working consumer of the [library](../plasma/). Each component page pairs an interactive example with the Blood code behind it. Choose dark, light or high contrast, then switch between regular and compact density. The [standalone drag board](gestures.md) demonstrates group selection, pointer capture and drop targets in the local workspace.

Haiwire inspires the charcoal surfaces and cyan focus rings, Jawjack the lilac accents and LinX the compact groups of controls. See the [design guidance](../AGENTS.md#design-and-performance).

## Explore the controls

| Mixed selection | Keyboard navigation |
| --- | --- |
| [![Select all with one file type checked and one locked](screenshots/semantics/after/dark-checkbox.png)](screenshots/semantics/after/dark-checkbox.png) | [![Keyboard focus moves independently of the selected tool](screenshots/direction/rtl-light.png)](screenshots/direction/rtl-light.png) |
| Press Space on **Select all**. Tab skips the disabled option. | Turn on **RTL**, press Ctrl+K and use Left. Enter selects the focused tool. |

- **Forms** include labeled inputs, validation feedback, disabled settings, segmented choices and searchable lists. Try filtering the device picker with `clavier`.
- **Languages** on the Device picker page opens a [localized application list](localization.md). Open Studio Monitor, type `stu` and press Ctrl+L to cycle through English, German and Polish with the filter still focused.
- **Adaptive layouts** use the width available inside the sidebar and margins. Open **Device picker → Layout**, resize the gallery and watch the controls switch between a row and a stack. The [same container](api.md#adaptive-layout) arranges the session preview switches.
- **Motion** on the Switch page demonstrates [interruptible transitions](api.md#motion). Toggle **Loop outro** twice quickly to reverse the slide. Choose Reduced or Instant to skip the movement.
- **Typography** on the Text field page shows [prepared Linux labels](api.md#prepared-linux-text). Try 150% and turn off Two lines. The rocket, mixed Hebrew and English heading and shortened paragraph share their measured bounds with the accessibility tree.
- **Focus** examples cover nested dialogs, focus return after removal, roving keyboard focus, shortcuts and [scoped reading direction](direction.md).
- **Input Overlay** combines an activity chart, settings and a source editor in an offline simulation. It never opens an input device or sends network traffic.

| [Dark session preview](overlay.png) | [Light session preview](overlay-light.png) |
| --- | --- |
| ![Dark simulated input session](overlay.png) | ![Light simulated input session](overlay-light.png) |

## Build and run the example

The gallery runs on Linux only. On Windows, [build the starter app](getting-started.md#prepare-windows) instead. With the [Linux prerequisites](#linux-prerequisites) installed, start the gallery from the repository root.

```sh
./run.sh
```

In **Appearance**, select **System** to follow the desktop or choose Dark, Light or High contrast. The gallery remembers mode, accent and density. **Local preview** can use another palette without changing the window. [Theme preferences and Linux behavior](theme.md) are available in this working tree.

Use **Compact** in any component header to see the same example at the other density. The [density guide](density.md) covers hit areas, spacing, wrapped labels and narrow windows.

Open **Appearance → Tokens** to compare inherited controls with a Square or Soft variant. Use the arrow keys to switch presets. The [token guide](tokens.md) shows how to change type, spacing, corners, shadows and interaction states for one part of an app.

Use `./run.sh --build` to compile without opening a window. Use `./run.sh --rebuild` after changing native dependencies. Set `PLASMA_BACKEND=x11` to select X11 or XWayland.

For screen-reader access in this working tree, use `./run.sh --accessible`. This builds a separate release example on the same gallery. It requires the ATK, ATK Bridge and GIO development packages, plus an AT-SPI service for desktop delivery. Use `./run.sh --accessible --build` for a build only or `./run.sh --accessible --test` for private Xvfb checks. The [Linux adapter](api.md#optional-linux-screen-reader-bridge) is a separate package. The default launcher and core library keep their existing dependencies.

### Linux prerequisites

For live desktop appearance changes, build with the libsystemd development headers and run with the XDG Settings portal. If either is unavailable, System falls back to dark. Explicit choices and local previews work independently. The gallery stores choices under `$XDG_CONFIG_HOME/plasma-ui-gallery/appearance`, defaulting to `$HOME/.config/plasma-ui-gallery/appearance`. The Plasma library has no storage or desktop dependency of its own.

- Install [Blood 0.0.25](https://github.com/anomalyco/blood/releases/tag/v0.0.25), Bash, Git, Clang 19 or newer, a Vulkan driver, wgpu-native v29 and the [Linux UI development libraries](https://github.com/anomalyco/blood/blob/v0.0.25/pkg/ui/README.md#add-it-to-a-project).
- The local gallery uses PangoCairo development headers and `pkg-config` for its Typography example. Check `pkg-config --cflags --libs pangocairo`. Install fonts covering Hebrew and emoji to reproduce the samples. Consumers using only the core `plasma` package keep their existing dependencies.
- Put `blood` on your PATH or in `$HOME/.blood/bin`. Set `BLOOD_SOURCE` to the absolute path of a trusted [Blood v0.0.25 checkout](https://github.com/anomalyco/blood/tree/v0.0.25). The pinned commit is `427981f4d5a53da52eaa1f70b75170bd23c2de46`. The [launcher](../scripts/blood-env) also looks in `build/blood-0.0.25`, `build/blood` and `$HOME/git/blood-lab/blood-0.0.25`.
- For the bundled Clang wrapper, place the wgpu-native header at `build/wgpu-native/include/webgpu/webgpu.h` and the library at `build/wgpu-native/lib/libwgpu_native.so`. The wrapper also checks `$HOME/git/blood-lab/tools/wgpu-native`. A system install or your own `BLOOD_CC` wrapper also works if it provides the same renderer.

For a fresh setup with the compiler and native libraries already installed, clone Plasma and the matching Blood sources together.

```sh
git clone https://github.com/joenilan/plasma-ui.git
cd plasma-ui
git clone --depth 1 --branch v0.0.25 https://github.com/anomalyco/blood.git build/blood-0.0.25
./run.sh
```

The launcher selects the compiler for its child processes and downloads nothing. It stages the matching Linux UI sources in a temporary workspace because Blood restricts native headers outside external packages. See the [native build notes](consumer.md#current-blood-0025-workspace).

## Use Plasma in a Blood package

Add these entries to the application's `deps` array in `package.blood`. This follows `main`. Your lockfile holds the current commit until you run `blood pkg update plasma`. The package lives in the `plasma` subdirectory. The application grants native access directly to Blood's UI package.

```blood
Dep { name: "plasma", source: .Git {
    url: "https://github.com/joenilan/plasma-ui.git",
    branch: "main", path: "plasma"
} }
Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
```

On Linux, opening a window also needs wgpu-native where Blood accepts it. [Get started](getting-started.md) has a complete app, that setup and Blood 0.0.25 results. [Component coverage](coverage.md) lists what Plasma lacks and what Blood already provides.

Run `blood pkg lock`, inspect `blood pkg info plasma` and run `blood check`. Keep `package.lock` with the application. Use `blood pkg fetch` on a fresh checkout. Inside this workspace the [gallery manifest](../examples/gallery/package.blood) uses `Dep { name: "plasma" }` instead.

Here is a switch that sends a message when activated.

```blood
namespace demo

pub enum Msg { Flip }
pub struct State { enabled: bool = false }

pub fn draw(s: State, mut v: ui.View<Msg>) {
    let p = plasma.Palette {}
    plasma.setting(mut v, "save", "Auto save", s.enabled, p, .Flip)
}
```

Handle `.Flip` in the application's update function and draw again with the new value. See the [gallery model](../examples/gallery/model.blood), [examples](../examples/gallery/examples.blood) and [migration notes](api.md#migrating-from-010).

## Project status

The [progress tracker](PROGRESS.md) records every verified checkpoint. The [parity audit](PARITY.md) defines completion and orders the work. Run `./scripts/check-parity` to see the current task without compiling Blood.

- **Slot** lets a parent add shortcuts and accessible values directly to a control. Search for “Slot” in the gallery to try the [workspace example](api.md#slot).
- **Popup** connects [anchored panels](api.md#popup) to the window stack. Open **Focus trap → Placement → Anchor**. Press Tab and Escape or click outside. Focus returns to Anchor.
- **Alert Dialog** adds [cancel-first confirmation](api.md#alert-dialog) with a cancellable pending state. Open **Confirmation → Clear history** to try a simulated failure and Retry. See the [gallery captures](screenshots/README.md#alert-dialog).
- **Dialog** keeps [Close and the title](api.md#dialog) visible while long content scrolls. Open **Focus trap → Open shortcuts → Workspace**. Press Shift+Tab to reach the last action and Escape to return. See the [private gallery captures](screenshots/README.md#dialog).
- **Menus** open from a button, a split button or [a right click](api.md#menu). Open **Button → Menus**. Try the arrow keys, a submenu, typed letters and Escape.
- **Popover** opens [named controls](api.md#popover) from **Focus trap → Popover → View options**. Change the visible file columns. Try Tab in both modes, press Escape to return, or lock the trigger.
- **Placement** keeps an anchored card inside the [available area](api.md#placement-and-collision). Open **Focus trap → Placement → Anchor** and press Down, then Right. Try the same corners in RTL.
- **Overlay and dialog stack** keeps nested focus and dismissal in [one window root](api.md#overlay-and-dialog-stack). Try **Focus trap → Show tip → See groups → Navigation → Pin group**.
- **Dismissable Layer** routes [outside clicks, Escape and Close](api.md#dismissable-layer) to the current dialog. Search for “outside” and compare Navigation and Workspace.
- **Portal** renders a surface outside a scrolling container. Search for “Portal” in the gallery for [a keyboard tip and nested dialogs](api.md#portal).
- **Root View** shares theme, focus return and announcements across a window’s content and active layer. Search for “Root View” in the local gallery to try [nested dialogs and focus return](root.md#gallery-and-reader).
- **Accessibility** includes named fields, mixed states, [pressed-state speech for Toggle](toggle.md), live announcements and focus management. The [opt-in Linux gallery](semantics.md#linux-package-verification) passed private Orca checks in both themes, bus restart, multiple windows and Wayland geometry tests. Stock Blood leaves screen-reader delivery disabled. The optional adapter is local to this checkout.
- **Performance** is checked with release builds, idle presentation counts and allocation probes. The [measurements](semantics.md#performance) distinguish scene updates from GPU and display latency.
- **Consumers** can follow `main` as shown above. Input Overlay still uses an earlier, checksum-verified snapshot. The [consumer guide](consumer.md) explains compatibility and the remaining migration.

## Verify

Select the matching toolchain with `source scripts/blood-env`. On a cold cache run `blood pkg fetch` before the offline check. To use a local source mirror, set `BLOOD_PKG_OFFICIAL_REPO` to the trusted Blood Git checkout consistently from the first fetch.

```sh
source scripts/blood-env
blood --frozen pkg fetch --offline
blood check
blood lint plasma
blood lint examples/gallery
blood lint examples/drag
blood lint linux/atspi
blood lint examples/accessible
./run.sh --test
./scripts/native/build drag
./scripts/check-parity
./scripts/test-package HEAD
```

The package check needs jq and a matching Blood Git checkout. Add `--native` after the revision to build the resolved package with the Linux staging helper and exercise it on private Xvfb. The [native prerequisites](native.md#repeat-locally) also apply. The optional `./scripts/test-overlay` checks a trusted local Input Overlay checkout using a temporary copy.

Run `flock --close "$HOME/.cache/blood-heavy.lock" ./scripts/test-contracts` for [component comparisons and performance budgets](profiling.md) across the plain and screen-reader galleries. See the [idle audit](idle.md) for the static-scene regression check and the [native probes](native.md) for rendering and accessibility tests. Follow the [project rules](../AGENTS.md) for the shared Blood lock and review process. The [screenshot guide](screenshots/README.md) explains how to refresh the gallery captures.
