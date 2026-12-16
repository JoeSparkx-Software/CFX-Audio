// SPDX-License-Identifier: AGPL-3.0-or-later

mod app;
mod message;
mod views;

use app::App;
use cosmic::app::Settings;
use cosmic::iced::Size;

fn main() -> cosmic::iced::Result {
    let settings = Settings::default().size(Size::new(1200.0, 720.0));

    cosmic::app::run::<App>(settings, ())
}
