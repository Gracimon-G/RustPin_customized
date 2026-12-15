use std::path::{Path, PathBuf};

use tracing::{info, warn};
use windows::core::{w, Interface, HSTRING, PCWSTR, PROPVARIANT};
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, S_FALSE, S_OK};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
    REG_VALUE_TYPE,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{IShellLinkW, SetCurrentProcessExplicitAppUserModelID, ShellLink};

pub const APP_USER_MODEL_ID: &str = "GracimonG.RustPin.App";
const RUN_SUBKEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const RUN_VALUE_NAME: PCWSTR = w!("RustPin");

/// 为当前进程绑定显式 `AppUserModelID`，确保开始菜单快捷方式与任务栏图标正确归组并支持固定。
pub fn init_app_user_model_id() {
    unsafe {
        if let Err(err) = SetCurrentProcessExplicitAppUserModelID(w!("GracimonG.RustPin.App")) {
            warn!("SetCurrentProcessExplicitAppUserModelID failed: {err}");
        }
    }
}

pub fn format_autostart_command(exe_path: &Path) -> String {
    format!("\"{}\" --minimized", exe_path.display())
}

/// 通过 Win32 注册表 API 读写当前用户的 `Run` 开机自启项（无需管理员权限）。
pub fn set_auto_start(enabled: bool) -> std::io::Result<()> {
    if enabled {
        let exe = std::env::current_exe()?;
        let cmd = format_autostart_command(&exe);
        let wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes: &[u8] =
            unsafe { std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2) };

        let mut hkey = HKEY::default();
        let err = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                RUN_SUBKEY,
                0,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut hkey,
                None,
            )
        };
        if err.0 != 0 {
            return Err(std::io::Error::from_raw_os_error(err.0 as i32));
        }

        let set_err = unsafe { RegSetValueExW(hkey, RUN_VALUE_NAME, 0, REG_SZ, Some(bytes)) };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if set_err.0 != 0 {
            return Err(std::io::Error::from_raw_os_error(set_err.0 as i32));
        }
        info!(cmd = %cmd, "registered HKCU Run auto-start entry");
    } else {
        let mut hkey = HKEY::default();
        let open_err =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_SET_VALUE, &mut hkey) };
        if open_err == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        if open_err.0 != 0 {
            return Err(std::io::Error::from_raw_os_error(open_err.0 as i32));
        }
        let del_err = unsafe { RegDeleteValueW(hkey, RUN_VALUE_NAME) };
        unsafe {
            let _ = RegCloseKey(hkey);
        }
        if del_err.0 != 0 && del_err != ERROR_FILE_NOT_FOUND {
            return Err(std::io::Error::from_raw_os_error(del_err.0 as i32));
        }
        info!("removed HKCU Run auto-start entry");
    }
    Ok(())
}

/// 查询当前用户注册表中是否已写入 `RustPin` 自启项。
pub fn is_auto_start_enabled() -> bool {
    let mut hkey = HKEY::default();
    let open_err =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_QUERY_VALUE, &mut hkey) };
    if open_err.0 != 0 {
        return false;
    }
    let mut ty = REG_VALUE_TYPE::default();
    let mut size = 0u32;
    let query_err = unsafe {
        RegQueryValueExW(
            hkey,
            RUN_VALUE_NAME,
            None,
            Some(&mut ty),
            None,
            Some(&mut size),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    query_err.0 == 0 && size > 2
}

/// 返回开始菜单快捷方式目标路径：`%APPDATA%\Microsoft\Windows\Start Menu\Programs\RustPin.lnk`。
pub fn start_menu_shortcut_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("RustPin.lnk"),
    )
}

/// 在当前用户开始菜单创建/更新带完整图标与 `AppUserModelID` 的 `.lnk` 快捷方式，
/// 使绿色单文件版可被 Windows 开始菜单检索并固定到开始屏幕或任务栏。
pub fn create_start_menu_shortcut() -> std::io::Result<PathBuf> {
    let lnk_path = start_menu_shortcut_path()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "APPDATA not set"))?;
    if let Some(parent) = lnk_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let exe = std::env::current_exe()?;
    let work_dir = exe
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = hr == S_OK || hr == S_FALSE;
        let res = (|| -> windows::core::Result<()> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&HSTRING::from(exe.as_os_str()))?;
            link.SetWorkingDirectory(&HSTRING::from(work_dir.as_os_str()))?;
            link.SetDescription(w!("RustPin 截图、矢量标注与桌面贴图工具"))?;
            link.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0)?;

            let store: IPropertyStore = link.cast()?;
            let aumid_prop = PROPVARIANT::from(APP_USER_MODEL_ID);
            store.SetValue(&PKEY_AppUserModel_ID, &aumid_prop)?;
            store.Commit()?;

            let persist: IPersistFile = link.cast()?;
            persist.Save(&HSTRING::from(lnk_path.as_os_str()), true)?;
            Ok(())
        })();
        if should_uninit {
            CoUninitialize();
        }
        res.map_err(|err| std::io::Error::other(format!("IShellLinkW failed: {err}")))?;
    }

    info!(path = %lnk_path.display(), "created Start Menu shortcut");
    Ok(lnk_path)
}

/// 首次运行时自动创建开始菜单快捷方式；若快捷方式已存在则同步刷新路径，若用户曾手动删除则不强行重建。
pub fn ensure_start_menu_shortcut_on_startup() {
    let Some(lnk_path) = start_menu_shortcut_path() else {
        return;
    };
    let marker = std::env::var_os("APPDATA")
        .map(|a| PathBuf::from(a).join("RustPin").join(".shortcut_created"));

    let already_initialized = marker.as_ref().is_some_and(|p| p.exists());
    if lnk_path.exists() || !already_initialized {
        if let Err(err) = create_start_menu_shortcut() {
            warn!("failed to create Start Menu shortcut on startup: {err}");
            return;
        }
        if let Some(m) = marker {
            if let Some(parent) = m.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(m, b"1");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_command_quotes_exe_path_with_minimized_flag() {
        let p = Path::new(r"C:\Program Files\RustPin\rustpin.exe");
        assert_eq!(
            format_autostart_command(p),
            "\"C:\\Program Files\\RustPin\\rustpin.exe\" --minimized"
        );
    }
}
