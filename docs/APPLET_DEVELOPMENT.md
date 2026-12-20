# CFX Audio applet development

## Scope

COSMIC/Wayland is the officially maintained native desktop applet target. Its display name is **CFX Audio - Cosmic / Wayland**.

Other desktop integrations are welcome as community-developed
contributions, but must remain optional.

## Architecture

| Component | Responsibility |
| --- | --- |
| cfx-audio-core | Shared engine IPC and lifecycle management |
| cfx-applet-core | Desktop-independent applet and volume controls, provider discovery |
| cfx-ui-theme | Shared palettes, metallic SVG logo and graphical styling |
| cfx-applet-cosmic | Native libcosmic panel integration |

All interfaces communicate with the existing background engine.
Applets must not create separate DSP processing instances.

System volume is currently managed through WirePlumber's wpctl
interface. This controls the default playback sink independently
of DSP master gain.

## Provider registry and desktop lifecycle

Alpha 5 separates provider discovery from activation. The Control Centre reports the current desktop and session, lists detected provider registrations, and manages the official COSMIC panel registration via its native configuration. Other providers are discovery-only until an appropriate lifecycle adapter is integrated.

The applet selection and panel placement are in Settings → Applets. Start registers the native applet on an available panel; Stop removes its registration from active panels. COSMIC owns applet process lifecycle and persistence. Registration status is not a process-health check. The audio service remains independent.

### Registering a community provider

Use a unique desktop entry ID and a descriptive display name, for example:

```ini
[Desktop Entry]
Type=Application
Name=CFX Audio - Cinnamon / Wayland
Exec=your-applet-executable
NoDisplay=true
X-CFX-Audio-Applet=true
X-CFX-Audio-Desktop=X-Cinnamon;Cinnamon
X-CFX-Audio-Session=wayland
```

Install the `.desktop` entry directly in an XDG applications directory, such as `~/.local/share/applications` or `/usr/share/applications`. The discovery code scans direct entries, prioritises the user data directory over system directories, ignores hidden/unmarked entries, and compares desktop/session names case-insensitively. Semicolon-separated supported values are allowed; a wildcard matches any reported value.

The official applet also declares `X-CFX-Audio-Backend=cosmic-panel` as metadata. Alpha 5 does not dispatch arbitrary lifecycle commands or load backends based on this field; future adapters must be explicitly implemented and reviewed. A detected desktop entry is not proof that an executable is installed or functioning.

Providers should use the naming pattern `CFX Audio - <Desktop> / <Session>` or a distribution/desktop variant (e.g. `CFX Audio - Ubuntu / GNOME`). Use distinct internal IDs and never reuse the bundled COSMIC ID.

## COSMIC development installation

Build the applet:

    cargo build --locked -p cfx-applet-cosmic

Install the development executable:

    install -Dm755 \
        target/debug/cfx-applet-cosmic \
        "$HOME/.local/bin/cfx-applet-cosmic"

Install its desktop registration and symbolic icon using the
appropriate user applications and hicolor icon directories.

Add the applet through the Control Centre's Applets page or COSMIC Settings under Panel or Dock configuration.

Remove and re-add the applet after rebuilding its executable.

## Design guidelines

- Use native desktop widgets and popup behaviour.
- Preserve CFX branding without replacing native panel styling. Read the shared saved colour theme for the popup's CFX controls and metallic logo.
- Use a monochrome symbolic icon in the panel.
- Keep the popup compact and accessible.
- Never block the GUI thread with engine IPC.
- Coalesce rapid volume slider changes.
- Avoid unnecessary background polling.
- Preserve audio processing when the applet is closed or disabled.
- Handle unavailable engines and output devices gracefully.

## Supported controls

- Audio enhancement enable and disable
- System volume from 0 to 150 percent
- System mute
- Physical output selection
- Factory and custom preset selection
- Open Control Centre
- About information

## Testing

Verify:

- Panel and dock placement on different screen edges
- Popup opening, dismissal and reopening
- Light and dark desktop themes, and CFX palette synchronisation
- Synchronisation with main GUI controls
- Synchronisation with system volume controls
- Device disconnection and fallback
- Engine shutdown and recovery
- Start/Stop, registration persistence, refresh and panel placement
- Package installation, upgrade and removal
- Incompatible and discovery-only providers; no unintended lifecycle commands

## Future desktop integrations

Community developers may implement additional applets for GNOME,
KDE Plasma, Cinnamon, XFCE or other environments.

These integrations should reuse the shared control infrastructure
where practical and remain independently maintainable.

No additional desktop integration should be required by the
main GUI or background engine.
