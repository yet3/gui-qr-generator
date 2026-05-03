mod controls;
mod qr_preview;

use iced::{Element, Subscription, Task, widget};

use crate::{controls::Controls, qr_preview::QrPeview};

#[derive(Debug, Clone)]
enum Message {
    Controls(controls::Message),
    QrPreview(qr_preview::Message),
}

#[derive(Default)]
struct App {
    controls: Controls,
    qr_preview: QrPeview,
}

impl App {
    pub fn view(&self) -> Element<'_, Message> {
        use widget::column;

        column![
            self.controls.view().map(Message::Controls),
            self.qr_preview.view().map(Message::QrPreview)
        ]
        .into()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Controls(msg) => {
                let (task, event) = self.controls.update(msg);

                if let Some(ev) = event {
                    match ev {
                        controls::Event::RegenerateQr(data) => {
                            self.qr_preview.regenerate_qr(data);
                        }
                    }
                }

                task.map(Message::Controls)
            }
            Message::QrPreview(msg) => self.qr_preview.update(msg).map(Message::QrPreview),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([self.qr_preview.subscription().map(Message::QrPreview)])
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .subscription(App::subscription)
        .run()
}
