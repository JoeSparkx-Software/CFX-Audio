# SPDX-License-Identifier: AGPL-3.0-or-later

%global debug_package %{nil}

Name:           cosmic-audio-fx
Version:        %{cafx_version}
Release:        %{cafx_release}%{?dist}
Summary:        System-wide audio enhancement for Linux
License:        AGPL-3.0-or-later
URL:            https://github.com/JoeSparkx-Software/Cosmic-Audio-FX

BuildRequires:  systemd-rpm-macros

Requires:       pipewire
Requires:       wireplumber
Requires:       systemd
Requires:       fontconfig
Requires:       libwayland-client
Requires:       libwayland-cursor
Requires:       libX11
Requires:       libXi
Requires:       libXcursor
Requires:       libXrandr
Requires:       libxkbcommon-x11

Recommends:     pipewire-pulseaudio
Recommends:     vulkan-loader
Recommends:     mesa-libEGL
Recommends:     mesa-libGL
Recommends:     xdg-desktop-portal

Requires(pre):  systemd, util-linux
Requires(preun): systemd

%description
Cosmic Audio FX provides real-time audio enhancement,
equalisation, audio presets and system-wide PipeWire
integration through a native graphical application.

Includes a persistent background audio engine and a
command-line control interface.

%prep

%build

%install
mkdir -p %{buildroot}
cp -a %{cafx_stage}/. %{buildroot}/
find %{buildroot} -type d -exec chmod 0755 {} +

mkdir -p %{buildroot}%{_licensedir}/%{name}
mv %{buildroot}%{_docdir}/%{name}/LICENSE \
   %{buildroot}%{_licensedir}/%{name}/LICENSE

%pre
# Stop active engines before replacing their executable.
if [ -d /run/systemd/system ] &&
   [ -x /usr/libexec/cosmic-audio-fx/cafx_audio_runner ]; then

    echo "Cosmic Audio FX: preparing existing installation"

    for bus in /run/user/[0-9]*/bus; do
        [ -S "$bus" ] || continue

        runtime="${bus%/bus}"
        uid="${runtime##*/}"
        username="$(getent passwd "$uid" | cut -d: -f1)"

        [ -n "$username" ] || continue

        if runuser -u "$username" -- env \
            XDG_RUNTIME_DIR="$runtime" \
            DBUS_SESSION_BUS_ADDRESS="unix:path=$bus" \
            systemctl --user is-active --quiet cosmic-audio-fx.service
        then
            echo "Cosmic Audio FX: stopping engine for $username"

            runuser -u "$username" -- env \
                XDG_RUNTIME_DIR="$runtime" \
                DBUS_SESSION_BUS_ADDRESS="unix:path=$bus" \
                systemctl --user stop cosmic-audio-fx.service || exit 1
        fi
    done
fi

exit 0

%preun
%systemd_user_preun cosmic-audio-fx.service

%files
%license %{_licensedir}/%{name}/LICENSE
%doc %{_docdir}/%{name}/README.md
%doc %{_docdir}/%{name}/ACKNOWLEDGEMENTS.md
%doc %{_docdir}/%{name}/COMMAND_LINE_OPTIONS.md

%{_bindir}/cosmic-audio-fx
%{_bindir}/cosmic-audio-fx-cli
%{_libexecdir}/cosmic-audio-fx/
%{_userunitdir}/cosmic-audio-fx.service
%{_datadir}/cosmic-audio-fx/
%{_datadir}/applications/io.github.JoeSparkx_Software.CosmicAudioFX.desktop
%{_datadir}/icons/hicolor/scalable/apps/io.github.JoeSparkx_Software.CosmicAudioFX.svg
%{_datadir}/icons/CosmicAudioFX/
