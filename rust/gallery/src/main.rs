#[cfg(feature = "scene-audit")]
#[path = "../examples/support/mod.rs"]
mod support;
#[cfg(feature = "scene-audit")]
static ROW_CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
use gpui::{
    component::{input::InputState, slider::SliderState},
    prelude::*,
    *,
};
use plasma_ui::{Accent, Action, CheckState, Confirmation, FieldNote, Icon, Mode, Plasma, Tone};
mod anchors;
mod batch;
mod columns;
mod demos;
mod keyboard;
mod layers;
mod layout;
mod menus;
mod modals;
mod previews;
mod typography;

mod details;
mod disclosure;
mod keys;
mod markers;
mod meters;

mod content;
mod drawer;
mod loading;
mod sheet;
struct Gallery {
    sheet: sheet::Demo,
    drawer: drawer::Demo,
    content: content::Demo,
    loading: loading::Demo,

    markers: markers::Demo,
    keys: keys::Demo,
    details: details::Demo,
    disclosure: disclosure::Demo,
    meters: meters::Demo,

    previews: previews::Previews,
    tab_index: usize,
    tab_options: plasma_ui::segments::TabOptions,
    modals: modals::Modals,
    columns: columns::Columns,
    menus: menus::Menus,
    anchors: anchors::Anchors,
    batch: batch::Demo,
    keyboard: keyboard::Demo,
    layout: layout::Demo,
    typography: typography::Demo,
    layers: layers::Layers,
    root_fixture: bool,
    search: plasma_ui::search::SearchSelect,
    result: usize,
    ui: Plasma,
    page: usize,
    filter: Entity<InputState>,
    name: Entity<InputState>,
    level: Entity<SliderState>,
    count: usize,
    files: [bool; 2],
    profile: usize,
    versions: [FocusHandle; 3],
    offset: u64,
    device: usize,
    confirmed: Option<bool>,
    tone: Tone,
    enabled: bool,
    show_keys: bool,
    muted: bool,
    handles: [FocusHandle; 3],
    order: Vec<usize>,
}

struct Page {
    title: &'static str,
    hint: &'static str,
    icon: Icon,
    method: &'static str,
    render: fn(&Gallery, Plasma, &mut Context<Gallery>) -> Div,
}

