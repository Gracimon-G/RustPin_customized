pub mod clipboard;
pub mod dpi;
pub mod error;
pub mod hotkey;
pub mod instance;
pub mod memory;
pub mod monitor;
pub mod save;
pub mod shell;
pub mod tray;
pub mod window;

pub use clipboard::{
    read_clipboard_content, write_image_to_clipboard, write_text_to_clipboard, ClipboardContent,
};
pub use dpi::enable_per_monitor_v2;
pub use error::PlatformError;
pub use hotkey::{
    format_hotkey, parse_hotkey, HotKeyRegistration, ParsedHotKey, HOTKEY_CAPTURE_ID,
    HOTKEY_RESTORE_PIN_ID, HOTKEY_SHOW_ALL_PINS_ID,
};
pub use instance::SingleInstance;
pub use memory::trim_working_set;
pub use monitor::enumerate_monitors;
pub use save::{
    local_datetime_stamp, pick_file_dialog, pick_folder_dialog, save_file_dialog,
    save_png_with_dialog,
};
pub use shell::{
    create_start_menu_shortcut, ensure_start_menu_shortcut_on_startup, init_app_user_model_id,
    is_auto_start_enabled, set_auto_start,
};
pub use tray::{
    TrayIcon, CMD_CAPTURE, CMD_CREATE_SHORTCUT, CMD_EXIT, CMD_HISTORY, CMD_PIN_CLIPBOARD,
    CMD_RECENT_COLOR_BASE, CMD_RESTORE_PIN, CMD_SETTINGS, CMD_TOGGLE_PINS, CMD_UNTHRU_PINS,
    WM_TRAY_ICON,
};
pub use window::{collect_window_elements, enumerate_visible_windows, SnapWindow};
