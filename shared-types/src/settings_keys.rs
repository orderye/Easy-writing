//! `app_setting` 键名的唯一来源。
//!
//! 前后端都用这些常量读写设置。键名写错在运行时只会静默回落到默认值，
//! 因此机器护栏（`src-tauri/tests/settings_keys_guard.rs`）会扫描源码：
//! 前端不得再出现裸字符串键，后端出现的键必须属于 `ALL_KEYS`。

pub const THEME: &str = "theme";
pub const UI_BACKGROUND_STYLE: &str = "ui_background_style";
pub const UI_BACKGROUND_MOTION: &str = "ui_background_motion";
pub const UI_TRANSPARENCY: &str = "ui_transparency";
pub const FONT_SIZE: &str = "font_size";
pub const LINE_HEIGHT: &str = "line_height";
pub const AUTO_SAVE_INTERVAL: &str = "auto_save_interval";
pub const LEFT_PANEL_VISIBLE: &str = "left_panel_visible";
pub const RIGHT_PANEL_VISIBLE: &str = "right_panel_visible";

pub const AUTO_EXTRACT: &str = "auto_extract";
pub const DAILY_GOAL: &str = "daily_goal";
pub const REVISION_SNAPSHOT_LIMIT: &str = "revision_snapshot_limit";

pub const BACKUP_KEEP_RECENT: &str = "backup_keep_recent";
pub const BACKUP_KEEP_DAILY: &str = "backup_keep_daily";
pub const BACKUP_KEEP_WEEKLY: &str = "backup_keep_weekly";

pub const CONFLICT_CHECK_ENABLED: &str = "conflict_check_enabled";
pub const CONFLICT_CHECK_SCOPE: &str = "conflict_check_scope";
pub const CONFLICT_CONFIDENCE_THRESHOLD: &str = "conflict_confidence_threshold";

pub const EXTRACTION_MODE: &str = "extraction_mode";
pub const EXTRACTION_CHUNK_THRESHOLD: &str = "extraction_chunk_threshold";
pub const FORESHADOW_OVERDUE_CHAPTERS: &str = "foreshadow_overdue_chapters";

pub const UPDATE_CHECK_URL: &str = "update_check_url";
pub const IGNORED_UPDATE_VERSION: &str = "ignored_update_version";
pub const LAST_UPDATE_CHECK_TIME: &str = "last_update_check_time";
pub const AUTO_CHECK_UPDATE: &str = "auto_check_update";

/// 所有已知键。新增键必须同时加入这里，否则守卫测试会失败。
pub const ALL_KEYS: &[&str] = &[
    THEME,
    UI_BACKGROUND_STYLE,
    UI_BACKGROUND_MOTION,
    UI_TRANSPARENCY,
    FONT_SIZE,
    LINE_HEIGHT,
    AUTO_SAVE_INTERVAL,
    LEFT_PANEL_VISIBLE,
    RIGHT_PANEL_VISIBLE,
    AUTO_EXTRACT,
    DAILY_GOAL,
    REVISION_SNAPSHOT_LIMIT,
    BACKUP_KEEP_RECENT,
    BACKUP_KEEP_DAILY,
    BACKUP_KEEP_WEEKLY,
    CONFLICT_CHECK_ENABLED,
    CONFLICT_CHECK_SCOPE,
    CONFLICT_CONFIDENCE_THRESHOLD,
    EXTRACTION_MODE,
    EXTRACTION_CHUNK_THRESHOLD,
    FORESHADOW_OVERDUE_CHAPTERS,
    UPDATE_CHECK_URL,
    IGNORED_UPDATE_VERSION,
    LAST_UPDATE_CHECK_TIME,
    AUTO_CHECK_UPDATE,
];

/// 恢复远端备份时需要保留的「本机设置」。
///
/// `app_setting` 全部是设备/界面偏好，不属于作品内容；远端全库覆盖后
/// 这些值应继续用本机的，而不是被来源设备覆盖。
pub const LOCAL_ONLY_KEYS: &[&str] = ALL_KEYS;
