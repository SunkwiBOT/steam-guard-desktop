use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, TS)]
#[ts(export_to = "Installation.ts", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum Installation {
    Docker,
    HomeAssistant,
}

impl Installation {
    pub const ALL: [Self; 2] = [Self::Docker, Self::HomeAssistant];

    pub const fn variable(self) -> &'static str {
        match self {
            Self::Docker => "docker",
            Self::HomeAssistant => "home-assistant",
        }
    }

    pub const fn page_value(self) -> &'static str {
        match self {
            Self::Docker => "DOCKER",
            Self::HomeAssistant => "HOME_ASSISTANT",
        }
    }
}
