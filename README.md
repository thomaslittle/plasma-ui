<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/lockup-dark.svg">
  <img src="docs/brand/lockup-light.svg" alt="Plasma" width="260">
</picture>

Plasma is a GPUI-style framework for native desktop apps in [Blood](https://github.com/anomalyco/blood).

Open a native window without a web view. Typed messages keep your app in control, with focus and keyboard navigation built in.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/density/after-appearance-light.png">
  <img src="docs/screenshots/density/after-appearance-dark.png" alt="The Plasma gallery showing theme, accent and density controls" width="760">
</picture>

## Your first window

Use the [starter files](docs/getting-started.md#create-the-app) and save this as `demo/demo.blood`.

```blood
namespace demo

@derive(Copy, Eq) pub enum Msg { Flip }
@derive(Copy) pub struct State { enabled: bool = false }

fn draw(s: State, mut v: ui.View<Msg>) {
    let p = plasma.Palette {}
    let root = v.style(ui.Style { bg: .Some(plasma.ink(p.background)), pad: ui.Insets.all(20.0) })
    v.col("root", ui.Box { h: .Fill, style: root }) { mut v =>
        plasma.setting(mut v, "save", "Auto save", s.enabled, p, .Flip)
    }
}
fn on(mut s: State, move msg: Msg, move cmds: ui.Cmds<Msg>) -> ui.Cmds<Msg> {
    match msg { .Flip => s.enabled = !s.enabled }
    move cmds
}
pub fn main() -> u8 {
    provide { ui.WindowHost } { ui.run("Preferences", 320.0, 120.0, State {}, draw, on) }
}
```

<img src="docs/screenshots/first-window/preferences.png" width="320" alt="Auto save switch in the Preferences window">

**Try it**<br>
The switch starts off. The picture shows it on. Try Tab and Space, or click Auto save. The switch sends `.Flip`. Your app changes one Boolean and redraws.

[Build and run](docs/getting-started.md#create-the-app)

## Explore the gallery

<table>
<tr>
<td width="50%"><a href="docs/slider.md"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/first-window/gain-dark.png">
  <img src="docs/screenshots/first-window/gain-light.png" alt="Voice, Music and Game gain" width="400">
</picture><br><strong>Sliders</strong></a></td>
<td width="50%"><a href="docs/dialog.md"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/first-window/shortcuts-dark.png">
  <img src="docs/screenshots/first-window/shortcuts-light.png" alt="Keyboard shortcuts dialog" width="400">
</picture><br><strong>Dialog</strong></a></td>
</tr>
<tr>
<td width="50%"><a href="docs/popover.md"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/first-window/columns-dark.png">
  <img src="docs/screenshots/first-window/columns-light.png" alt="Choose visible columns" width="400">
</picture><br><strong>Popover</strong></a></td>
<td width="50%"><a href="docs/semantics.md#scene-contracts"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/first-window/checks-dark.png">
  <img src="docs/screenshots/first-window/checks-light.png" alt="Mixed, selected and disabled boxes" width="400">
</picture><br><strong>Checkbox</strong></a></td>
</tr>
</table>

| Group | Ready | Partly | Planned |
| --- | --- | --- | --- |
| [Navigation](docs/keyboard.md) | Keyboard navigation, Focus management, Focus Trap | Tabs, Menu, Context Menu, Command | — |
| [Forms](docs/semantics.md) | Button, Toggle, Switch, Checkbox, Radio, Input, Textarea, Number Input | Select, Slider, Calendar, Date Picker, Time Field | Color Picker |
| [Overlays](docs/stack.md) | Popup, Popover, Dialog, Alert Dialog, Tooltip, Hover Card, Sheet, Drawer, Toast | — | — |
| [Content](docs/api.md) | Card, Badge, Tag, Avatar, Image, Progress, Skeleton, Typography | Table, Data Table | — |

[All capabilities and remaining work](docs/PARITY.md) · [Gallery in light](docs/screenshots/density/after-appearance-light.png) · [Gallery in dark](docs/screenshots/density/after-appearance-dark.png)

## Accessibility

- [Navigate by keyboard](docs/keyboard.md) and skip disabled items.
- [Restore focus](docs/management.md) when a dialog closes or its opener disappears.
- [Announce changes](docs/api.md#live-announcements) after the app commits them.
- [Try the Linux screen-reader bridge](docs/semantics.md) with `./run.sh --accessible`.

<a name="use-plasma-in-a-blood-package"></a>

## Install

Plasma 0.2.0 is experimental. Add these dependencies to `package.blood` for Blood 0.0.25.

```blood
Dep { name: "plasma", source: .Git {
    url: "https://github.com/joenilan/plasma-ui.git",
    branch: "main", path: "plasma"
} }
Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
```

Run `blood pkg lock` and `blood check`. See [Linux setup](docs/getting-started.md#prepare-linux) or the [Windows starter](docs/getting-started.md#prepare-windows).

<a name="build-and-run-the-example"></a><a name="linux-prerequisites"></a><a name="verify"></a><a name="project-status"></a><a name="explore-the-controls"></a>

[Gallery and launcher](docs/gallery.md#build-and-run-the-example) · [Linux prerequisites](docs/gallery.md#linux-prerequisites) · [Verify](docs/gallery.md#verify) · [Project status](docs/gallery.md#project-status) · [API](docs/api.md) · [Screenshots](docs/screenshots/README.md)

## License

Plasma UI is available under the [MIT License](LICENSE). Blood, wgpu-native and other dependencies have their own licenses.
