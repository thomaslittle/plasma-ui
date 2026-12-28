# Writing release notes

Start from [Unreleased](../CHANGELOG.md#unreleased). Replace the prompts below with the changes in the revision being published. Omit empty sections. Use the tag or full revision that consumers can resolve.

## Plasma version and date

Give the package version, release date and source revision. Link the comparison with the previous release when one exists. Identify the Blood package or Rust port explicitly.

### What changed

Lead with the behavior people will see. Link the guide or example for each new control. Mention changes to keyboard handling, names, announcements and focus return alongside the controls they affect.

### Updating an app

Give the required toolchain and dependency update. Show the old and new calls for a breaking API change. Note any saved settings that need migration and how to return to a known revision.

### Verification and limitations

List the commands, operating systems, toolchain versions and outcomes. Distinguish native windows from headless checks. Name the bridge and screen reader when used. Report skipped checks, known issues and workarounds. Link measurements to their setup and baseline.
