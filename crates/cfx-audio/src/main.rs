// SPDX-License-Identifier: AGPL-3.0-or-later

mod app;
mod appearance;
mod links;
mod message;
mod renderer;
mod spectrum;
mod theme;
mod update_preferences;
mod updates;
mod views;

use app::App;
use cosmic::app::Settings;
use cosmic::iced::Size;

fn main() -> cosmic::iced::Result {
    renderer::configure_backend();

    let settings = Settings::default()
        .default_icon_theme("CFXAudio")
        .size(Size::new(960.0, 540.0))
        .default_text_size(13.0)
        .transparent(false)
        .theme(theme::application_theme());

    cosmic::app::run::<App>(settings, ())
}
