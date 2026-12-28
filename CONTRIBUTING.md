# Contributing to Plasma UI

Start with a task you can repeat in the [gallery](README.md#build-and-run-the-example). A good report can be as small as a key sequence, the control that had focus, and where focus went.

## Before you edit

Fork the repository and create a branch from `main` for one subject. Check `git status --short --branch` and preserve unrelated changes. Look up the capability in the [audit](docs/PARITY.md) and read the [current checkpoint](docs/PROGRESS.md). Coordinate changes to a consumer or its dependency pin with its owner.

| Change | Place to start | Evidence to include |
| --- | --- | --- |
| Reusable control | [Library](plasma/) | A public API example, input tests and a gallery case |
| Example or interaction | [Gallery](examples/gallery/) | A short path to reproduce it, including the initial state |
| Documentation | [API](docs/api.md) and [guides](docs/) | Checked examples and working links |
| Package resolution | [Package test](scripts/test-package) | Exact revision, toolchain and platform |

Keep application state and effects in the application. Controls emit typed messages. For a bug, add a test that fails on the old behavior and passes after your change. For example, when removing a focused item, assert which enabled item receives focus next.

## Check the change

Follow the [setup and verification notes](README.md#verify). On Linux, run these from the repository root with the matching Blood toolchain.

```sh
source scripts/blood-env
blood pkg fetch
blood check
blood lint plasma
blood lint examples/gallery
./run.sh --test
./scripts/check-parity
```

For a visual change, record the same interaction before and after. Compare light, dark and high contrast, both densities, keyboard and pointer input, disabled behavior, focus restoration and accessible names. Use [private test windows](docs/native.md#repeat-locally), isolated data and the [screenshot guide](docs/screenshots/README.md). Close test windows afterward.

For frequently redrawn code, compare [idle work](docs/idle.md) and [rendering costs](docs/profiling.md) under matching conditions. Include sample count and units. Use the package and consumer checks in the README when those boundaries change.

## Record the result

- Explain the user-visible effect, how to try it and what remains unverified. Separate measurements from inferences and guesses.
- Update the API guide and example together when behavior changes. Link evidence from the relevant audit row. Apply the [scoring rule](docs/PARITY.md#scoring-rule) before changing status.
- Add a dated [Activity entry](docs/PROGRESS.md#activity). Run `./scripts/check-parity --update`, then `./scripts/check-parity`. Inspect the generated changes and run `git diff --check`.
- Keep captures and logs free of credentials and personal information.

Push the branch to your fork and open a pull request against `main`. Include a short example and the checks you ran. The maintainer reviews the proposal, decides whether to accept it and handles the merge.
