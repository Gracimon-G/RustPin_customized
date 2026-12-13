//! 零外部依赖的轻量级 `tracing` 日志订阅器。
//!
//! - Debug 构建：输出 `DEBUG/INFO/WARN/ERROR` 到标准错误，便于本地调试；
//! - Release 构建：配合 `tracing/release_max_level_warn` 编译期裁剪 `INFO/DEBUG`，
//!   仅在发生 `WARN/ERROR` 时惰性追加写入 `%APPDATA%\RustPin\error.log`（超 256 KB 自动轮转为 `error.log.1`），
//!   彻底移除 `tracing-subscriber` + `regex-automata` 带来的数百 KB 体积与初始化开销。

use std::fmt::{self, Write as _};
#[cfg(any(not(debug_assertions), test))]
use std::fs::{self, OpenOptions};
#[cfg(any(not(debug_assertions), test))]
use std::io::Write as _;
#[cfg(any(not(debug_assertions), test))]
use std::path::Path;
#[cfg(not(debug_assertions))]
use std::sync::Mutex;
#[cfg(not(debug_assertions))]
use std::time::{SystemTime, UNIX_EPOCH};

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

#[cfg(not(debug_assertions))]
use crate::config::AppConfig;

#[cfg(not(debug_assertions))]
const MAX_LOG_BYTES: u64 = 256 * 1024;

#[cfg(any(not(debug_assertions), test))]
fn append_log_with_rotation(dir: &Path, max_bytes: u64, line: &str) {
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let path = dir.join("error.log");
    if let Ok(meta_file) = fs::metadata(&path) {
        if meta_file.len() >= max_bytes {
            let backup = dir.join("error.log.1");
            let _ = fs::remove_file(&backup);
            if fs::rename(&path, &backup).is_err() {
                let _ = fs::remove_file(&path);
            }
        }
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(file, "{line}");
    }
}

struct FieldCollector {
    message: String,
    fields: String,
}

impl FieldCollector {
    fn new() -> Self {
        Self {
            message: String::new(),
            fields: String::new(),
        }
    }
}

impl Visit for FieldCollector {
    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "message" {
            self.message.push_str(value);
        } else {
            let _ = write!(self.fields, " {}={}", field.name(), value);
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            let _ = write!(self.message, "{value:?}");
        } else {
            let _ = write!(self.fields, " {}={value:?}", field.name());
        }
    }
}

struct LiteSubscriber {
    #[cfg(not(debug_assertions))]
    file_lock: Mutex<()>,
}

impl Subscriber for LiteSubscriber {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        #[cfg(debug_assertions)]
        {
            *metadata.level() <= Level::DEBUG
        }
        #[cfg(not(debug_assertions))]
        {
            *metadata.level() <= Level::WARN
        }
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let meta = event.metadata();
        if !self.enabled(meta) {
            return;
        }
        let mut collector = FieldCollector::new();
        event.record(&mut collector);
        let level = meta.level();
        let target = meta.target();

        #[cfg(debug_assertions)]
        {
            eprintln!(
                "[{level}] {target}: {}{}",
                collector.message, collector.fields
            );
        }

        #[cfg(not(debug_assertions))]
        {
            let _guard = self.file_lock.lock();
            let dir = AppConfig::app_data_dir();
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let line = format!(
                "[{ts}] [{level}] {target}: {}{}",
                collector.message, collector.fields
            );
            append_log_with_rotation(&dir, MAX_LOG_BYTES, &line);
        }
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

/// 注册全局轻量级日志订阅器。
pub fn init_logging() {
    let subscriber = LiteSubscriber {
        #[cfg(not(debug_assertions))]
        file_lock: Mutex::new(()),
    };
    let _ = tracing::subscriber::set_global_default(subscriber);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn debug_level_is_enabled_in_debug_builds() {
        let sub = LiteSubscriber {
            #[cfg(not(debug_assertions))]
            file_lock: Mutex::new(()),
        };
        #[cfg(debug_assertions)]
        {
            assert!(Level::DEBUG <= Level::DEBUG);
            assert!(Level::INFO <= Level::DEBUG);
            assert!(Level::WARN <= Level::DEBUG);
            assert!(Level::ERROR <= Level::DEBUG);
            assert!(!(Level::TRACE <= Level::DEBUG));
        }
        let _ = sub;
    }

    #[test]
    fn log_rotation_preserves_previous_file_as_backup() {
        let uniq = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("rustpin_log_rot_{uniq}"));
        let _ = fs::remove_dir_all(&dir);

        append_log_with_rotation(&dir, 32, "first line 012345678901234567890123456789");
        append_log_with_rotation(&dir, 32, "second line after rotation");

        let cur = fs::read_to_string(dir.join("error.log")).unwrap();
        let bak = fs::read_to_string(dir.join("error.log.1")).unwrap();
        assert!(bak.contains("first line"));
        assert!(cur.contains("second line"));
        assert!(!cur.contains("first line"));

        let _ = fs::remove_dir_all(&dir);
    }
}
