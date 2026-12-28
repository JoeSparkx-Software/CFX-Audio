# CFX Audio testing and compatibility feedback

CFX Audio 1.0.0 is stable for AMD64 native packages; Arch, AppImage and ARM64 remain experimental. Automated tests and CI package builds are not a substitute for real desktop and audio hardware validation.

Please report results via GitHub Issues or Discussions. Include the
exact version or CI commit and avoid sharing private information.

## Environment

Record:

- Distribution and release version
- Desktop environment and Wayland or X11 session
- CPU architecture (x86_64 or AArch64)
- Physical machine or virtual machine
- Package format and package version
- GPU and audio device(s), including Bluetooth where applicable

Useful commands:

```bash
cat /etc/os-release
uname -m
printf 'Desktop: %s\nSession: %s\n' "$XDG_CURRENT_DESKTOP" "$XDG_SESSION_TYPE"
wpctl status
systemctl --user status cfx-audio.service --no-pager
```

Review output before sharing it. For graphics faults, include the
renderer preference, symptoms, and whether software OpenGL helps.

## Native package smoke test

- [ ] Verify release signature and package checksum, or CI artifact checksum.
- [ ] Install/upgrade the correct package for the architecture.
- [ ] Launch CFX Audio Control Centre from the application menu.
- [ ] Verify the taskbar icon and application display name.
- [ ] Confirm the engine connects and physical outputs are detected.
- [ ] Route audio through CFX Audio; verify sound plays.
- [ ] Toggle enhancement, adjust each effect, change presets and EQ bands.
- [ ] Test volume and mute at a comfortable listening level.
- [ ] Change physical output and exercise device fallback if practical.
- [ ] Confirm processing continues after closing the Control Centre.
- [ ] Stop/restart the engine and verify normal audio output restoration.
- [ ] Test removal and reinstall without losing unintended data.

## Alpha 5 desktop and appearance regression tests

- [ ] On COSMIC/Wayland, select CFX Audio - Cosmic / Wayland in Applets.
- [ ] Start and stop the applet; verify panel placement and status.
- [ ] Verify audio processing continues after removing the applet.
- [ ] Restart the desktop session and verify registration persistence.
- [ ] Change each colour theme in General settings; check the GUI logo,
  controls, EQ and visualizer.
- [ ] Open the native applet; check the metallic logo and colour accents
  match the saved GUI palette while the panel icon remains monochrome.
- [ ] Reopen the Control Centre and verify colour preference persistence.
- [ ] Reset appearance defaults.
- [ ] Verify Automatic renderer mode on Wayland and X11. The X11
  compatibility notice should only appear when automatic software
  OpenGL was activated. Check explicit renderer preferences separately.
- [ ] Verify incompatible or discovery-only applet providers cannot
  trigger unsupported lifecycle actions.

## Alpha 5.1 volume regression tests

Start at a comfortable listening level. Use the same source and physical output when comparing direct playback with CFX Audio bypassed.

- [ ] Compare direct system playback with playback through CFX Audio with enhancement disabled; check for unexpected attenuation or jumps.
- [ ] Change volume using desktop controls, keyboard media keys and the COSMIC applet; check that the displayed level and actual listening level remain consistent.
- [ ] Verify mute and unmute, including switching between virtual and physical output.
- [ ] Switch between available physical outputs (analogue, HDMI or Bluetooth); check that volume is appropriate for each device and that the previous output is not unexpectedly changed.
- [ ] Stop and restart the engine and sign out and back in; verify volume, mute and routing restoration.

For a volume-related report, capture the default sink and volume state before and after reproducing the issue:

```bash
pactl get-default-sink
pactl list sinks | grep -E 'Sink #|Name:|Mute:|Volume:'
wpctl status
```

Include the control used, selected output, enhancement state and observed behaviour. Review diagnostic output for private information before posting.

## Alpha 5.2 cold-boot routing regression tests

- [ ] Enable startup at login and automatic routing; choose the intended physical output.
- [ ] Shut down completely, power on, log in and play audio. Repeat several times.
- [ ] Confirm sound returns automatically if startup routing requires a service retry.
- [ ] Repeat with automatic routing disabled; verify the service respects the preference.
- [ ] Compare a reboot with a cold boot and check audio after manually restarting or stopping the service.

A successful recovery may include one service restart. Repeated retries,
persistent silence or incorrect physical output are regression reports.
Record the package version, whether sound was playing on login and the
following diagnostic output:

```bash
systemctl --user show cfx-audio.service -p ActiveState -p NRestarts -p ExecStart
journalctl --user -u cfx-audio.service -b --no-pager |
    grep -E 'Automatic routing|Scheduled restart|CFX Audio is running'
wpctl status
```

## Experimental ARM64

We specifically welcome results from physical ARM64 Linux systems
running PipeWire and WirePlumber. Initial native CI compilation and
automated tests passed, but hardware audio and DSP remain unverified.

If a release provides an experimental ARM64 Debian package, verify
the signature and checksum and install the architecture-matched file.
Run the native smoke test above. Please identify your board or CPU,
distribution, desktop, audio output and any DSP errors, underruns,
distortion or unusual CPU usage. Report whether the Control Centre
starts and whether audio routing, presets and effects operate normally.

Do not draw real-time latency or CPU performance conclusions from
cross-architecture emulation alone.

## Experimental AppImage and Arch packages

Repeat the applicable smoke tests on a clean system as well as an
upgrade scenario. AppImage does not install the COSMIC applet or
persistent startup-at-login service. Verify portable engine startup,
shutdown and audio restoration without moving or deleting the image
while the engine is running.

A community tester reported that both the Alpha 4 DEB and AppImage
worked on Kubuntu 26.10. This is encouraging but does not replace
Alpha 5 regression testing or a clean-system AppImage test.

See [PACKAGING.md](PACKAGING.md) for package-specific limitations and
[ROADMAP.md](../ROADMAP.md) for remaining development priorities.
