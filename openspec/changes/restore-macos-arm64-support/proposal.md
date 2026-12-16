# Proposal

## Why

Apple Silicon users currently cannot install a supported EqnTide build. A tester with a Mac can now verify the desktop and both WPS hosts alongside automated native builds.

## What Changes

- Restore native ARM64 CI and distribute one experimental full-install macOS package with Desktop, CLI, Bridge support and both WPS add-ins.
- Use ad-hoc application signatures and an unsigned installer without Developer ID, paid credentials or notarization. Explain download verification and macOS prompts.
- Configure the bridge and WPS Writer and Presentation for each user, including repair after upgrades and removal.
- Offer verified downloads in About and open macOS Installer for explicit confirmation.
- Preserve Windows and Linux behavior. Exclude Intel Mac, Universal builds and Microsoft Office integration on Mac.

## Capabilities

### New Capabilities

- `macos-session-integration` covers desktop use, per-user startup, URI routing and WPS lifecycle on Apple Silicon.

### Modified Capabilities

- `release-packaging` adds the ARM64 package, native checks and five-asset checksum validation.
- `desktop-update-check` adds macOS package selection and interactive Installer handoff.

## Impact

Affects GitHub Actions, native packaging and validation scripts, desktop bootstrap and updates, CLI bridge startup, WPS resources, tests and user documentation. No bridge protocol or document format change is planned. Real-device acceptance depends on discovering which WPS distributions load both JavaScript add-ins.
