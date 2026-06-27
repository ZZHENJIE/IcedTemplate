use iced_template::{Application, Config, State};

fn app_settings() -> iced::Settings {
    iced::Settings {
        id: Some("zzhenjie.iced_template".to_string()),
        vsync: false,
        ..Default::default()
    }
}

fn main() -> anyhow::Result<()> {
    let dir = zzhenjie_utils::ProjectDirs::new("com", "zzhenjie", "iced_template")
        .expect("Project Dir Init Error");

    let mut config: zzhenjie_utils::Config<Config> =
        zzhenjie_utils::Config::new(dir.config_file("iced_template", "json", "{}")?);
    let _ = config.load()?;

    let mut logger = zzhenjie_utils::Logger::new(dir.logging_dir("iced_template_logs")?);
    logger
        .set_level(config.data().logging.level.clone())
        .add_directives_with_str(
            format!("iced_winit={}", config.data().logging.iced_winit_level).as_str(),
        )?
        .add_directives_with_str(
            format!("iced_wgpu={}", config.data().logging.iced_wgpu_level).as_str(),
        )?;
    let _guard = logger.run();

    tracing::info!("System init success.");

    let state = State {
        dir,
        config,
        pending_messages: Vec::new(),
    };

    let _ = iced::daemon(
        move || Application::new(state.clone()),
        Application::update,
        Application::view,
    )
    .title(Application::title)
    .theme(Application::theme)
    .subscription(Application::subscription)
    .settings(app_settings())
    .run()?;

    Ok(())
}
