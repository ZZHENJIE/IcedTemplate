use iced::{widget, window};

#[derive(Clone, Debug)]
pub enum Message {
    Open,
    WindowPos(Option<iced::Point>),
    WindowSize(iced::Size),
    CountAdd,
    CountSub,
    OpenSettingsWindow,
    OpenGithub,
}

pub struct MainWindow {
    pub id: iced::window::Id,
    pub count: i32,
}

impl MainWindow {
    pub fn new(id: iced::window::Id) -> Self {
        Self { id, count: 0 }
    }
}

impl crate::Widget for MainWindow {
    type Message = Message;
    fn update(&mut self, message: Self::Message, state: &mut crate::State) -> iced::Task<Message> {
        match message {
            Message::Open => iced::Task::none(),
            Message::OpenGithub => {
                if let Err(e) = open::that("https://github.com/ZZHENJIE/IcedTemplate") {
                    tracing::error!("open github url error: {}", e);
                }
                iced::Task::none()
            }
            Message::OpenSettingsWindow => {
                state
                    .pending_messages
                    .push(crate::Message::OpenSettingsWindow);
                iced::Task::none()
            }
            Message::CountAdd => {
                self.count += 1;
                iced::Task::none()
            }
            Message::CountSub => {
                self.count -= 1;
                iced::Task::none()
            }
            Message::WindowSize(size) => {
                state.config.data_mut().main_window.width = size.width;
                state.config.data_mut().main_window.height = size.height;
                iced::Task::none()
            }
            Message::WindowPos(pos) => {
                if let Some(pos) = pos {
                    state.config.data_mut().main_window.pos_x = Some(pos.x);
                    state.config.data_mut().main_window.pos_y = Some(pos.y);
                }
                iced::Task::none()
            }
        }
    }
    fn view(&self) -> iced::Element<'_, Self::Message> {
        widget::container(
            widget::column![
                widget::text("Iced Template"),
                widget::row![
                    widget::button("Add").on_press(Message::CountAdd),
                    widget::text!("{}", self.count),
                    widget::button("Sub").on_press(Message::CountSub),
                ]
                .spacing(5.0),
                widget::button("Settings Window").on_press(Message::OpenSettingsWindow),
                widget::button("Github").on_press(Message::OpenGithub),
            ]
            .spacing(10.0),
        )
        .padding(10.0)
        .center_x(iced::Length::Fill)
        .into()
    }
    fn subscription(&self) -> iced::Subscription<Self::Message> {
        iced::Subscription::none()
    }
}

impl crate::Window for MainWindow {
    fn settings(config: Option<&crate::domain::config::Window>) -> iced::window::Settings {
        let mut settings = iced::window::Settings::default();
        settings.exit_on_close_request = false;
        settings.min_size = Some(iced::Size::new(160.0, 120.0));

        if let Some(config) = config {
            settings.size = iced::Size::new(config.width, config.height);
            settings.position = {
                if config.pos_x.is_none() || config.pos_y.is_none() {
                    iced::window::Position::Centered
                } else {
                    iced::window::Position::Specific(iced::Point::new(
                        config.pos_x.unwrap_or_default(),
                        config.pos_y.unwrap_or_default(),
                    ))
                }
            };
        }

        settings
    }
    fn close_request(&self) -> bool {
        true
    }
    fn close(&mut self) -> iced::Task<Message> {
        let window_id = self.id.clone();
        window::size(window_id.clone())
            .map(Message::WindowSize)
            .chain(window::position(window_id.clone()).map(Message::WindowPos))
    }
    fn title(&self) -> String {
        "Main".to_string()
    }
    fn theme(&self) -> iced::Theme {
        iced::Theme::Dark
    }
}
