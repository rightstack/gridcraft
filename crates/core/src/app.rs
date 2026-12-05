//! The application name GridCraft writes into the files it saves (xlsx `docProps/app.xml`, `<fileVersion appName>`,
//! pivot `refreshedBy`, PDF `/Producer` and `/Creator`). An embedder that ships GridCraft under its own name sets it
//! once at start-up; the default is "GridCraft".

use std::sync::OnceLock;

/// The default application name.
pub const DEFAULT_APP_NAME: &str = "GridCraft";

static APP_NAME: OnceLock<String> = OnceLock::new();

/// The name saved files carry as the application that wrote them.
pub fn app_name() -> &'static str {
    APP_NAME.get().map_or(DEFAULT_APP_NAME, String::as_str)
}

/// Set the application name for this process. Only the first call counts (files saved earlier must not disagree
/// with later ones); returns whether this call set it. An empty or blank name is refused.
pub fn set_app_name(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty() && APP_NAME.set(name.to_string()).is_ok()
}
