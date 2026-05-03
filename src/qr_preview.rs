use iced::{
    Alignment, Element, Padding, Subscription, Task,
    widget::{button, image::Handle},
};
use image::{EncodableLayout, ImageEncoder, Luma, codecs::png::PngEncoder};
use qrcode::QrCode;
use std::{fs, path::PathBuf, time::Duration, vec};

#[derive(Debug, Clone)]
pub struct QrData {
    pub content: String,
    pub quiet_size: u32,
}

#[derive(Debug, Clone)]
pub struct Qr {
    img_data: Handle,
    width: u32,
    height: u32,
}

impl Default for QrData {
    fn default() -> Self {
        Self {
            content: "".to_string(),
            quiet_size: 2,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    GenerateQr(usize),
    UpdateQr((usize, Option<Qr>)),
    ExportQr(),
    SaveQrToFile(Option<PathBuf>),
}

pub struct QrPeview {
    qr: Option<Qr>,
    qr_data: QrData,
    counter: usize,
    debounce_generation: bool,
}

impl Default for QrPeview {
    fn default() -> Self {
        Self::new()
    }
}

async fn create_qr_code(counter: usize, qr_data: QrData) -> (usize, Option<Qr>) {
    let code = QrCode::new(qr_data.content.as_bytes()).unwrap();
    let mut renderer = code.render::<Luma<u8>>();
    if qr_data.quiet_size > 0 {
        renderer.quiet_zone_size(qr_data.quiet_size as u32);
    }
    renderer.min_dimensions(200, 200);
    let img_buff = renderer.quiet_zone(qr_data.quiet_size > 0).build();

    let mut png_bytes: Vec<u8> = vec![];
    let encoder = PngEncoder::new(&mut png_bytes);
    encoder
        .write_image(
            img_buff.as_bytes(),
            img_buff.width(),
            img_buff.height(),
            image::ColorType::L8.into(),
        )
        .unwrap();

    (
        counter,
        Some(Qr {
            img_data: Handle::from_bytes(png_bytes),
            width: img_buff.width(),
            height: img_buff.height(),
        }),
    )
}

impl QrPeview {
    pub fn new() -> Self {
        Self {
            qr: None,
            counter: 0,
            debounce_generation: false,
            qr_data: QrData::default(),
        }
    }

    pub fn regenerate_qr(&mut self, qr_data: QrData) {
        self.qr_data = qr_data;
        if self.qr_data.content.len() > 0 {
            self.debounce_generation = true;
            self.counter += 1;
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        use iced::{
            Background, Color, ContentFit, Length,
            widget::{column, container, image, row, stack, text},
        };

        let mut top_col = column![];

        if let Some(qr) = &self.qr {
            let mut qr_stack = stack![];
            qr_stack = qr_stack.push(image(&qr.img_data).content_fit(ContentFit::None));

            if self.counter > 0 {
                qr_stack = qr_stack.push(
                    container("Generating...")
                        .style(|_| container::Style {
                            background: Some(Background::Color(Color::from_rgba(
                                0.0, 0.0, 0.0, 0.75,
                            ))),
                            ..Default::default()
                        })
                        .width(200)
                        .height(200)
                        .center(Length::Fill),
                );
            }

            top_col = top_col.push(qr_stack);
            top_col = top_col.push(
                container(
                    row![
                        container(text(format!("{}x{}", qr.width, qr.height)))
                            .align_x(Alignment::Center)
                            .center_x(Length::Shrink),
                        container(button("Export").on_press(Message::ExportQr()))
                            .center_x(Length::Shrink)
                            .padding(Padding {
                                left: 12.0,
                                ..Default::default()
                            }),
                    ]
                    .align_y(Alignment::Center),
                )
                .center_x(Length::Fill)
                .padding(Padding {
                    top: 12.0,
                    ..Default::default()
                }),
            );
        } else {
            top_col = top_col.push(text("Nothing to see here!"))
        }

        container(container(top_col).center_x(Length::Shrink))
            .center(Length::Fill)
            .into()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::UpdateQr((counter, qr)) => {
                if counter == self.counter {
                    self.counter = 0;
                    self.qr = qr;
                }
                Task::none()
            }
            Message::GenerateQr(counter) => {
                if counter == self.counter {
                    self.debounce_generation = false;
                    Task::perform(
                        create_qr_code(counter, self.qr_data.clone()),
                        Message::UpdateQr,
                    )
                } else {
                    Task::none()
                }
            }
            Message::ExportQr() => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .set_title("Save As")
                        .add_filter("PNG", &["png"])
                        .set_file_name("qrcode.png")
                        .save_file()
                        .await
                        .map(|handle| handle.path().to_path_buf())
                },
                Message::SaveQrToFile,
            ),
            Message::SaveQrToFile(path) => {
                if let Some(path) = path {
                    if let Some(qr) = &self.qr {
                        if let Handle::Bytes(_, bytes) = &qr.img_data {
                            fs::write(path, bytes).unwrap();
                        }
                    }
                }

                Task::none()
            }
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        if self.debounce_generation {
            iced::time::every(Duration::from_secs_f32(0.25))
                .with(self.counter)
                .map(|(counter, _)| Message::GenerateQr(counter))
        } else {
            Subscription::none()
        }
    }
}
