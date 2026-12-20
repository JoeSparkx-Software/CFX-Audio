# Contributing to CFX Audio

Thank you for your interest in contributing to CFX Audio. The project welcomes developers, testers, documentation writers and members of the Linux audio community.

## Ways to contribute

- Report bugs and unexpected behaviour
- Test audio devices and Linux distributions
- Improve desktop compatibility
- Suggest improvements to the user experience
- Improve documentation
- Develop optional desktop integrations
- Improve performance and reliability

## Branch strategy

The project separates maintainer development from external contributions to keep ongoing development organised and to protect release stability.

| Branch | Purpose |
| --- | --- |
| `main` | Approved releases, including public pre-releases |
| `develop` | Maintainer development and personal testing |
| `contributions` | Community pull requests and integration testing |
| `release/*` | Release preparation and combined quality assurance |

Community pull requests should target the `contributions` branch once it has been established. Do not target `main` or `develop` directly unless specifically requested by a project maintainer.

For substantial changes, open an issue to discuss the proposal before beginning implementation.

## Release integration

Reviewed community contributions may be selected for integration alongside maintainer development in a release branch. Changes will undergo combined testing before being accepted into `main`.

Following an approved release, the maintained development and contribution branches will be synchronised as appropriate.

## Submitting a contribution

1. Discuss substantial changes in a GitHub issue first.
2. Fork the repository.
3. Create a focused branch from `contributions`.
4. Implement and test your changes.
5. Submit a pull request targeting `contributions`.
6. Describe the change, testing performed and any known limitations.
7. Respond to review feedback.

Keep pull requests focused on a single feature, improvement or bug fix wherever practical.

## Desktop applets

COSMIC is the officially maintained native applet target. Contributions supporting other desktop environments are welcome.

Desktop-specific applets should:

- Remain optional
- Use a unique desktop entry ID and CFX provider metadata for discovery
- Reuse `cfx-applet-core` and the shared engine control interface
- Reuse `cfx-ui-theme` where appropriate
- Perform IPC and system audio operations off the UI thread
- Avoid duplicating the DSP engine
- Avoid dependencies between unrelated desktop integrations
- Preserve normal functionality when an applet is unavailable

The Control Centre and background audio engine must remain independently usable. Provider discovery is not a generic execution or plugin-loading mechanism; new desktop lifecycle adapters need separate review.

See [APPLET_DEVELOPMENT.md](docs/APPLET_DEVELOPMENT.md)
for implementation guidance.

## Distribution and architecture contributions

Native DEB and RPM are official packaging targets. Arch Linux and AppImage remain experimental. ARM64 Debian builds are experimental and require physical hardware validation.

Flatpak is not currently planned as a maintainer-led integration.

Community proposals for additional package formats and processor
architectures are welcome. ARM64 contributions should include real
hardware testing, particularly of DSP behaviour and audio stability.

## Audio engine changes

Changes to the DSP engine, PipeWire routing and volume management require additional scrutiny because they can affect system-wide audio.

Avoid blocking operations, unnecessary allocations and filesystem or network access in real-time audio processing paths.

Test startup, shutdown, device switching and audio restoration where relevant.

## Coding standards

### Rust

Use the existing project conventions and run:

```bash
cargo fmt --all
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Native C++

The native engine targets C++17.

```bash
cmake --build build-native -j "$(nproc)"
ctest --test-dir build-native --output-on-failure
```

New functionality should include appropriate automated tests.

## Commit messages

Use conventional commit messages where practical.

Examples:

- `feat: add desktop applet integration`
- `fix: restore output after device disconnect`
- `docs: improve installation instructions`
- `test: add preset persistence coverage`

## Bug reports

Please include:

- CFX Audio version
- Linux distribution and version
- Desktop environment
- Wayland or X11 session
- Physical hardware or virtual machine
- Graphics hardware, where relevant
- Audio device and connection type
- Steps to reproduce the problem
- Expected and actual behaviour
- Relevant diagnostic output
- Package format and CPU architecture
- Renderer preference and whether the X11 compatibility notice appeared, for graphical issues

See [the testing guide](docs/TESTING.md) for repeatable tests and the specific ARM64 feedback requested.

Remove personal information and credentials from logs before sharing them publicly.

## Licensing

Contributions must be compatible with the project's AGPL-3.0-or-later licensing requirements.

Retain relevant upstream copyright and licence notices. Do not submit third-party code or assets if you do not have permission to redistribute them.

## Governance

JoeSparkx Software manages project direction and release approval. Trusted contributors may be invited to help maintain specific areas of the project as the community grows.

All participants are expected to communicate respectfully and constructively.