macro_rules! demo {
    ($icon:ident, $method:ident, $title:literal, $hint:literal) => {
        Page {
            title: $title,
            icon: Icon::$icon,
            hint: $hint,
            method: concat!("fn ", stringify!($method), "("),
            render: Gallery::$method,
        }
    };
}
const PAGES: &[Page] = &[
    demo!(
        Appearance,
        appearance,
        "Appearance",
        "Choose an accent to update the whole gallery."
    ),
    demo!(
        Plasma,
        icons,
        "Icons",
        "The 16 Plasma glyphs at their original size."
    ),
    demo!(
        Button,
        buttons,
        "Button",
        "Clear the list to see disabled actions. Add an item to enable them again."
    ),
    demo!(
        Checkbox,
        checkbox,
        "Checkbox",
        "Select all follows both file options. Protected files is disabled."
    ),
    demo!(
        Segments,
        segments,
        "Segmented control",
        "Choose a version with the pointer or arrow keys."
    ),
    demo!(
        Switch,
        switches,
        "Switch",
        "Turn off the keyboard to disable the shortcut switch."
    ),
    demo!(
        Text,
        text_field,
        "Text field",
        "Edit the source name or clear it to see validation."
    ),
    demo!(
        Status,
        status,
        "Status",
        "Choose a state to change the status and inline notice."
    ),
    demo!(
        Device,
        picker,
        "Device picker",
        "Use Previous and Next to cycle through local examples."
    ),
    demo!(
        Notice,
        confirmation,
        "Confirmation",
        "Open the dialog and choose Cancel or Start test."
    ),
    demo!(
        Activity,
        activity,
        "Activity chart",
        "Advance the simulated input history by one sample."
    ),
    demo!(
        Return,
        focus,
        "Focus recovery",
        "Tab to an action and press Enter to remove it. Restore brings all three back."
    ),
    demo!(
        Slider,
        slider,
        "Slider",
        "Drag the thumb to adjust the volume."
    ),
    demo!(
        Button,
        toggles,
        "Toggle",
        "Press Mute to change its state. Solo is disabled."
    ),
    demo!(
        Monitor,
        labels,
        "Layout & labels",
        "Compose rows, columns, labels and separators inside a panel."
    ),
    demo!(
        Monitor,
        layout,
        "Adaptive layout",
        "Compare the same controls in wide and narrow containers."
    ),
    demo!(
        Keyboard,
        keyboard,
        "Keyboard navigation",
        "Use the arrow keys, Home and End to move between enabled actions."
    ),
    demo!(
        Text,
        typography,
        "Text metrics",
        "Compare fitted labels and their original text."
    ),
    demo!(
        Focus,
        layers,
        "Focus trap",
        "Show a panel, then open a dialog. Compare Details with Replace and press Escape."
    ),
    demo!(
        Device,
        search,
        "Search select",
        "Type to filter devices. Use arrows to move, Enter to select and Escape to close."
    ),
    demo!(
        Button,
        slot_demo,
        "Slot & separator",
        "Compose one press, or disable the original control. Tab skips the rules."
    ),
    demo!(
        Focus,
        popover_demo,
        "Portal & popover",
        "Choose a side, open the panel, then press Escape. Hover or focus Help for a tooltip."
    ),
    demo!(
        Device,
        menu_demo,
        "Dropdown menu",
        "Use arrows, Home or End. Enter selects a device and returns focus."
    ),
    demo!(
        Activity,
        schedule_demo,
        "Scheduling",
        "Advance a controlled clock. Late intervals coalesce into one tick."
    ),
    demo!(
        Segments,
        radios,
        "Radio group",
        "Choose a source with the arrow keys. Tab skips the group after one stop."
    ),
    demo!(
        Device,
        listbox,
        "Scrollable list",
        "Use Home or End to reveal a device. Clear the list to see its empty state."
    ),
    demo!(
        Device,
        select_demo,
        "Anchored select",
        "Type a prefix to find a source. Enter chooses it and Escape keeps the current value."
    ),
    demo!(
        Segments,
        toggle_set,
        "Toggle group",
        "Choose a policy. Arrows move focus and Space changes the selection."
    ),
    demo!(
        Activity,
        virtual_rows,
        "Virtual list",
        "Click a record, then use Page Down, Home or End to navigate 10,000 rows."
    ),
    demo!(
        Button,
        split_demo,
        "Split action",
        "Choose a device using its first letters, then apply it with the primary button."
    ),
    demo!(
        Focus,
        placement_demo,
        "Placement",
        "Arrow keys move the anchor. Move cycles corners. Escape restores focus."
    ),
    demo!(
        Button,
        context_demo,
        "Context menu",
        "Right-click Project or press Shift+F10. Use Right to open Recent."
    ),
    demo!(
        Button,
        menubar_demo,
        "Menubar",
        "Open File or View. Arrows navigate. Escape returns one level."
    ),
    demo!(
        Focus,
        columns_demo,
        "Visible columns",
        "Open the View options popover in the header to choose which columns appear."
    ),
    demo!(
        Focus,
        workspace_demo,
        "Dialog",
        "Open Workspace. Tab reaches offscreen controls. Page Up and Page Down scroll the shortcuts."
    ),
    demo!(
        Focus,
        alert_demo,
        "Alert dialog",
        "Cancel has initial focus. Clear history simulates a failure after two seconds. Retry succeeds."
    ),
    demo!(
        Segments,
        tabs_demo,
        "Tabs",
        "Choose a page with arrows, Home or End."
    ),
    demo!(
        Notice,
        tooltip_demo,
        "Tooltip",
        "Hover Save or focus it with Tab. Escape dismisses the description."
    ),
    demo!(
        Device,
        hover_card_demo,
        "Hover Card",
        "Hover Studio, then cross into the card. Enter focuses Pin workspace. Escape returns to Studio."
    ),
    demo!(
        Status,
        badge_demo,
        "Badge",
        "Change the unread count to see when the badge switches to an overflow label."
    ),
    demo!(Notice, tag_demo, "Tag", "Select and remove labels."),
    demo!(
        Text,
        kbd_demo,
        "Kbd",
        "Compare keyboard shortcut labels across platforms."
    ),
    demo!(
        Button,
        button_group_demo,
        "Button Group",
        "Move between joined actions with the arrow keys."
    ),
    demo!(
        Focus,
        group_box_demo,
        "Group Box",
        "Change related settings within a named group."
    ),
    demo!(
        Text,
        description_list_demo,
        "Description List",
        "Compare term and value layouts."
    ),
    demo!(
        Focus,
        collapsible_demo,
        "Collapsible",
        "Toggle the section with a click, Enter or Space."
    ),
    demo!(
        Segments,
        accordion_demo,
        "Accordion",
        "Explore disclosure sections with the arrow keys."
    ),
    demo!(
        Status,
        progress_demo,
        "Progress",
        "Advance through the files and try an unknown total."
    ),
    demo!(
        Device,
        aspect_ratio_demo,
        "Aspect Ratio",
        "Switch between widescreen and square frames."
    ),
    demo!(
        Focus,
        sheet_demo,
        "Sheet",
        "Open Details and use Tab to move within the panel. Escape returns to Details."
    ),
    demo!(
        Focus,
        drawer_demo,
        "Drawer",
        "Open Activity and use the handle to change the drawer height."
    ),
    demo!(
        Device,
        item_demo,
        "Item",
        "Select a profile or pin it independently."
    ),
    demo!(
        Device,
        empty_demo,
        "Empty",
        "Create a profile, then remove it to return to the empty state."
    ),
    demo!(
        Activity,
        spinner_demo,
        "Spinner",
        "Pause loading or reduce motion to see the static indicator."
    ),
    demo!(
        Activity,
        skeleton_demo,
        "Skeleton",
        "Switch between a placeholder and the connected device."
    ),
];

