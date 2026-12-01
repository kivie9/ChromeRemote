pub mod accounts;
pub mod logs;
pub mod posts;
pub mod rules;
pub mod settings;
pub mod tasks;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::db::{AppSettings, Database};
use crate::scheduler::SchedulerHandle;

pub use accounts::*;
pub use logs::*;
pub use posts::*;
pub use rules::*;
pub use settings::*;
pub use tasks::*;

pub struct AppState {
    pub db: Arc<Database>,
    pub scheduler: SchedulerHandle,
    pub quitting: Arc<AtomicBool>,
}

impl AppState {
    pub fn load_settings(&self) -> Result<AppSettings, String> {
        self.db.get_default_settings().map_err(|e| e.to_string())
    }
}
