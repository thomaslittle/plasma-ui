# Changelog

This is a short record of changes that affect Blood applications. The [activity log](docs/PROGRESS.md) has the measurements and development history. Use the [release note outline](docs/release-notes.md) when preparing a release.

## Unreleased

### Added

- [Tooltip, Hover Card, Sheet, Drawer](docs/api.md#hover-surfaces-and-side-panels) and [toast notifications](docs/api.md#notifications).
- [Menus](docs/api.md#menu) open from a button, a split button or a right click.
- [Command palette](docs/api.md#command-palette) that finds an action by any word of its name.
- [Table and Data Table](docs/api.md#table) with keyboard cells, sorting and a scrolling window of rows.
- [Calendar, Date Picker, Time Field and inline editing](docs/api.md#calendar).
- Form, choice, media, loading and content controls. The [API guide](docs/api.md) lists every source file.
- [Component guides](docs/components/) with examples that are compiled by `./scripts/check-guides`.
- [Alert Dialog](docs/alert-dialog.md) supports an explicit decision, cancellation during work, failure and retry. Focus enters on Cancel. Empty or whitespace-only labels are rejected.
- [Horizontal page tabs](docs/api.md) let a host select a page by index. Applications still draw the page content.
- The [MIT License](LICENSE) now covers Plasma UI. Dependencies keep their own licenses.
- The [Windows starter guide](docs/getting-started.md#prepare-windows) covers prerequisites and the first window, with measured results and limits.

### Compatibility

- The package reports 0.2.0. The [starter](docs/getting-started.md) follows a branch. Keep the resolved revision in your lockfile when comparing builds.
- Blood 0.0.25 is the workspace toolchain. See the [0.0.25 checks](docs/getting-started.md#blood-0025) for the tested scope and the [Windows notes](docs/getting-started.md#what-is-proven-on-windows) for platform limits.

This entry covers changes on `main` since [2bd92e4](https://github.com/joenilan/plasma-ui/commit/2bd92e4). Unreleased entries do not establish a release date or a compatibility guarantee.
