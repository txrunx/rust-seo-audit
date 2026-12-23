//! Every app lives in its own folder here and is switched on in `client.toml`.
//! This file is the only place that connects them to the rest of the program.

pub mod seo;

use crate::auth::Role;
use crate::config::Config;
use crate::db::Writer;
use crate::error::Result;
use crate::{alerts, App};
use axum::Router;

/// What the apps keep in memory while the program runs.
pub struct Running {
    pub seo: seo::Engine,
}

impl Running {
    pub fn new(config: &Config) -> std::result::Result<Self, String> {
        Ok(Self {
            seo: seo::Engine::new(config)?,
        })
    }
}

pub fn create_tables(w: &Writer) -> Result<()> {
    seo::create_tables(w)?;
    Ok(())
}

pub fn routes(config: &Config) -> Router<App> {
    let mut router = Router::new();
    if config.apps.seo {
        router = router.merge(seo::routes());
    }
    if config.apps.use_alerts() {
        router = router.merge(alerts::routes());
    }
    router
}

/// Menu entries of the enabled apps: address, label and the role that sees it.
/// The first one a person may see is their start page.
pub fn menu(config: &Config) -> Vec<(&'static str, &'static str, Role)> {
    let mut menu = Vec::new();
    if config.apps.seo {
        menu.push(seo::MENU);
    }
    if config.apps.use_alerts() {
        menu.push(alerts::MENU);
    }
    menu
}

pub fn start_jobs(app: &App) {
    if app.config.apps.seo {
        tokio::spawn(seo::run_checks(app.clone()));
    }
}

