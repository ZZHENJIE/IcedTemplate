use iced::widget;

#[derive(Clone, Debug)]
pub enum Message {
    Open,
    ChangeRunning,
    Tick,
}

pub struct SettingsWindow {
    pub id: iced::window::Id,
    pub count: u64,
    pub running: bool,
}

impl SettingsWindow {
    pub fn new(id: iced::window::Id) -> Self {
        Self {
            id,
            count: 0,
            running: false,
        }
    }
}

impl crate::Widget for SettingsWindow {
    type Message = Message;

    fn update(&mut self, message: Self::Message, _: &mut crate::State) -> iced::Task<Message> {
        match message {
            Message::Open => iced::Task::none(),
            Message::ChangeRunning => {
                self.running = !self.running;
                iced::Task::none()
            }
            Message::Tick => {
                if self.running {
                    self.count += 1;
                }
                iced::Task::none()
            }
        }
    }
    fn view(&self) -> iced::Element<'_, Self::Message> {
        widget::container(
            widget::row![
                widget::button("Start/Stop").on_press(Message::ChangeRunning),
                widget::text!("{}", self.count),
            ]
            .spacing(5.0),
        )
        .padding(10.0)
        .center_x(iced::Length::Fill)
        .into()
    }
    fn subscription(&self) -> iced::Subscription<Self::Message> {
        if self.running {
            iced::time::every(std::time::Duration::from_secs(1)).map(|_| Message::Tick)
        } else {
            iced::Subscription::none()
        }
    }
}

impl crate::Window for SettingsWindow {
    fn settings(_: Option<&crate::domain::config::Window>) -> iced::window::Settings {
        iced::window::Settings {
            size: iced::Size::new(800.0, 600.0),
            position: iced::window::Position::Centered,
            min_size: Some(iced::Size::new(400.0, 300.0)),
            exit_on_close_request: false,
            ..Default::default()
        }
    }

    fn close_request(&self) -> bool {
        true
    }
    fn close(&mut self) -> iced::Task<Message> {
        iced::Task::none()
    }
    fn title(&self) -> String {
        "Settings".to_string()
    }
    fn theme(&self) -> iced::Theme {
        iced::Theme::Dark
    }
}
