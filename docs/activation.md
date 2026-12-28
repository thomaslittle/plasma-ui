# Wayland activation for Blood 0.0.25

This opt-in Linux adapter lets an application send one launcher token to the Wayland surface that owns the requested window. It works with a new window, a restored window or an existing background window. It leaves Plasma's package, the normal gallery, the installed compiler and the original Blood checkout unchanged. It adds no shortcut listener, portal session or polling timer.

[Blood issue #4823](https://github.com/anomalyco/blood/issues/4823) tracks native activation. When the pinned host supports it, remove the staging step and use the upstream call at the same destination. Retest keyboard focus and cancellation before dropping the fallback.

## Staging

The [stager](../scripts/stage-activation) makes a new `pkg/ui` in an existing temporary workspace. Use it **in place of copying the ui directory** during the native Linux build. Keep the existing workspace members and the other SDK dependencies. The following example matches the LinX console staging layout.

```sh
mkdir -p "$stage/pkg"
cp -R "$sdk"/pkg/{abi,color,gpu,motion,svg,verify,xml} "$stage/pkg/"
"$plasma/scripts/stage-activation" "$sdk" "$stage"
```

The inputs are the Blood checkout and temporary workspace root. The helper checks four SDK file hashes against 0.0.25 at `427981f4d5a53da52eaa1f70b75170bd23c2de46` and refuses to overwrite an existing UI directory. It requires Python 3, wayland-scanner and the installed xdg-activation-v1.xml from wayland-protocols or Qt 6. Set `PLASMA_ACTIVATION_XML` for another trusted location. The generated bindings exist only in the staged copy. The [native implementation](../linux/activation/activation.inc) uses Blood's existing generation-checked window handle and the destination's own registry and surface. It binds the protocol on demand, submits a request and releases the protocol object. There is no extra round trip in the receiving path.

## Using the API

The [extension](../linux/activation/activation.blood) adds methods to the staged `ui.Window`. Provide `ui.WaylandHost` in the application host. Call on the window's owner thread. For a hidden window call `set_visible(true)`, invalidate and submit the first new frame before activating. For a newly opened window, process configure and submit the first frame. For an already mapped window, request activation directly. Availability checks that the host has a configured, visible, key-capable Wayland surface and that the compositor advertises the protocol. The caller still owns first-frame ordering.

```blood
// bytes holds one complete token matched to this window and opening.
let result = window.request_wayland_activation(mut bytes[0..n])
```

Use `window.can_activate_wayland()` to check a destination before transferring ownership. The call takes a mutable slice of 1–4095 UTF-8 bytes without a NUL terminator. This upper bound is local to the adapter. Validate the received length against the buffer before slicing. The method clears the supplied slice on **every** outcome. Discard any other copies. Never log the token, include it in telemetry, enable Wayland protocol tracing with real launch data or retry it.

| Result | Meaning |
| --- | --- |
| `.Queued` | The request entered the client's Wayland connection. The compositor decides what to do. Observe actual focus events if needed. |
| `.Unavailable` | No usable target or protocol. Examples include hidden windows, closed windows, non-key HUDs, X11 and headless hosts. |
| `.Invalid` | The slice was empty, oversized, contained NUL or failed UTF-8 validation. |
| `.Failed` | Binding or flushing failed. The request might already have left the process. |

The [Wayland protocol](https://wayland.app/protocols/xdg-activation-v1) permits the compositor to ignore a request. A timeout after sending cannot establish failure. Avoid launching a second copy when a request has been sent.

## LinX handoff

The primary owns tray, shortcut and second-launch decisions. Keep Show and Sound Map as distinct destinations. A ready child should receive only the token for its own opening over a private single-use handoff. Do not put tokens in meter frames or audio commands. Reject stale requests after a child restart or surface replacement. On cancellation, close, failure or timeout, discard the pending bytes. Keep opening, active and fading overlays with the same owner. An unsupported backend can use the existing fallback before handing off the request.

**Measured in an isolated source check.** The console snapshot with main.blood SHA-256 starting `9a98513f` passed Blood check and lint with the staged UI. A second check inserted calls against a temporary buffer at the console and map presentation sites and passed with zero lint findings. This checked type compatibility only. The test copy had no token producer. LinX integration, the real primary, tray, shortcut registration, second launch, cross-process delivery, hardware audio and replacement of the installed application are separate checks for the LinX project.

**Measured by the LinX team, reported separately.** The Blood 0.0.24 staged UI with digest beginning `306a3910` loaded on private Sway. On virtual KWin the graphical primary routed both tray and second-launch requests to Show and Map. The team observed keyboard leave and return, existing-window activation, reopening, rapid dismissal reversal, host loss and fallback. The audio worker, watcher and shortcut portal were simulated. This separate integration result leaves physical desktop behavior and hardware audio unverified.

## Verification

Run from the Plasma root with the [native prerequisites](../README.md#linux-prerequisites), KWin, wayland-info and Xvfb installed. The [fixture](../scripts/native/activation/main.blood) uses synthetic windows on a private virtual display. Only the fixture builds the [test issuer](../scripts/native/activation/issuer.inc). It obtains a fresh token from the compositor using the focused client's input serial. The two windows use separate Wayland connections inside one process. No token value is printed or saved.

```sh
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" scripts/native/activation/staging-check
flock --close "$lock" scripts/native/activation/build
flock --close "$lock" scripts/native/activation/check
```

**Measured on 2026-12-27.** Staging passed the overwrite and source mismatch checks. Clang accepted the staged host with warnings as errors. Blood check, clean fixture lint, one release buffer-validation test and the release build passed. In three private 960 × 720 KWin sessions, a previously unfocused window received keyboard focus and its sibling lost it, then a fresh request reversed the transfer. All six existing-window requests used zero Blood heap allocations. Each session also opened an exclusive edge-anchored panel, observed focus on it and saw focus return after closing. An exclusive panel can receive focus by policy, so this case proves compatibility only. Hidden refusal, restore with a fresh token, closed handles, non-key HUDs and buffer clearing passed. Each settled interval of at least two seconds had zero additional Window.present calls and zero Blood heap allocations across both windows. This measures calls at the host boundary. Native library allocations and GPU timing were outside the probe. Three private Xvfb runs returned Unavailable as expected.
