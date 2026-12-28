# Toggle and Orca

## Speech regression

**Measured on 2026-12-27.** The local LinX trial reported missing speech for Mute. Plasma reproduced it independently in the gallery with the optional Linux accessibility package, stock Blood 0.0.24, private Xvfb and a private accessibility bus. The [speech test](../scripts/native/theme/toggle.py) reads the utterances delivered to the eSpeak NG module through Speech Dispatcher. Audio stays in the temporary directory. The trace includes key echo.

| Action | Before | After |
| --- | --- | --- |
| Tab from Voice | tab, Mute voice, button, unchecked | tab, Mute voice, toggle button not pressed |
| Space | space | space, pressed |
| Tab to Music and Shift+Tab back | left shift, Mute voice, button | left shift, Mute voice, toggle button pressed |
| Enter | return, unchecked | return, not pressed |
| Tab to Music and Shift+Tab back | left shift, Mute voice, button, unchecked | left shift, Mute voice, toggle button not pressed |

The state was present in the Blood tree and its debug speech. AT-SPI had CHECKED on a push button, with an empty description for the pressed state. Orca's toggle-button generator handles PRESSED. Adding a second string to the Blood value would have duplicated the debug state and left the role ambiguous.

[Toggle](../plasma/toggle.blood) keeps the same public control path, label and messages. Its existing decorative sibling carries a private key. The [optional bridge](../linux/atspi/bridge.blood) matches both IDs under the same parent in a single forward pass over Blood's declaration order. Blood 0.0.24 `Access.diff` emits a subsequence in that order, including complete reorders. Only the private packed copy uses role 254. [ATK](../linux/atspi/tree.h) exports TOGGLE_BUTTON and PRESSED, suppressing duplicate descriptions and CHECKED on that role. The [C regression test](../scripts/native/atspi/entry_test.c) also exercises ordinary checked push buttons, action count, role replacement and disabled state.

Use matching local versions of both packages. Older controls have no marker. Keep a stable ID per logical control type. The bridge receives changed nodes only. Generic Blood still exposes a checked button. The [Linux slider reader](slider.md#linux-slider-reader) handles the neighboring faders separately. These measurements cover the Plasma gallery. LinX has its own install and pin.

## Cost

**Measured.** The [native samples](toggle-native.csv) compare the previous Portal release and the Toggle-only revision in separate private Xvfb sessions, 820 × 486, 96 dpi, 1×, one run per revision and theme, AT-SPI active without Orca. The accessible release grew from 1,731,088 to 1,735,184 bytes. RSS rose 420 KiB in dark and 552 KiB in light. Startup varied from 753 to 1,694 ms. The [captures](screenshots/README.md#toggle) match byte for byte in each theme.

Each three-second idle interval had zero presentations, zero tracked native allocations and one poll return. Candidate idle CPU was 0.02128% and 0.02681% of one core. Eight Space presses gave eight successful presentations in each sample. Tracked native requests went from 1,490 to 1,234 in dark and 1,498 to 1,242 in light. CPU per key rose from 9.34 to 11.44 ms in dark and fell from 16.56 to 11.66 ms in light. The presentation call alone used 8.34 to 10.12 ms and 15.06 to 10.48 ms respectively. One sample each cannot establish a speed change or hardware latency.

The [release scene probe](../scripts/native/slider.blood) recorded 90.243 µs per warmed update across 1,000 toggles and zero Blood heap requests. This excludes native publication, rendering and presentation.

## Reader coverage

The first broad Orca run reached Typography and stopped at an obsolete push-button assertion. [Typography](../examples/gallery/examples.blood) is also a Toggle. The reader expected its old fallback. The new [assertion](../scripts/native/atspi/client.py) requires TOGGLE_BUTTON without PRESSED or CHECKED when Typography is off. Ordinary checked controls retain their existing assertions. The [tokens](../scripts/native/theme/check.py), [density](../scripts/native/theme/density.py) and [direction](../scripts/native/theme/direction.py) probes check PRESSED on their respective toggles.

**Measured on the final local gallery.** The focused Mute speech test passed again. The independent AT-SPI and full Orca checks passed after correcting the Typography assertion, including the existing checks for duplicate utterances. Private token checks passed for dark, light and high contrast. Density, direction and localization passed for dark Regular and light Compact. The auxiliary runs used a temporary output directory to preserve earlier captures.

The local source SHA-256 identifiers below describe the matched changes for a future consumer test. They do not identify a released package.

| File | SHA-256 |
| --- | --- |
| `plasma/toggle.blood` | `78fb051520d5672a8f8b996be5d80d24831163ef2f167b2341c074916aa0f334` |
| `linux/atspi/bridge.blood` | `e31b8b79a04bd06940aa7e1896cfd1c9f6d94889707aa103ce24dc50e4908a23` |
| `linux/atspi/tree.h` | `64638c616139969b0b53e9e9df58462a137fa4b72de1b96a8f9dadcce3ab2fe0` |

## Repeat

Run each command under the shared Blood lock. To reproduce the earlier behavior, append the absolute path to the saved pre-change accessible binary to either theme check.

```sh
scripts/native/build accessible
scripts/native/theme/check --toggle-speech
scripts/native/theme/check --toggle
PLASMA_ORCA=1 scripts/native/atspi/check
scripts/native/build slider
build/native/slider
```

## LinX consumer confirmation

**Measured by LinX on Blood 0.0.24.** With local Plasma `1ecfb2a8` and staged AT-SPI `e35927dd`, a private 660 × 470 Xvfb Orca run heard “pressed” on Space, “toggle button pressed” after returning focus, “not pressed” on Return and “toggle button not pressed” on the next refocus of Mute Link Out. The Toggle Button role and PRESSED bit agreed. Faders still exposed the button fallback. These were consumer observations, independent of the gallery tests.
