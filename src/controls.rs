use iced::{self, Element, Padding, Task, widget::text_editor};

use crate::qr_preview::QrData;

#[derive(Debug, Clone)]
pub enum Message {
    OnEditorAction(text_editor::Action),
    UpdateQuiteSize(i32),
}

pub enum Event {
    RegenerateQr(QrData),
}

pub struct Controls {
    editor: text_editor::Content,
    quiet_size: i32,
}

impl Default for Controls {
    fn default() -> Self {
        Self::new()
    }
}

impl Controls {
    pub fn new() -> Self {
        Self {
            quiet_size: 2,
            editor: text_editor::Content::default(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        use iced::{
            Alignment,
            widget::{column, container, row, slider, text},
        };

        let editor = text_editor(&self.editor)
            .wrapping(text::Wrapping::Word)
            .min_height(90)
            .size(18)
            .on_action(Message::OnEditorAction);

        container(column![
            editor,
            container(
                row![
                    text("0"),
                    container(slider(0..=12, self.quiet_size, Message::UpdateQuiteSize).step(1))
                        .padding(Padding {
                            left: 12.0,
                            right: 12.0,
                            ..Default::default()
                        }),
                    text("12")
                ]
                .align_y(Alignment::Center)
            )
            .padding(Padding {
                top: 12.0,
                ..Default::default()
            }),
        ])
        .padding(12)
        .into()
    }

    pub fn update(&mut self, message: Message) -> (Task<Message>, Option<Event>) {
        match message {
            Message::OnEditorAction(action) => {
                if let text_editor::Action::Edit(_) = &action {
                    self.editor.perform(action);
                    return (
                        Task::none(),
                        Some(Event::RegenerateQr(QrData {
                            content: self.editor.text().clone(),
                            quiet_size: self.quiet_size as u32,
                        })),
                    );
                }
                self.editor.perform(action);
                (Task::none(), None)
            }
            Message::UpdateQuiteSize(size) => {
                self.quiet_size = size;
                return (
                    Task::none(),
                    Some(Event::RegenerateQr(QrData {
                        content: self.editor.text().clone(),
                        quiet_size: self.quiet_size as u32,
                    })),
                );
            }
        }
    }
}
