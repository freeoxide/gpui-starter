use crate::state::config_store::{APP_STATE_VERSION, AppConfig};

pub fn migrate(mut config: AppConfig) -> AppConfig {
    if config.version < APP_STATE_VERSION {
        config.version = APP_STATE_VERSION;
    }
    config
}

#[cfg(test)]
#[path = "migrations.test.rs"]
mod migrations_test;
