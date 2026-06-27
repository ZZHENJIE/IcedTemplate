use std::fmt::Debug;

pub trait Widget {
    type Message: Clone + Debug;

    fn update(&mut self, _: Self::Message, _: &mut crate::State) -> iced::Task<Self::Message> {
        iced::Task::none()
    }
    fn view(&self) -> iced::Element<'_, Self::Message> {
        iced::widget::space().into()
    }
    fn subscription(&self) -> iced::Subscription<Self::Message> {
        iced::Subscription::none()
    }
}