impl Page {
    fn modal(&self) -> bool {
        matches!(self.method, "fn workspace_demo(" | "fn alert_demo(")
    }
    fn source(&self) -> &'static str {
        match self.method {
            "fn badge_demo(" | "fn tag_demo(" => return include_str!("markers.rs").trim(),
            "fn kbd_demo(" | "fn button_group_demo(" => return include_str!("keys.rs").trim(),
            "fn group_box_demo(" | "fn description_list_demo(" => {
                return include_str!("details.rs").trim();
            }
            "fn collapsible_demo(" | "fn accordion_demo(" => {
                return include_str!("disclosure.rs").trim();
            }
            "fn progress_demo(" | "fn aspect_ratio_demo(" => {
                return include_str!("meters.rs").trim();
            }
            _ => {}
        }
        match self.method {
            "fn sheet_demo(" => return include_str!("sheet.rs").trim(),
            "fn drawer_demo(" => return include_str!("drawer.rs").trim(),
            "fn item_demo(" | "fn empty_demo(" => return include_str!("content.rs").trim(),
            "fn spinner_demo(" | "fn skeleton_demo(" => return include_str!("loading.rs").trim(),
            _ => {}
        }
        if matches!(self.method, "fn tooltip_demo(" | "fn hover_card_demo(") {
            return include_str!("previews.rs").trim();
        }
        if self.modal() {
            return include_str!("modals.rs").trim();
        }
        if matches!(self.method, "fn context_demo(" | "fn menubar_demo(") {
            return include_str!("menus.rs").trim();
        }
        if self.method == "fn columns_demo(" {
            return include_str!("columns.rs").trim();
        }
        if self.method == "fn placement_demo(" {
            return include_str!("anchors.rs").trim();
        }
        static SOURCE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
            concat!(
                include_str!("demos.rs"),
                "\n",
                include_str!("layout.rs"),
                "\n",
                include_str!("keyboard.rs"),
                "\n",
                include_str!("typography.rs"),
                "\n",
                include_str!("layers.rs"),
                "\n",
                include_str!("batch.rs")
            )
            .lines()
            .map(|line| line.strip_prefix("    ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n")
        });
        let source = SOURCE.as_str();
        // Show the application glue, including entry and return, for the modal example.
        if self.method == "fn layers(" {
            let start = source.find("fn open_layer(").unwrap();
            let end = source[start..].find("pub(super) fn fixture(").unwrap();
            return source[start..start + end].trim_end();
        }
        if matches!(
            self.method,
            "fn popover_demo(" | "fn menu_demo(" | "fn split_demo(" | "fn select_demo("
        ) {
            return include_str!("batch.rs")
                .split_once("// Detached content")
                .unwrap()
                .1
                .trim();
        }
        let start = source
            .find(if self.method == "fn tabs_demo(" {
                "fn tab_strip("
            } else {
                self.method
            })
            .unwrap();
        let end = source[start..]
            .match_indices("\n}")
            .nth(usize::from(self.method == "fn tabs_demo("))
            .unwrap()
            .0;
        &source[start..start + end + 2]
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.anchors.scale = window.scale_factor();
        #[cfg(feature = "scene-audit")]
        if !self.root_fixture && std::env::args().any(|a| a == "--preview-audit") {
            if let Some(path) = std::env::var_os("PLASMA_TREE") {
                window.on_next_frame(move |w, _| {
                    if let Some(tree) = w.debug_a11y_tree_json() {
                        std::fs::write(path, tree).unwrap();
                    }
                });
            }
            eprintln!("gallery-render {}", self.page);
        }
        if self.root_fixture {
            #[cfg(feature = "scene-audit")]
            {
                if let Some(path) = std::env::var_os("PLASMA_TREE") {
                    if let Some(json) = window.debug_a11y_tree_json() {
                        std::fs::write(path, json).unwrap();
                    }
                }
                use std::sync::atomic::Ordering::Relaxed;
                if std::env::args().any(|v| v == "--tabs") {
                    let ui = self.ui;
                    let start = support::CALLS.load(Relaxed);
                    let node = ui
                        .column()
                        .size_full()
                        .p(px(16.))
                        .gap(px(8.))
                        .items_start()
                        .bg(rgb(ui.palette().background))
                        .child(self.tab_strip(ui, cx))
                        .child(
                            ui.button("theme", "Theme", Action::Primary, true)
                                .w(px(104.))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.ui.mode = match this.ui.mode {
                                        Mode::Dark => Mode::Light,
                                        Mode::Light => Mode::Contrast,
                                        _ => Mode::Dark,
                                    };
                                    this.ui.install(cx);
                                    cx.notify();
                                })),
                        );
                    eprintln!(
                        "tabs {} {}",
                        self.tab_index,
                        support::CALLS.load(Relaxed) - start
                    );
                    return node;
                }
                if std::env::args().any(|v| v == "--modals") {
                    if let Some(path) = std::env::var_os("PLASMA_TREE") {
                        window.on_next_frame(move |w, _| {
                            if let Some(json) = w.debug_a11y_tree_json() {
                                std::fs::write(path, json).unwrap();
                            }
                        });
                    }
                    let start = support::CALLS.load(Relaxed);
                    let node = self.modal_fixture(window, cx);
                    eprintln!(
                        "modals {} {}",
                        self.layers.root.current().key(),
                        support::CALLS.load(Relaxed) - start
                    );
                    return node;
                }
                if std::env::args().any(|v| v == "--columns") {
                    let start = support::CALLS.load(Relaxed);
                    let node = self.column_fixture(window, cx);
                    eprintln!(
                        "columns {} {}",
                        self.layers.root.depth(),
                        support::CALLS.load(Relaxed) - start
                    );
                    return node;
                }
                if std::env::args().any(|v| v == "--anchors") {
                    let before = support::CALLS.load(Relaxed);
                    let node = self
                        .placement_demo(self.ui, cx)
                        .size_full()
                        .p(px(16.))
                        .bg(rgb(self.ui.palette().background))
                        .text_color(rgb(self.ui.palette().text))
                        .font_family(
                            std::env::var("PLASMA_TEST_FACE")
                                .unwrap_or_else(|_| "Noto Sans".into()),
                        );
                    eprintln!(
                        "anchors {} {}",
                        anchors::CARD.layer(&self.layers.root).is_some(),
                        support::CALLS.load(Relaxed) - before
                    );
                    return node;
                }
                if let Some(which) =
                    std::env::args().find(|x| matches!(x.as_str(), "--records" | "--slots"))
                {
                    if which == "--slots" {
                        static PROBE: std::sync::Once = std::sync::Once::new();
                        PROBE.call_once(|| self.probe_field_lifetime());
                    }
                    let rows = ROW_CALLS.swap(0, Relaxed);
                    let before = support::CALLS.load(Relaxed);
                    let view = if which == "--records" {
                        self.virtual_rows(self.ui, cx)
                    } else {
                        self.slot_demo(self.ui, cx)
                    };
                    let calls = support::CALLS.load(Relaxed) - before;
                    eprintln!("component {which} {calls} {rows}");
                    return self
                        .ui
                        .column()
                        .size_full()
                        .p(px(16.))
                        .bg(rgb(self.ui.palette().background))
                        .text_color(rgb(self.ui.palette().text))
                        .child(view);
                }
                let before = support::CALLS.load(Relaxed);
                let node = self.fixture(cx);
                let calls = support::CALLS.load(Relaxed) - before;
                eprintln!(
                    "stack {} {} {}",
                    self.layers.root.depth(),
                    self.layers.root.overlay_count(),
                    calls
                );
                return node;
            }
            #[cfg(not(feature = "scene-audit"))]
            return self.fixture(cx);
        }
        let ui = self.ui;
        let p = ui.palette();
        let page = &PAGES[self.page];
        let code = page.source();
        let caption = |label| {
            ui.label(label)
                .text_size(px(ui.scale.caption))
                .text_color(rgb(p.muted))
        };
        let query = self.filter.read(cx).value().trim().to_lowercase();
        let mut nav = ui
            .column()
            .gap_0()
            .child(
                ui.row()
                    .h(px(40.))
                    .flex_none()
                    .px(px(6.))
                    .child(ui.icon(Icon::Plasma, p.accent))
                    .child(
                        ui.label("Plasma UI")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(ui.scale.heading)),
                    ),
            )
            .child(ui.input(&self.filter, "Filter components", true));
        let mut found = false;
        for (i, entry) in PAGES.iter().enumerate() {
            if !entry.title.to_lowercase().contains(&query)
                && !(entry.method == "fn columns_demo(" && "popover".contains(&query))
            {
                continue;
            }
            if query.is_empty() && (i == 0 || i == 2) {
                nav = nav.child(
                    caption(if i == 0 { "GALLERY" } else { "COMPONENTS" })
                        .flex_none()
                        .h(px(22.))
                        .line_height(px(22.))
                        .px_2(),
                );
            }
            found = true;
            let active = self.page == i;
            nav = nav.child(
                gpui::base::Button::new(("page", i))
                    .accessibility_label(entry.title)
                    .tab_stop(true)
                    .flex_none()
                    .w_full()
                    .h(px(ui.metrics().control))
                    .justify_start()
                    .px(px(6.))
                    .gap(px(6.))
                    .rounded(px(ui.corners.panel))
                    .border_1()
                    .border_color(transparent_black())
                    .bg(rgb(if active { p.control } else { p.background }))
                    .hover(move |s| s.bg(rgb(p.hover)))
                    .focus_visible(move |s| s.border_color(rgb(p.focus)))
                    .active(move |s| s.border_color(rgb(p.focus)))
                    .child(ui.icon(entry.icon, if active { p.accent } else { p.muted }))
                    .child(
                        ui.label(entry.title)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if active { p.text } else { p.muted })),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.page != i {
                            this.menus.active = None;
                            if let Some(peer) = this.layers.root.overlay_at(0) {
                                this.layers.root.forget_overlay(peer);
                            }
                        }
                        this.batch.open = None;
                        this.batch.hint = false;
                        this.batch.typing.borrow_mut().clear();
                        this.previews.reset();
                        this.page = i;
                        cx.notify();
                    })),
            );
        }
        if !found {
            nav = nav.child(caption("No matches").mt_3());
        }
        let mut tools = ui.row().flex_wrap();
        for (label, mode) in [
            ("Dark", Mode::Dark),
            ("Light", Mode::Light),
            ("Contrast", Mode::Contrast),
        ] {
            tools = tools.child(ui.toggle(label, label, ui.mode == mode, true).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.ui.mode = mode;
                    this.ui.install(cx);
                    cx.notify();
                }),
            ));
        }
        tools = tools.child(ui.toggle("compact", "Compact", ui.compact, true).on_click(
            cx.listener(|this, _, _, cx| {
                this.ui.compact = !this.ui.compact;
                this.ui.install(cx);
                cx.notify();
            }),
        ));
        let body = ui
            .column()
            .p(px(20.))
            .gap(px(14.))
            .child(caption("EXAMPLE"))
            .child(
                ui.column()
                    .bg(rgb(p.background))
                    .rounded(px(ui.corners.panel))
                    .p(px(18.))
                    .gap(px(14.))
                    .child(ui.label(page.hint).text_color(rgb(p.muted)))
                    .child((page.render)(self, ui, cx)),
            )
            .child(
                ui.row().justify_between().child(caption("RUST")).child(
                    ui.button("copy", "Copy code", Action::Secondary, true)
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(code.into()))
                        }),
                ),
            )
            .child(
                div()
                    .bg(rgb(p.background))
                    .rounded(px(ui.corners.panel))
                    .p(px(16.))
                    .font_family(
                        gpui::component::theme::Theme::global(cx)
                            .mono_font_family
                            .clone(),
                    )
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .child(code),
            );
        let content = ui
            .row()
            .gap_0()
            .size_full()
            .text_color(rgb(p.text))
            .bg(rgb(p.background))
            .child(
                nav.w(px(176.))
                    .flex_none()
                    .h_full()
                    .px(px(7.))
                    .id("nav")
                    .overflow_y_scroll(),
            )
            .child(
                ui.column()
                    .gap_0()
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .bg(rgb(p.surface))
                    .border_l_1()
                    .border_color(rgb(p.border))
                    .child(
                        ui.row()
                            .flex_wrap()
                            .flex_none()
                            .justify_between()
                            .px(px(20.))
                            .py_2()
                            .child(
                                ui.label(page.title)
                                    .text_size(px(ui.scale.heading))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(tools)
                            .when(page.method == "fn columns_demo(", |d| d.pr(px(145.))),
                    )
                    .child(ui.separator())
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .id(("body", self.page))
                            .overflow_y_scroll()
                            .child(body),
                    ),
            );
        if page.method == "fn columns_demo(" {
            return self.column_host(content, window, cx);
        }
        #[cfg(feature = "scene-audit")]
        let before = support::CALLS.load(std::sync::atomic::Ordering::Relaxed);
        let surface = match page.method {
            "fn sheet_demo(" => self.sheet_host(content, window, cx),
            "fn drawer_demo(" => self.drawer_host(content, window, cx),
            _ if page.modal() => self.modal_host(content, window, cx),
            _ => {
                let root = self.compose(content, cx);
                self.preview_host(
                    self.menu_overlay(self.floating(root, window, cx), window, cx),
                    window,
                    cx,
                )
            }
        };
        #[cfg(feature = "scene-audit")]
        if std::env::args().any(|a| a == "--preview-audit") {
            eprintln!(
                "surface {} {}",
                page.title,
                support::CALLS.load(std::sync::atomic::Ordering::Relaxed) - before
            );
        }
        surface
    }
}

