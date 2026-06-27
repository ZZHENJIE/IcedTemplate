pub mod app {
    pub mod application;
    pub mod macros;
    pub mod message;
    pub mod state;
    pub mod widget;
    pub mod window;
}

pub mod domain {
    pub mod config;
}

pub mod window;

pub use {
    app::application::Application, app::message::Message, app::state::State, app::widget::Widget,
    app::window::Window, domain::config::Config,
};
