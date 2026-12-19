// SPDX-License-Identifier: AGPL-3.0-or-later

use cosmic::{
    Core, Element,
    app::Task,
    executor,
    iced::{self, widget::column, window},
    surface,
    widget::text,
};

const APP_ID: &str = "io.github.JoeSparkx_Software.CFXAudio.Applet";
const ICON_NAME: &str = "cfx-audio-symbolic";

fn main() -> iced::Result {
    cosmic::applet::run::<Applet>(())
}

struct Applet {
    core: Core,
    popup: Option<window::Id>,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    TogglePopup,
    Closed(window::Id),
}

impl cosmic::Application for Applet {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: ()) -> (Self, Task<Message>) {
        (Self { core, popup: None }, Task::none())
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Message> {
        Some(Message::Closed(id))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TogglePopup => {
                if let Some(id) = self.popup.take() {
                    surface::surface_task(surface::action::destroy_popup(id))
                } else if let Some(parent) = self.core.main_window_id() {
                    surface::surface_task(surface::action::app_popup(
                        |_| Default::default(),
                        move |app: &mut Applet| {
                            let id = window::Id::unique();
                            app.popup = Some(id);

                            app.core
                                .applet
                                .get_popup_settings(parent, id, None, None, None)
                        },
                        None,
                    ))
                } else {
                    Task::none()
                }
            }

            Message::Closed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }

                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        self.core
            .applet
            .autosize_window(
                self.core
                    .applet
                    .icon_button(ICON_NAME)
                    .on_press(Message::TogglePopup),
            )
            .into()
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Message> {
        if self.popup != Some(id) {
            return text::body("").into();
        }

        let content = column![
            text::title3("CFX Audio"),
            text::body("Native COSMIC audio controls"),
            text::caption("Applet development preview"),
        ]
        .spacing(12)
        .padding(16);

        self.core.applet.popup_container(content).into()
    }

    fn style(&self) -> Option<iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
