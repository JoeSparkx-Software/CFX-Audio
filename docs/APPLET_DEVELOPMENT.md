# CFX Audio applet development

## Scope

COSMIC is the officially maintained native desktop applet target.

Other desktop integrations are welcome as community-developed
contributions, but must remain optional.

## Architecture

| Component | Responsibility |
| --- | --- |
| cfx-audio-core | Shared engine IPC and lifecycle management |
| cfx-applet-core | Desktop-independent applet and volume controls |
| cfx-ui-theme | Shared CFX graphical styling |
| cfx-applet-cosmic | Native libcosmic panel integration |

All interfaces communicate with the existing background engine.
Applets must not create separate DSP processing instances.

System volume is currently managed through WirePlumber's wpctl
interface. This controls the default playback sink independently
of DSP master gain.

## COSMIC development installation

Build the applet:

    cargo build --locked -p cfx-applet-cosmic

Install the development executable:

    install -Dm755 \
        target/debug/cfx-applet-cosmic \
        "$HOME/.local/bin/cfx-applet-cosmic"

Install its desktop registration and symbolic icon using the
appropriate user applications and hicolor icon directories.

Add the applet through COSMIC Settings under Panel or Dock
configuration.

Remove and re-add the applet after rebuilding its executable.

## Design guidelines

- Use native desktop widgets and popup behaviour.
- Preserve CFX branding without replacing native panel styling.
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
- Main application launch
- About information

## Testing

Verify:

- Panel and dock placement on different screen edges
- Popup opening, dismissal and reopening
- Light and dark themes
- Synchronisation with main GUI controls
- Synchronisation with system volume controls
- Device disconnection and fallback
- Engine shutdown and recovery
- Session restart and persistent applet enablement
- Package installation, upgrade and removal

## Future desktop integrations

Community developers may implement additional applets for GNOME,
KDE Plasma, Cinnamon, XFCE or other environments.

These integrations should reuse the shared control infrastructure
where practical and remain independently maintainable.

No additional desktop integration should be required by the
main GUI or background engine.
