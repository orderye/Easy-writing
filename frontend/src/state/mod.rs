use crate::save_state::SaveStatus;
use leptos::prelude::*;
use shared_types::{
    Chapter, ChapterHeader, ConflictInfo, DeviceStateInfo, ExportProgress, ExportSummary,
    ExtractionCandidate, ForeshadowRow, MissingKeyInfo, Novel, PendingNotice, Volume,
};

#[derive(Clone, Copy, Debug)]
pub struct AppContext {
    pub current_novel: RwSignal<Option<Novel>>,
    pub novels_list: RwSignal<Vec<Novel>>,
    pub volumes_list: RwSignal<Vec<Volume>>,
    pub current_volume: RwSignal<Option<Volume>>,
    pub current_chapter: RwSignal<Option<Chapter>>,
    pub chapters_map: RwSignal<Vec<ChapterHeader>>,
    
    // UI Panel controls
    pub left_panel_open: RwSignal<bool>,
    pub right_panel_open: RwSignal<bool>,
    pub active_settings_tab: RwSignal<String>,
    pub ai_chat_open: RwSignal<bool>,
    /// Folio 顶部主视图切换：`write`（写作）| `settings`（设定）| `structure`（目录）
    pub active_view: RwSignal<String>,
    /// Folio 右侧检查器标签：`refine`（润色）| `extract`（提炼）| `notes`（笔记）
    pub inspector_tab: RwSignal<String>,
    /// 玻璃材质模式：`frosted`（磨砂玻璃）| `clear`（通透玻璃）
    pub glass_mode: RwSignal<String>,
    /// 古典油画背景：`seascape` | `sunset`
    pub wallpaper: RwSignal<String>,
    
    // Editor status
    pub save_status: RwSignal<SaveStatus>,
    pub word_count: RwSignal<u32>,
    pub is_editor_mounted: RwSignal<bool>,
    pub is_ghost_completion_enabled: RwSignal<bool>,
    pub lexicon_version: RwSignal<u32>,
    /// 每次编辑器内容变更自增。用于判定"保存期间是否又有新编辑"：
    /// 保存开始时记下序号，完成时若不相等，说明磁盘内容已经落后，
    /// 必须保持 dirty 而不是标记为已保存（见 `crate::save_state`）。
    pub edit_seq: RwSignal<u64>,
    /// 自动保存连续失败后的常驻告警文案。为 `None` 表示无告警。
    pub save_alert: RwSignal<Option<String>>,
    /// 编辑器尚未挂载时被 `set_content` 拒绝的正文，挂载后回放。
    ///
    /// 注意语义是**最后写入胜出**（不是队列）：挂载前连续切两次章时，
    /// 后一次会覆盖前一次 —— 这是刻意的，用户最终停留在哪一章就该显示哪一章。
    pub pending_editor_content: RwSignal<Option<String>>,

    // App Preferences & Theme
    pub theme: RwSignal<String>,
    pub font_size: RwSignal<u32>,
    pub line_height: RwSignal<String>,
    pub auto_save_interval: RwSignal<u32>,

    // Unsaved changes confirm modal
    pub pending_switch_chapter: RwSignal<Option<ChapterHeader>>,
    pub is_unsaved_modal_open: RwSignal<bool>,

