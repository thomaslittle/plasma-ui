# Check the examples in a guide

Use the [matching Blood toolchain](../README.md#verify) and run `blood pkg fetch` from the checkout once to populate the package cache. Then run either command from the repository root.

```sh
python3 scripts/check-guides
python3 scripts/check-guides docs/getting-started.md
```

The checker prints the Markdown file and first line of each example. It creates a temporary workspace with this checkout's `plasma` sources, the workspace toolchain version and a `demo` package with `plasma` and `ui`. It resolves dependencies offline. Each example replaces the previous module before `blood check`. The checkout and its lockfile stay unchanged.

## Write a checked example

Use a fenced `blood` block, start it with `namespace demo` and include all declarations it needs. Keep each example independent. A function or type may stand alone without a window entry point. The [starter app](getting-started.md#create-the-app) shows a complete window.

By default the checker reads the README and Markdown pages under `docs/`. Outside `docs/components/`, it checks modules and leaves out manifest fragments and snippets that rely on surrounding prose. Within `docs/components/`, each page needs a complete example and every Blood block must be a module. An unclosed Blood fence or a selection with no complete examples fails.

This checks syntax, types and use of the local public API. It does not launch a window, link a native binary, test the Git dependency or verify the behavior described in the guide. For those checks see [verification](../README.md#verify).
