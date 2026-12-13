/// The shape of the tray menu. A change of variant means the menu is rebuilt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayMenu {
    Idle,
    Tracking { description: String, detail: String },
}

/// Everything the tray shows at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayModel {
    pub title: Option<String>,
    pub tooltip: String,
    pub menu: TrayMenu,
}

/// One update the tray adapter must apply to go from one model to the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrayChange {
    Menu(TrayMenu),
    Header { description: String, detail: String },
    Title(Option<String>),
    Tooltip(String),
}
