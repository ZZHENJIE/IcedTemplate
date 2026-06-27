#[derive(Clone)]
pub struct State {
    pub dir: zzhenjie_utils::dir::ProjectDirs,
    pub config: zzhenjie_utils::config::Config<crate::domain::config::Config>,
    pub pending_messages: Vec<crate::Message>,
}

impl State {
    pub fn emit(&mut self, message: crate::Message) {
        self.pending_messages.push(message);
    }
}