    // AI & Modals state
    pub is_config_open: RwSignal<bool>,
    pub is_extract_modal_open: RwSignal<bool>,
    pub is_extracting: RwSignal<bool>,
    pub extraction_candidates: RwSignal<Vec<ExtractionCandidate>>,
    pub is_conflict_modal_open: RwSignal<bool>,
    pub current_conflict: RwSignal<Option<ConflictInfo>>,
    pub pending_conflict_text: RwSignal<Option<String>>,
    pub is_revisions_modal_open: RwSignal<bool>,
    pub is_setting_changes_modal_open: RwSignal<bool>,
    pub is_trash_modal_open: RwSignal<bool>,
    /// 作品管理器（新建 / 切换 / 删除作品）
    pub is_novel_manager_open: RwSignal<bool>,
    pub settings_search_query: RwSignal<String>,
    pub chapter_search_query: RwSignal<String>,
    pub chapter_status_filter: RwSignal<String>,
    /// 右栏 POV 筛选（任务书 T11）：空串 = 不过滤；值为角色 id。
    pub chapter_pov_filter: RwSignal<String>,
    /// 右栏故事时间筛选（任务书 T11）：空串 = 不过滤，做子串匹配。
    pub chapter_story_time_filter: RwSignal<String>,
    pub is_import_modal_open: RwSignal<bool>,
    /// 图库（浏览本作品图片资产、把已入库图片插回正文）
    pub is_asset_gallery_open: RwSignal<bool>,
    pub is_update_modal_open: RwSignal<bool>,
    pub available_update: RwSignal<Option<shared_types::AppUpdateInfo>>,
    pub has_update_badge: RwSignal<bool>,
    pub is_checking_update: RwSignal<bool>,

    // 跨设备同步保护（任务书 T04）
    /// 本机设备身份与上次同步时间。
    pub device_state: RwSignal<Option<DeviceStateInfo>>,
    /// 上次退出时因跨设备冲突而跳过的提示，等作者处理。
    ///
    /// 退出应用时**不能**弹阻塞窗口（那会让「关掉应用」变成
    /// 「必须先处理冲突」），所以冲突被记在这里，下次启动再提示。
    pub pending_sync_notice: RwSignal<Option<PendingNotice>>,
    /// 设置弹窗当前标签页。提到全局是为了让「启动提示条」能跳到
    /// 「WebDAV 整库同步」页处理冲突。
    pub config_active_tab: RwSignal<String>,
    /// 本机钥匙串里缺失的密钥（模型接口 / WebDAV 密码）。
    ///
    /// 启动时体检一次，设置页据此显示「缺少密钥」徽标。
    pub missing_keys: RwSignal<Vec<MissingKeyInfo>>,

    // 作品导出（任务书 T02）
    /// 导出弹层是否打开。
    pub is_export_modal_open: RwSignal<bool>,
    /// 导出是否正在执行。
    pub export_running: RwSignal<bool>,
    /// 最近一次进度事件（由后端推送）。
    pub export_progress: RwSignal<Option<ExportProgress>>,
    /// 最近一次导出的结果摘要。
    pub export_summary: RwSignal<Option<ExportSummary>>,
    /// 导出过程中的错误文案。
    pub export_error: RwSignal<Option<String>>,

    // 全书搜索与替换（任务书 T09）
    /// 搜索/替换弹层是否打开（Cmd/Ctrl+F 切换）。
    pub is_search_open: RwSignal<bool>,
    /// 全局快速指令面板是否打开 (Cmd/Ctrl+K)。
    pub is_command_palette_open: RwSignal<bool>,
    /// 段落聚光灯聚焦模式
    pub is_spotlight_mode: RwSignal<bool>,

    // 写作辅助（任务书 T11）
    /// 专注/打字机模式：隐藏左右两栏。纯 CSS 切换，不触碰编辑器实例。
    pub is_focus_mode: RwSignal<bool>,
    /// 打字机模式：光标行滚动到编辑区中部。由 Tiptap 桥实现滚动。
    pub is_typewriter_mode: RwSignal<bool>,
    /// 今日净增字数（按当前作品）。
    pub today_net_words: RwSignal<i64>,
    /// 每日目标字数；0 = 未设置（状态栏不显示目标进度）。
    pub daily_goal: RwSignal<i64>,
    /// 伏笔看板共享数据（T10）：看板读写、状态栏只读展示未回收与超期计数。
    pub foreshadow_board: RwSignal<Vec<ForeshadowRow>>,
}

