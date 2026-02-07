// UI 모듈

pub mod camera;
pub mod console;
pub mod input;
pub mod inventory;
pub mod layout;
pub mod status;

pub use layout::setup_ui_layout_system;
pub use camera::update_camera_viewport;
pub use console::ConsoleLog;
pub use status::{StatusTextHp, StatusTextMp, StatusTextName};
pub use input::{InputButton, ButtonAction};

// Duplicates removed