fn main() {
    gpui::application()
        .with_assets(gpui::assets::Assets)
        .run(|cx| {
            gpui::init(cx);
            let ui = Plasma::default();
            #[cfg(feature = "scene-audit")]
            let ui = Plasma {
                compact: std::env::args().any(|a| a == "--compact"),
                mode: if std::env::args().any(|a| a == "--light") {
                    Mode::Light
                } else if std::env::args().any(|a| a == "--contrast") {
                    Mode::Contrast
                } else {
                    Mode::Dark
                },
                ..ui
            };
            ui.install(cx);
            let root_fixture = std::env::args().any(|a| a == "--root-fixture");
            let dimensions = if root_fixture {
                size(px(472.), px(334.))
            } else {
                size(px(1060.), px(800.))
            };
            let bounds = Bounds::centered(None, dimensions, cx);
            gpui::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Plasma UI — Rust gallery".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let filter =
                        cx.new(|cx| InputState::new(window, cx).placeholder("Filter components"));
                    let name = cx.new(|cx| InputState::new(window, cx).default_value("Keyboard"));
                    let level = cx.new(|_| {
                        SliderState::new()
                            .min(0.)
                            .max(100.)
                            .step(1.)
                            .default_value(65.)
                    });
                    cx.new(|cx: &mut Context<Gallery>| {
                        cx.observe(&filter, |_, _, cx| cx.notify()).detach();
                        cx.observe(&name, |_, _, cx| cx.notify()).detach();
                        cx.observe(&level, |_, _, cx| cx.notify()).detach();
                        let search = plasma_ui::search::SearchSelect::new(
                            &[
                                "Studio keyboard",
                                "Wireless keyboard",
                                "USB keypad",
                                "Studio mouse",
                                "Office mouse",
                                "Travel keyboard",
                            ],
                            window,
                            cx,
                        );
                        cx.subscribe(
                            &search.editor,
                            |this, _, event: &gpui::component::input::InputEvent, cx| {
                                if matches!(event, gpui::component::input::InputEvent::Change) {
                                    this.search.refilter(cx);
                                    cx.notify();
                                }
                            },
                        )
                        .detach();
                        Gallery {
                            markers: markers::Demo::new(cx),
                            keys: keys::Demo::new(cx),
                            details: details::Demo::new(cx),
                            disclosure: disclosure::Demo::new(cx),
                            meters: meters::Demo::default(),
                            sheet: sheet::Demo::new(window, cx),
                            drawer: drawer::Demo::new(window, cx),
                            content: content::Demo::new(window, cx),
                            loading: loading::Demo::new(window, cx),
                            previews: previews::Previews::new(window, cx),
                            tab_index: 0,
                            tab_options: Default::default(),
                            modals: modals::Modals::new(window, cx),
                            columns: columns::Columns::new(window, cx),
                            menus: menus::Menus::new(cx),
                            anchors: anchors::Anchors::new(cx),
                            batch: batch::Demo::new(window, cx),
                            search,
                            result: 0,
                            root_fixture,
                            keyboard: keyboard::Demo::new(window, cx),
                            layout: layout::Demo::new(window, cx),
                            typography: typography::Demo::new(window, cx),
                            layers: layers::Layers::new(cx),
                            ui,
                            page: 2,
                            filter,
                            name,
                            level,
                            count: 1,
                            files: [true, false],
                            profile: 1,
                            versions: std::array::from_fn(|_| cx.focus_handle()),
                            offset: 0,
                            device: 0,
                            confirmed: None,
                            tone: Tone::Success,
                            enabled: true,
                            show_keys: true,
                            muted: true,
                            handles: std::array::from_fn(|_| cx.focus_handle()),
                            order: vec![0, 1, 2],
                        }
                    })
                },
            )
            .detach_and_log_err(cx);
        });
}

#[cfg(test)]
mod tests {
    use super::PAGES;
    #[test]
    fn every_demo_has_source() {
        for page in PAGES {
            let code = page.source();
            assert!(code.ends_with('}'));
            assert_eq!(code.matches('{').count(), code.matches('}').count());
        }
    }
}
