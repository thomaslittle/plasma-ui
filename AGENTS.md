# Plasma UI project rules

These rules apply throughout this repository alongside the machine-wide instructions.

## Scope and approval

- Work locally only. Get Joe's explicit approval before committing, pushing or publishing. Approval for a local change does not authorize a release. Keep website work out of scope until Joe requests it.
- Check `git status --short --branch` before editing. Preserve existing changes and coordinate with the Input Overlay lead before changing the consumer or its pin.
- Run **one heavy job at a time**. On Joe's machine, share the Blood threads' lock for builds, suites, renderers and benchmarks, e.g. `flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test`. Close test windows after capture.
- When Joe requests workers, prefer Astra 6.3 Medium when available. Choose any suitable model for each independently checkable task. The lead verifies the source, diff and combined checks.

## Blood R&D

Plasma is a GPUI-style native UI library exploring Blood 0.0.25. Verify toolchain behavior against the matching local source and record limitations. Use Blood's package resolver and lockfile. Keep Linux staging temporary and document why it is needed.

- [plasma/](plasma/) owns reusable controls and theme tokens. Controls send application-defined messages. Applications own state, effects, device access and network traffic.
- [examples/gallery/](examples/gallery/) consumes the public API. Keep examples, keyboard behavior, tests and the [API guide](docs/api.md) in sync.
- Use the [framework parity audit](docs/PARITY.md) as the definition of done. Build shared foundations before application features. Input Overlay checks compatibility. Record missing APIs and workarounds in the [consumer migration map](docs/consumer.md#component-migration-map). Distinguish a working-tree compatibility test from a verified Git dependency.
- Start roadmap work with `./scripts/check-parity` and the [progress tracker](docs/PROGRESS.md). Keep one active capability. At each verified checkpoint, update the checklist, add dated evidence under Activity and tell Joe what passed, what is blocked and what comes next. Record holds with the condition for resuming. Report regressions and reopen affected checks.
- When status changes, edit the corresponding audit row and link its evidence. Refresh the tracker with `./scripts/check-parity --update` and verify with `./scripts/check-parity`. Report the milestone and measured before/after counts when a capability changes. Keep approval for a release separate from technical completion.

## Design and performance

**Haiwire is the primary visual reference.** Keep the neutral charcoal surfaces, compact rows, restrained borders and visible cyan focus. Jawjack is the secondary reference for lilac accents. LinX (Joe’s BEACN Link console) informs compact section labels, aligned repeated controls, subtle dividing lines and small status readouts. Use GPUI Kit, shadcn/ui and Radix Primitives to set the coverage and interaction bar.

Preserve keyboard access, focus restoration, disabled semantics, readable contrast and both densities. Treat performance as a design requirement. Check allocation costs on frequent redraws and compare release size, CPU and memory for affected applications under comparable conditions.

## Verification and reporting

- Follow the [local setup and checks](README.md#verify). For library or gallery changes, run `blood check`, `blood lint plasma`, `blood lint examples/gallery` and `./run.sh --test`. Use `./scripts/test-overlay` for consumer compatibility and `./scripts/test-package` for committed package resolution.
- Use private Xvfb windows and isolated test data for automated UI checks. Use the offline demo for input tests. If Joe wants to watch, use a visible test-owned window. Share representative captures during UI work and label them private or visible.
- For review artifacts, verify the real absolute path. Use it as both the Markdown link label and destination, then repeat it in a plain-text code block. Show screenshots inline when possible.
- Label reported numbers **Measured** for observations, **Inferred** for conclusions drawn from evidence, or **Guessed** for unverified estimates. Include the baseline, units, sample count and conditions. State what remains unverified.