impl AppContext {
    pub fn new() -> Self {
        Self {
            current_novel: RwSignal::new(None),
            novels_list: RwSignal::new(Vec::new()),
            volumes_list: RwSignal::new(Vec::new()),
            current_volume: RwSignal::new(None),
            current_chapter: RwSignal::new(None),
            chapters_map: RwSignal::new(Vec::new()),
            left_panel_open: RwSignal::new(true),
            right_panel_open: RwSignal::new(true),
            active_settings_tab: RwSignal::new("worldview".to_string()),
            ai_chat_open: RwSignal::new(false),
            active_view: RwSignal::new("write".to_string()),
            inspector_tab: RwSignal::new("refine".to_string()),
            glass_mode: RwSignal::new("frosted".to_string()),
            wallpaper: RwSignal::new("seascape".to_string()),
            save_status: RwSignal::new(SaveStatus::Saved),
            word_count: RwSignal::new(0),
            is_editor_mounted: RwSignal::new(false),
            is_ghost_completion_enabled: RwSignal::new(true),
            lexicon_version: RwSignal::new(0),
            edit_seq: RwSignal::new(0),
            save_alert: RwSignal::new(None),
            pending_editor_content: RwSignal::new(None),

            theme: RwSignal::new("system".to_string()),
            font_size: RwSignal::new(16),
            line_height: RwSignal::new("1.8".to_string()),
            auto_save_interval: RwSignal::new(30),

            pending_switch_chapter: RwSignal::new(None),
            is_unsaved_modal_open: RwSignal::new(false),

            is_config_open: RwSignal::new(false),
            is_extract_modal_open: RwSignal::new(false),
            is_extracting: RwSignal::new(false),
            extraction_candidates: RwSignal::new(Vec::new()),
            is_conflict_modal_open: RwSignal::new(false),
            current_conflict: RwSignal::new(None),
            pending_conflict_text: RwSignal::new(None),
            is_revisions_modal_open: RwSignal::new(false),
            is_setting_changes_modal_open: RwSignal::new(false),
            is_trash_modal_open: RwSignal::new(false),
            is_novel_manager_open: RwSignal::new(false),
            settings_search_query: RwSignal::new(String::new()),
            chapter_search_query: RwSignal::new(String::new()),
            chapter_status_filter: RwSignal::new("all".to_string()),
            chapter_pov_filter: RwSignal::new(String::new()),
            chapter_story_time_filter: RwSignal::new(String::new()),
            is_import_modal_open: RwSignal::new(false),
            is_asset_gallery_open: RwSignal::new(false),
            is_update_modal_open: RwSignal::new(false),
            available_update: RwSignal::new(None),
            has_update_badge: RwSignal::new(false),
            is_checking_update: RwSignal::new(false),
            device_state: RwSignal::new(None),
            pending_sync_notice: RwSignal::new(None),
            config_active_tab: RwSignal::new("llm".to_string()),
            missing_keys: RwSignal::new(Vec::new()),
            is_export_modal_open: RwSignal::new(false),
            export_running: RwSignal::new(false),
            export_progress: RwSignal::new(None),
            export_summary: RwSignal::new(None),
            export_error: RwSignal::new(None),
            is_search_open: RwSignal::new(false),
            is_command_palette_open: RwSignal::new(false),
            is_spotlight_mode: RwSignal::new(false),
            is_focus_mode: RwSignal::new(false),
            is_typewriter_mode: RwSignal::new(false),
            today_net_words: RwSignal::new(0),
            daily_goal: RwSignal::new(0),
            foreshadow_board: RwSignal::new(Vec::new()),
        }
    }

    /// 标记编辑器正文已变化。
    ///
    /// `edit_seq` 必须和 `dirty` **一起**更新：保存完成时靠序号判断
    /// 「保存期间是否又输入了内容」。只置 dirty 不增序号，会让保存误判为
    /// `Saved`，把保存期间新写的文字静默丢掉。
    pub fn mark_editor_dirty(&self) {
        self.edit_seq.update(|n| *n += 1);
        self.save_status.set(SaveStatus::Dirty);
        self.word_count
            .set(crate::bridge::tiptap::get_word_count());
    }

}
