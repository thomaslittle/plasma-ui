# Get started with Plasma

Use this guide to add Plasma to a new Blood app and open a window that shows it beside Blood's own `ui.kit`. The Linux x86-64 steps are tested. The app was also built and run with Blood 0.0.24 on [one Windows 11 machine](#what-is-proven-on-windows), without using the `winget` and `install.ps1` steps in [Windows setup](#prepare-windows). See [component coverage](coverage.md) for what Plasma includes and what you would build yourself.

## What you get

| | |
| --- | --- |
| Access | [github.com/joenilan/plasma-ui](https://github.com/joenilan/plasma-ui) is public. Cloning or depending on it needs no invitation or token. |
| Version | Plasma 0.2.0, following the `main` branch. Update when you choose with `blood pkg update plasma`. |
| Toolchain | Blood 0.0.25. See [compatibility with 0.0.24](#blood-0025). |
| License | [MIT](../LICENSE). You can use, change, share and sell it, including inside a product. Keep the copyright and permission notice in every copy or substantial portion. It comes with no warranty. Blood, wgpu-native and other dependencies have their own licenses. |
| Platforms | Linux x86-64 is tested. The app in this guide was [run on one Windows x86-64 machine](#what-is-proven-on-windows). The gallery is Linux only. |
| Stability | Experimental, with [no compatibility promise](#versions-and-stability). |

`main` has buttons, switches, checkboxes, segments, horizontal page tabs, labeled fields, searchable selects, sliders, toggles, popovers, dialogs, dragging, theme tokens and keyboard focus tools. Other guides may still call some of these local or working-tree features. They are now on `main`. [Alert Dialog](alert-dialog.md) supports cancellation and retry. The [Rust port](../rust/README.md) is a separate library in progress.

## Prepare Linux

Install Blood 0.0.25, Clang 19 or newer, a Vulkan driver and the [Linux UI development libraries](https://github.com/anomalyco/blood/blob/v0.0.25/pkg/ui/README.md#add-it-to-a-project).

You also need wgpu-native v29, and **where you install it matters**. Put the headers at `/usr/local/include/webgpu/` and `libwgpu_native.so` in `/usr/local/lib`. Blood rejects headers from a private folder when `ui` is an external package. If `/usr/local/lib` is not on your loader path, run the app with `LD_LIBRARY_PATH=/usr/local/lib`.

If you cannot install it system-wide, use the [staged build](#build-without-a-system-install).

## Prepare Windows

**Skip the wgpu-native step.** On Windows, Blood's `ui` draws with Direct3D 12 and DirectWrite, which are part of Windows. You also don't need a Vulkan driver, the Linux libraries, `LD_LIBRARY_PATH` or the staged build.

You need 64-bit Windows 10 or 11 on an x86-64 processor with AVX2. Run every command in PowerShell.

1. Install PowerShell 7, Git, LLVM and the Visual Studio C++ Build Tools. Windows may ask for administrator approval, and the Build Tools are a large download.

   ```powershell
   winget install Microsoft.PowerShell
   winget install Git.Git
   winget install LLVM.LLVM
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```

   **Use Clang 18 or newer.** Blood's Windows guide says 16, but [16 and 17 cannot build `ui`](https://github.com/anomalyco/blood/issues/8827).

2. Open a new PowerShell 7 window. Download Blood's installer, read it, then run it.

   ```powershell
   Invoke-WebRequest https://raw.githubusercontent.com/anomalyco/blood/v0.0.25/tools/install/install.ps1 -OutFile install.ps1
   notepad install.ps1
   pwsh -File install.ps1 -Version 0.0.25
   ```

   It installs to `%LOCALAPPDATA%\Programs\Blood`, replacing any version already there, and adds Blood to your user PATH. It ends with a list of tools it found. `clang.exe`, `lld-link.exe`, `Windows SDK` and `MSVC Tools` should all say `[ok]`. A warning about `LLVM-C.dll` is harmless.

3. Open another new PowerShell 7 window and load the Visual Studio build environment. Repeat this in each new window you build from. Without it, Blood [may not find installed Build Tools](https://github.com/anomalyco/blood/issues/8610).

   ```powershell
   $vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
   Import-Module "$vs\Common7\Tools\Microsoft.VisualStudio.DevShell.dll"
   Enter-VsDevShell -VsInstallPath $vs -Arch amd64 -HostArch amd64 -SkipAutomaticLocation
   blood --version
   ```

   The last line should start with `blood 0.0.25`.

4. Check Blood by itself before adding Plasma.

   ```powershell
   cd $HOME
   blood new hello
   cd hello
   blood build hello.main -o hello.exe
   .\hello.exe
   "exit $LASTEXITCODE"
   ```

   The build should print `ok: built hello.main -> hello.exe`. The program should print `hello from hello`, followed by `exit 0`. If this fails, the problem is in the Blood setup rather than Plasma.

## Create the app

Make a folder with these three files. On Windows, use a short path such as `$HOME\plasma-ab`. Blood builds [can fail](https://github.com/anomalyco/blood/issues/2108) when the project path is longer than about 90 characters.

`workspace.blood`:

```blood
Workspace {
    toolchain: "0.0.25"
    members: ["demo"]
}
```

`demo/package.blood`:

```blood
Package {
    name: "demo"
    version: "0.1.0"
    deps: [
        Dep { name: "plasma", source: .Git {
            url: "https://github.com/joenilan/plasma-ui.git",
            branch: "main", path: "plasma"
        } }
        Dep { name: "ui", source: .Blood, allow_ffi: true, allow_callbacks: ["blood_ui_live_relayout_cb"] }
    ]
}
```

`demo/demo.blood`:

```blood
namespace demo

@derive(Copy, Eq) pub enum Msg { Flip, Pick(u64), Save }
@derive(Copy) pub struct State { enabled: bool = false, mode: u64 = 0, saves: u64 = 0 }

fn draw(s: State, mut v: ui.View<Msg>) {
    let p = plasma.Palette {}
    let root = v.style(ui.Style { bg: .Some(plasma.ink(p.background)), pad: ui.Insets.all(20.0) })
    v.row("root", ui.Box { h: .Fill, gap: 24.0, style: root }) { mut v =>
        v.col("plasma", ui.Box { w: .Fixed(300.0), gap: 12.0 }) { mut v =>
            v.text("title", "Plasma", plasma.type_style(mut v, 14.0, ui.FACE_SEMIBOLD, p.text))
            plasma.setting(mut v, "save", "Auto save", s.enabled, p, .Flip)
            plasma.segments(mut v, "mode", ["Fast", "Safe"], s.mode, p, |i| .Pick(i))
            plasma.button(mut v, "go", "Save ${s.saves}", .Primary, p, .Save)
        }
        v.col("kit", ui.Box { w: .Fixed(300.0), gap: 12.0 }) { mut v =>
            v.text("title", "ui.kit", plasma.type_style(mut v, 14.0, ui.FACE_SEMIBOLD, p.text))
            ui.kit.switch(mut v, "save", "Auto save", s.enabled, .Flip, .Dark)
            ui.kit.segments(mut v, "mode", ["Fast", "Safe"], s.mode, 300.0, .Dark, |i| .Pick(i))
            ui.kit.button(mut v, "go", "Save ${s.saves}", ui.kit.ButtonStyle { kind: .Primary }, .Dark, .Save)
        }
    }
}

fn on(mut s: State, move msg: Msg, move cmds: ui.Cmds<Msg>) -> ui.Cmds<Msg> {
    match msg {
        .Flip => s.enabled = !s.enabled
        .Pick(i) => s.mode = i
        .Save => s.saves += 1
    }
    move cmds
}

pub fn main() -> u8 {
    provide { ui.WindowHost } { ui.run("A/B", 680.0, 220.0, State {}, draw, on) }
}
```

Then build and run it. On Windows, use the [PowerShell commands](#build-and-run-on-windows) instead.

```sh
blood pkg lock
blood check
blood build demo.main -o demo-app
./demo-app
```

Keep `package.lock` with the app. Both columns share one state, so changing either updates the other.

![Plasma and ui.kit versions of a switch, segments and a button, side by side](screenshots/getting-started/plasma-and-kit.png)

Plasma controls take a `plasma.Palette`. `ui.kit` controls take a `ui.tokens.Theme`. You can mix them in one view, but you must match their colors and sizes yourself.

### Build and run on Windows

From the folder containing `workspace.blood`, run these one at a time and stop at the first failure.

```powershell
blood pkg lock
blood check
blood build demo.main -o demo-app.exe
.\demo-app.exe --headless-render plasma.png --frames 2
"exit $LASTEXITCODE"
.\demo-app.exe
"exit $LASTEXITCODE"
```

| Command | Success looks like |
| --- | --- |
| `blood pkg lock` | `pkg: 11 verified dependencies` |
| `blood check` | `ok: check` |
| `blood build` | `ok: built demo.main -> demo-app.exe` |
| First run | `saved PNG: plasma.png (ok)`, a line naming `D3D12 + DirectWrite`, then `exit 0`. No window opens. The picture should show both columns. |
| Second run | A window titled A/B with both columns. Clicking a switch, segment or button changes both sides. Closing the window prints `exit 0`. |

The first run lets an agent check rendering without a desktop. Only the second run tests the window, mouse and keyboard. Text will not match the Linux screenshot exactly because Windows uses its own fonts and text rendering.

| Failure | What to do |
| --- | --- |
| `could not open 'msvcrt.lib'` or `Windows SDK or MSVC CRT libraries were not found` | Load the Visual Studio environment from [step 3](#prepare-windows) in this window, then build again. |
| `refused external package` with `clang failed without a verifiable depfile` | Check the Clang version. If it is below 18, install a newer LLVM. If Blood picks the wrong copy, set `$env:BLOOD_CC = "C:\Program Files\LLVM\bin\clang.exe"`. |
| `toolchain 0.0.25 is not installed` | Another Blood version is running. Repeat [step 2](#prepare-windows). |
| `native link failed` with `errno 13` | Close the running `demo-app.exe`, then [build again](https://github.com/anomalyco/blood/issues/4298). |
| `I/O errno 2` during the build | Move the project to a shorter path. |
| `undefined symbol: __udivti3` | This is a [Blood bug](https://github.com/anomalyco/blood/issues/9582). Add `--opt=2` to the build command. The guide app did not trigger it, either on the Windows machine below or when compiled for Windows from Linux. |
| `exit 2` and no window | Blood could not open the window. Set `$env:BLOOD_UI_FORCE_WARP = "1"` and run again. If that works, the graphics driver is the likely cause. Clear it with `Remove-Item Env:BLOOD_UI_FORCE_WARP`. |

**To report a failure**, send the first command that failed, its complete output and exit code, and the output of this block. Attach `plasma.png` if it was created. Remove your user name from any paths first.

```powershell
blood --version
& "C:\Program Files\LLVM\bin\clang.exe" --version
[Environment]::OSVersion.VersionString
"VC $env:VCToolsVersion SDK $env:WindowsSDKVersion"
(Get-CimInstance Win32_VideoController).Name
Select-String -Path package.lock -Pattern plasma-ui -Context 0,3
```

### What is proven on Windows

**Measured on 2026-12-27** on one machine: Windows 11 (10.0.26300), Clang 21.1.8, an NVIDIA graphics card and Plasma `f5205274fd5a`, starting from an empty Blood cache.

| Check | Result |
| --- | --- |
| Blood by itself, 0.0.24 | `hello from hello`, `exit 0` |
| `blood pkg lock`, `blood check` | `pkg: 11 verified dependencies`, `ok: check` |
| `blood build` for the app above | Built in 7.0 seconds (one run) |
| First run, no window | Saved the picture with both columns, `D3D12 + DirectWrite`, `exit 0` |
| Second run, window | Opened as A/B. The switch, segments and button on each side changed both sides. Closing it gave `exit 0`. |
| Keyboard | Partly checked. Tab moved focus in the left (Plasma) column only, and pressing Space changed nothing on screen. Reaching the `ui.kit` column and operating controls by keyboard are not proven. |
| Gallery tests, 0.0.24 | 162 run, 162 passed. Two could not link because they call the Linux typesetting code. |

The mouse and keyboard checks posted window messages to the app instead of using the physical devices. The app also builds without loading the Visual Studio environment from step 3 on this machine, where Blood found the Build Tools itself. Blood was unpacked from the release zip after checking its SHA-256, so the `winget` commands and `install.ps1` were not run. Screen readers, IME input, other graphics cards and Windows 10 are untested. wgpu-native was not installed or needed. Blood still calls Windows support experimental.

**The gallery does not work on Windows yet.** It and the accessible example call Linux C code for text, saved preferences and screen readers, with no Windows version. `run.sh` and everything in `scripts/` also need Linux. The [drag example](../examples/drag/) has no Linux-only code and compiled for Windows from Linux, but nobody has linked or run it on Windows.

### If the window does not open on Linux

| Symptom | Cause |
| --- | --- |
| The build succeeds, then the app exits with status 2 and reports `built without the wgpu-native v29 renderer` | Blood did not find the wgpu-native headers. `blood check` cannot catch this. |
| The build stops with `refused external package` and `webgpu.h is outside package root` | A `BLOOD_CC` wrapper points to a private wgpu-native folder. Install it system-wide or use the staged build. |

Blood's `ui` package causes both, so an app that uses only `ui.kit` needs the same setup.

## Build without a system install

This section is for Linux only.

This copies Blood's UI sources into a temporary workspace, where Blood accepts a private wgpu-native folder. Put matching `blood` and `plasma-ui` checkouts beside `demo`, and check out the Plasma revision you want. Place wgpu-native in `plasma-ui/build/wgpu-native`, with `include/webgpu/` and `lib/` inside it.

```sh
git clone --depth 1 --branch v0.0.25 https://github.com/anomalyco/blood.git
git clone https://github.com/joenilan/plasma-ui.git
mkdir -p stage/pkg
cp -R blood/pkg/{abi,color,gpu,motion,ui,verify} stage/pkg/
cp -R plasma-ui/plasma demo stage/
sed -i 's/, source: \.Blood//; s/, allow_callbacks: \["blood_ui_live_relayout_cb"\]//' stage/plasma/package.blood
cat > stage/demo/package.blood <<'EOF'
Package {
    name: "demo"
    version: "0.1.0"
    deps: [
        Dep { name: "plasma" }
        Dep { name: "ui", allow_ffi: true }
    ]
}
EOF
cat > stage/workspace.blood <<'EOF'
Workspace {
    toolchain: "0.0.25"
    members: [
        "plasma", "demo", "pkg/abi", "pkg/color", "pkg/gpu", "pkg/motion",
        "pkg/verify", "pkg/ui", "pkg/ui/authority", "pkg/ui/doc", "pkg/ui/handoff",
        "pkg/ui/render_plan", "pkg/ui/tokens"
    ]
}
EOF
export BLOOD_CC="$PWD/plasma-ui/scripts/wgpu-cc"
(cd stage && blood build demo.main -o ../demo-app)
./demo-app
```

To see every Plasma control instead, on Linux, [run the gallery](../README.md#build-and-run-the-example). It handles this staging itself.

## Blood 0.0.25

**Measured on 2026-12-27** on one Linux x86-64 machine, using the official 0.0.25 release after checking its SHA-256.

| Check | 0.0.24 | 0.0.25 |
| --- | --- | --- |
| Earlier revision `83417068f153`: fetch from GitHub with an empty cache, then `blood check` | Pass | Pass |
| Earlier revision: app above, system wgpu-native, on a private X display | Opens | Opens |
| Earlier revision: app above, staged build, on a private X display | Opens | Opens |
| Current library with Tabs and Alert Dialog, Linux gallery tests | 164 of 164 | 164 of 164 |
| [Alert Dialog](alert-dialog.md#compatibility) in private Xvfb windows, keyboard, pointer and Orca | Pass | Pass |

Blood's `pkg/` sources, including `ui`, are identical in the two releases. The 0.0.25 API report lists no added, changed or removed APIs, and its notes list no breaking changes. No Plasma-specific problem appeared in these checks.

The [workspace](../workspace.blood) now selects 0.0.25. On Linux, use `blood toolchain install 0.0.25` to add it alongside an existing Blood installation. Update the [SDK checkout](../README.md#linux-prerequisites) too. The gallery uses the workspace version even when the default compiler differs. See the [Linux migration checks](consumer.md#current-blood-0025-workspace). The Windows results above cover 0.0.24 only.

## Versions and stability

Plasma makes no compatibility promise. The [changelog](../CHANGELOG.md) records changes for applications. There is no deprecation period or release schedule. Blood also describes itself as early pre-alpha, with no backward compatibility before 1.0.

- **Update when you are ready.** `package.lock` keeps the same commit until you run `blood pkg update plasma`. To hold one commit permanently, use `rev` instead of `branch`. The version number alone does not identify the code. `main` has 22 more library files than `83417068f153`, and both say 0.2.0.
- **Read before updating.** The [migration notes](api.md#migrating-from-010) list known source changes since 0.1.0. Compare `plasma/` between revisions for anything newer.
- **Expect visual changes.** Regular button height went from 27 points in `83417068f153` to 28 on `main`.
