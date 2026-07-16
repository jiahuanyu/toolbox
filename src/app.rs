use chrono::Local;
use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{
    Disableable, Icon, IconName, IndexPath, Selectable, Theme as ComponentTheme,
    ThemeMode as ComponentThemeMode,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    h_flex,
    input::{Input, InputEvent, InputState},
    select::{Select, SelectEvent, SelectState},
    v_flex,
};
use rfd::FileDialog;
use std::{path::PathBuf, process::Command};
use toolbox::{
    AppSettings, ConversionRequest, JobService, JobSnapshot, JobStatus, OcrLanguage, OcrMode,
    TOOL_REGISTRY, ThemeMode, ToolCategory, ascii_rows, base64_to_text, hex_to_text, load_settings,
    local_datetime_to_timestamp, local_datetime_value, locate_sidecar, parse_timestamp,
    save_settings, text_to_base64, text_to_hex, timestamp_summary, tool,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Route {
    Tools,
    Tasks,
    Settings,
    Tool(&'static str),
}

#[derive(Clone, Copy)]
struct Palette {
    background: Rgba,
    sidebar: Rgba,
    sidebar_hover: Rgba,
    sidebar_active: Rgba,
    sidebar_text: Rgba,
    sidebar_muted: Rgba,
    surface: Rgba,
    surface_alt: Rgba,
    border: Rgba,
    text: Rgba,
    muted: Rgba,
    primary: Rgba,
    primary_soft: Rgba,
    danger: Rgba,
    success: Rgba,
    document: Rgba,
    document_soft: Rgba,
    image: Rgba,
    image_soft: Rgba,
    developer: Rgba,
    developer_soft: Rgba,
    reference: Rgba,
    reference_soft: Rgba,
}

impl Palette {
    fn for_theme(theme: ThemeMode, window: &Window) -> Self {
        let is_dark = theme == ThemeMode::Dark
            || (theme == ThemeMode::System
                && matches!(
                    window.appearance(),
                    WindowAppearance::Dark | WindowAppearance::VibrantDark
                ));
        if is_dark {
            Self {
                background: rgb(0x0f1117),
                sidebar: rgb(0x151821),
                sidebar_hover: rgb(0x202431),
                sidebar_active: rgb(0x2a2646),
                sidebar_text: rgb(0xf7f7fb),
                sidebar_muted: rgb(0x8e96aa),
                surface: rgb(0x181b24),
                surface_alt: rgb(0x20242f),
                border: rgb(0x2c3140),
                text: rgb(0xf4f5f8),
                muted: rgb(0x969eb1),
                primary: rgb(0x9b8cff),
                primary_soft: rgb(0x2c2849),
                danger: rgb(0xfb7185),
                success: rgb(0x4ade9b),
                document: rgb(0x9b8cff),
                document_soft: rgb(0x2c2849),
                image: rgb(0xf472b6),
                image_soft: rgb(0x3b2438),
                developer: rgb(0x38bdf8),
                developer_soft: rgb(0x193747),
                reference: rgb(0xfbbf24),
                reference_soft: rgb(0x3b321d),
            }
        } else {
            Self {
                background: rgb(0xf5f6fa),
                sidebar: rgb(0xffffff),
                sidebar_hover: rgb(0xf5f5f9),
                sidebar_active: rgb(0xeeeaff),
                sidebar_text: rgb(0x242636),
                sidebar_muted: rgb(0x73798b),
                surface: rgb(0xffffff),
                surface_alt: rgb(0xf7f8fb),
                border: rgb(0xe7e9f0),
                text: rgb(0x171925),
                muted: rgb(0x6f7688),
                primary: rgb(0x6c5ce7),
                primary_soft: rgb(0xf0edff),
                danger: rgb(0xe54866),
                success: rgb(0x159b72),
                document: rgb(0x6c5ce7),
                document_soft: rgb(0xf0edff),
                image: rgb(0xdb3f8d),
                image_soft: rgb(0xffedf6),
                developer: rgb(0x0785bd),
                developer_soft: rgb(0xe9f7fd),
                reference: rgb(0xb77908),
                reference_soft: rgb(0xfff5d8),
            }
        }
    }
}

pub struct ToolboxApp {
    route: Route,
    open_tools: Vec<&'static str>,
    settings: AppSettings,
    jobs: Vec<JobSnapshot>,
    service: Option<JobService>,
    files: Vec<String>,
    overwrite: bool,
    embed_images: bool,
    loading: bool,
    notice: Option<String>,
    codec_mode_encode: bool,
    utility_output: String,
    utility_input: Entity<InputState>,
    password: Entity<InputState>,
    timestamp: Entity<InputState>,
    date_time: Entity<InputState>,
    ascii_search: Entity<InputState>,
    theme_select: Entity<SelectState<Vec<&'static str>>>,
    ocr_mode_select: Entity<SelectState<Vec<&'static str>>>,
    _subscriptions: Vec<Subscription>,
    _job_task: Option<Task<()>>,
}

impl ToolboxApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = load_settings();
        let component_theme = match settings.theme {
            ThemeMode::Light => ComponentThemeMode::Light,
            ThemeMode::Dark => ComponentThemeMode::Dark,
            ThemeMode::System => ComponentThemeMode::from(window.appearance()),
        };
        ComponentTheme::change(component_theme, Some(window), cx);
        let utility_input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line(true)
                .placeholder("在这里输入内容")
        });
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("PDF 密码（可选）")
                .masked(true)
        });
        let now = Local::now();
        let timestamp =
            cx.new(|cx| InputState::new(window, cx).default_value(now.timestamp().to_string()));
        let date_time =
            cx.new(|cx| InputState::new(window, cx).default_value(local_datetime_value(now)));
        let ascii_search =
            cx.new(|cx| InputState::new(window, cx).placeholder("搜索字符、数值或名称"));
        let theme_index = match settings.theme {
            ThemeMode::Light => 0,
            ThemeMode::Dark => 1,
            ThemeMode::System => 2,
        };
        let theme_select = cx.new(|cx| {
            SelectState::new(
                vec!["浅色", "暗夜", "跟随系统"],
                Some(IndexPath::default().row(theme_index)),
                window,
                cx,
            )
        });
        let ocr_mode_index = match settings.ocr_mode {
            OcrMode::Auto => 0,
            OcrMode::Always => 1,
            OcrMode::Never => 2,
        };
        let ocr_mode_select = cx.new(|cx| {
            SelectState::new(
                vec!["自动识别", "始终使用", "不使用"],
                Some(IndexPath::default().row(ocr_mode_index)),
                window,
                cx,
            )
        });

        let mut subscriptions = Vec::new();
        for input in [
            &utility_input,
            &password,
            &timestamp,
            &date_time,
            &ascii_search,
        ] {
            subscriptions.push(cx.subscribe(input, |this, entity, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    if entity.entity_id() == this.utility_input.entity_id() {
                        this.utility_output.clear();
                    }
                    cx.notify();
                }
            }));
        }
        subscriptions.push(cx.subscribe(
            &theme_select,
            |this, _, event: &SelectEvent<Vec<&'static str>>, cx| {
                let SelectEvent::Confirm(Some(value)) = event else {
                    return;
                };
                this.settings.theme = match *value {
                    "浅色" => ThemeMode::Light,
                    "暗夜" => ThemeMode::Dark,
                    _ => ThemeMode::System,
                };
                match this.settings.theme {
                    ThemeMode::Light => ComponentTheme::change(ComponentThemeMode::Light, None, cx),
                    ThemeMode::Dark => ComponentTheme::change(ComponentThemeMode::Dark, None, cx),
                    ThemeMode::System => ComponentTheme::sync_system_appearance(None, cx),
                }
                this.persist_settings();
                cx.notify();
            },
        ));
        subscriptions.push(cx.subscribe(
            &ocr_mode_select,
            |this, _, event: &SelectEvent<Vec<&'static str>>, cx| {
                let SelectEvent::Confirm(Some(value)) = event else {
                    return;
                };
                this.settings.ocr_mode = match *value {
                    "始终使用" => OcrMode::Always,
                    "不使用" => OcrMode::Never,
                    _ => OcrMode::Auto,
                };
                this.persist_settings();
                cx.notify();
            },
        ));
        subscriptions.push(cx.observe_window_appearance(window, |_, _, cx| cx.notify()));

        let (service, jobs, notice, task) = match JobService::load(locate_sidecar()) {
            Ok(service) => {
                let jobs = service.snapshots();
                let mut receiver = service.subscribe();
                let task = cx.spawn(async move |weak, cx| {
                    loop {
                        match receiver.recv().await {
                            Ok(job) => {
                                let Some(entity) = weak.upgrade() else {
                                    break;
                                };
                                let _ = entity.update(cx, |this, cx| {
                                    if let Some(current) =
                                        this.jobs.iter_mut().find(|item| item.id == job.id)
                                    {
                                        *current = job;
                                    } else {
                                        this.jobs.insert(0, job);
                                    }
                                    this.sort_jobs();
                                    cx.notify();
                                });
                            }
                            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                        }
                    }
                });
                (Some(service), jobs, None, Some(task))
            }
            Err(error) => (None, Vec::new(), Some(error), None),
        };

        Self {
            route: Route::Tools,
            open_tools: Vec::new(),
            settings,
            jobs,
            service,
            files: Vec::new(),
            overwrite: false,
            embed_images: true,
            loading: false,
            notice,
            codec_mode_encode: true,
            utility_output: String::new(),
            utility_input,
            password,
            timestamp,
            date_time,
            ascii_search,
            theme_select,
            ocr_mode_select,
            _subscriptions: subscriptions,
            _job_task: task,
        }
    }

    fn sort_jobs(&mut self) {
        self.jobs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        self.jobs.dedup_by(|a, b| a.id == b.id);
    }

    fn navigate_tool(&mut self, id: &'static str) {
        if !self.open_tools.contains(&id) {
            self.open_tools.push(id);
        }
        self.route = Route::Tool(id);
        self.notice = None;
    }

    fn current_tool(&self) -> Option<&'static str> {
        match self.route {
            Route::Tool(id) => Some(id),
            _ => None,
        }
    }

    fn close_tool(&mut self, id: &'static str) {
        self.open_tools.retain(|candidate| *candidate != id);
        if self.route == Route::Tool(id) {
            self.route = self
                .open_tools
                .last()
                .copied()
                .map(Route::Tool)
                .unwrap_or(Route::Tools);
        }
    }

    fn persist_settings(&mut self) {
        if let Err(error) = save_settings(&self.settings) {
            self.notice = Some(error);
        }
    }

    fn select_files(&mut self) {
        let Some(id) = self.current_tool() else {
            return;
        };
        let Some(manifest) = tool(id) else {
            return;
        };
        let mut dialog = FileDialog::new().set_title("选择输入文件");
        dialog = dialog.add_filter(manifest.badge, manifest.input_formats);
        if let Some(paths) = dialog.pick_files() {
            self.add_files(paths);
        }
    }

    fn select_output(&mut self) {
        let mut dialog = FileDialog::new().set_title("选择输出目录");
        if !self.settings.output_directory.is_empty() {
            dialog = dialog.set_directory(&self.settings.output_directory);
        }
        if let Some(path) = dialog.pick_folder() {
            self.settings.output_directory = path.to_string_lossy().into_owned();
            self.persist_settings();
        }
    }

    fn add_files<I>(&mut self, paths: I)
    where
        I: IntoIterator<Item = PathBuf>,
    {
        let Some(id) = self.current_tool() else {
            return;
        };
        let Some(manifest) = tool(id) else {
            return;
        };
        for path in paths {
            let accepted = path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| {
                    manifest
                        .input_formats
                        .iter()
                        .any(|extension| extension.eq_ignore_ascii_case(value))
                });
            if accepted {
                let value = path.to_string_lossy().into_owned();
                if !self.files.contains(&value) {
                    self.files.push(value);
                }
            }
        }
        self.notice = None;
    }

    fn enqueue(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.current_tool() else {
            return;
        };
        let Some(manifest) = tool(id) else {
            return;
        };
        if self.files.is_empty() {
            self.notice = Some("请先添加至少一个输入文件。".into());
            return;
        }
        if self.settings.output_directory.is_empty() {
            self.notice = Some("请选择输出目录。".into());
            return;
        }
        let Some(service) = self.service.clone() else {
            self.notice = Some("任务服务不可用。".into());
            return;
        };
        let password = self.password.read(cx).value().to_string();
        let request = ConversionRequest {
            input_paths: self.files.clone(),
            output_directory: self.settings.output_directory.clone(),
            overwrite: self.overwrite,
            ocr_mode: self.settings.ocr_mode,
            ocr_languages: self.settings.ocr_languages.clone(),
            password: (!password.is_empty()).then_some(password),
            embed_images: self.embed_images,
        };
        let extension = manifest.output_extension.unwrap_or_default();
        let receiver = service.enqueue(request, id, extension);
        self.loading = true;
        self.notice = None;
        cx.spawn(async move |weak, cx| {
            let result = receiver
                .await
                .unwrap_or_else(|_| Err("任务服务已停止。".into()));
            if let Some(entity) = weak.upgrade() {
                let _ = entity.update(cx, |this, cx| {
                    this.loading = false;
                    match result {
                        Ok(created) => {
                            this.jobs.extend(created);
                            this.sort_jobs();
                            this.files.clear();
                            this.route = Route::Tasks;
                        }
                        Err(error) => this.notice = Some(error),
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn cancel_job(&mut self, id: String, cx: &mut Context<Self>) {
        if let Some(service) = self.service.clone() {
            let receiver = service.cancel(id);
            self.await_unit(receiver, cx);
        }
    }

    fn retry_job(&mut self, id: String, cx: &mut Context<Self>) {
        if let Some(service) = self.service.clone() {
            let receiver = service.retry(id);
            self.await_unit(receiver, cx);
        }
    }

    fn clear_finished(&mut self, cx: &mut Context<Self>) {
        if let Some(service) = self.service.clone() {
            let receiver = service.clear_finished();
            self.jobs.retain(|job| !job.status.is_finished());
            self.await_unit(receiver, cx);
        }
    }

    fn await_unit(
        &mut self,
        receiver: tokio::sync::oneshot::Receiver<Result<(), String>>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |weak, cx| {
            let result = receiver
                .await
                .unwrap_or_else(|_| Err("任务服务已停止。".into()));
            if let (Err(error), Some(entity)) = (result, weak.upgrade()) {
                let _ = entity.update(cx, |this, cx| {
                    this.notice = Some(error);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn reveal_job(&mut self, id: &str) {
        let Some(service) = &self.service else {
            return;
        };
        match service.output_path(id) {
            Ok(path) if path.exists() => {
                if let Err(error) = reveal_in_file_manager(&path) {
                    self.notice = Some(error);
                }
            }
            Ok(_) => self.notice = Some("输出文件不存在，可能已被移动或删除。".into()),
            Err(error) => self.notice = Some(error),
        }
    }

    fn format_json(&mut self, compact: bool, cx: &mut Context<Self>) {
        let source = self.utility_input.read(cx).value().to_string();
        match serde_json::from_str::<serde_json::Value>(&source) {
            Ok(value) => {
                self.utility_output = if compact {
                    serde_json::to_string(&value)
                } else {
                    serde_json::to_string_pretty(&value)
                }
                .unwrap_or_default();
                self.notice = None;
            }
            Err(error) => {
                self.utility_output.clear();
                self.notice = Some(format!("JSON 格式有误：{error}"));
            }
        }
    }

    fn convert_timestamp(
        &mut self,
        from_timestamp: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if from_timestamp {
            let value = self.timestamp.read(cx).value().to_string();
            match parse_timestamp(&value) {
                Ok(date) => {
                    self.date_time.update(cx, |input, cx| {
                        input.set_value(local_datetime_value(date), window, cx)
                    });
                    self.notice = None;
                }
                Err(_) => self.notice = Some("请输入有效的 Unix 秒或毫秒时间戳。".into()),
            }
        } else {
            let value = self.date_time.read(cx).value().to_string();
            match local_datetime_to_timestamp(&value) {
                Ok((seconds, _)) => {
                    self.timestamp.update(cx, |input, cx| {
                        input.set_value(seconds.to_string(), window, cx)
                    });
                    self.notice = None;
                }
                Err(_) => self.notice = Some("请输入有效的日期和时间。".into()),
            }
        }
    }

    fn copy_text(&self, text: String, cx: &mut App) {
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn panel(&self, palette: Palette) -> Div {
        div()
            .bg(palette.surface)
            .border_1()
            .border_color(palette.border)
            .rounded_xl()
            .shadow_sm()
            .p_6()
    }

    fn heading(&self, title: &str, subtitle: &str, palette: Palette) -> Div {
        v_flex()
            .gap_1()
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(palette.text)
                    .child(title.to_string()),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(palette.muted)
                    .child(subtitle.to_string()),
            )
    }

    fn render_sidebar(&self, palette: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w(px(238.0))
            .h_full()
            .flex_shrink_0()
            .bg(palette.sidebar)
            .border_r_1()
            .border_color(palette.border)
            .p_3()
            .gap_2()
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .pt_4()
                    .pb_6()
                    .px_3()
                    .child(
                        div()
                            .size_10()
                            .rounded_xl()
                            .bg(palette.primary)
                            .text_color(rgb(0xffffff))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(Icon::new(IconName::Asterisk).text_color(rgb(0xffffff))),
                    )
                    .child(
                        v_flex()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.sidebar_text)
                                    .child("Toolbox"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(palette.sidebar_muted)
                                    .child("LOCAL WORKSPACE"),
                            ),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.sidebar_muted)
                    .px_3()
                    .pb_1()
                    .child("工作空间"),
            )
            .child(
                h_flex()
                    .id("nav-tools")
                    .h(px(44.0))
                    .px_3()
                    .gap_3()
                    .items_center()
                    .rounded_lg()
                    .cursor_pointer()
                    .text_color(if matches!(self.route, Route::Tools | Route::Tool(_)) {
                        palette.sidebar_text
                    } else {
                        palette.sidebar_muted
                    })
                    .when(
                        matches!(self.route, Route::Tools | Route::Tool(_)),
                        |this| this.bg(palette.sidebar_active),
                    )
                    .hover(|style| style.bg(palette.sidebar_hover))
                    .child(Icon::new(IconName::LayoutDashboard))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("全部工具"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.route = Route::Tools;
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(palette.sidebar_muted)
                    .px_3()
                    .pt_5()
                    .pb_1()
                    .child("管理"),
            )
            .child(
                h_flex()
                    .id("nav-tasks")
                    .h(px(44.0))
                    .px_3()
                    .gap_3()
                    .items_center()
                    .rounded_lg()
                    .cursor_pointer()
                    .text_color(if self.route == Route::Tasks {
                        palette.sidebar_text
                    } else {
                        palette.sidebar_muted
                    })
                    .when(self.route == Route::Tasks, |this| {
                        this.bg(palette.sidebar_active)
                    })
                    .hover(|style| style.bg(palette.sidebar_hover))
                    .child(Icon::new(IconName::Inbox))
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("任务中心"),
                    )
                    .when(!self.jobs.is_empty(), |this| {
                        this.child(
                            div()
                                .min_w(px(24.0))
                                .h(px(20.0))
                                .px_2()
                                .rounded_full()
                                .bg(palette.primary)
                                .text_xs()
                                .text_color(rgb(0xffffff))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(self.jobs.len().to_string()),
                        )
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.route = Route::Tasks;
                        cx.notify();
                    })),
            )
            .child(
                h_flex()
                    .id("nav-settings")
                    .h(px(44.0))
                    .px_3()
                    .gap_3()
                    .items_center()
                    .rounded_lg()
                    .cursor_pointer()
                    .text_color(if self.route == Route::Settings {
                        palette.sidebar_text
                    } else {
                        palette.sidebar_muted
                    })
                    .when(self.route == Route::Settings, |this| {
                        this.bg(palette.sidebar_active)
                    })
                    .hover(|style| style.bg(palette.sidebar_hover))
                    .child(Icon::new(IconName::Settings))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("设置"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.route = Route::Settings;
                        cx.notify();
                    })),
            )
            .child(div().flex_1())
            .child(
                v_flex()
                    .mx_1()
                    .mb_1()
                    .p_4()
                    .rounded_xl()
                    .bg(palette.sidebar_hover)
                    .border_1()
                    .border_color(palette.sidebar_active)
                    .child(
                        h_flex()
                            .gap_2()
                            .text_color(palette.success)
                            .child(Icon::new(IconName::CircleCheck))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("本地安全处理"),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .mt_2()
                            .text_color(palette.sidebar_muted)
                            .child("文件不会上传，数据只留在你的设备中。"),
                    ),
            )
    }

    fn render_tabs(&self, palette: Palette, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .h(px(44.0))
            .px_8()
            .gap_2()
            .items_center()
            .bg(palette.background)
            .border_b_1()
            .border_color(palette.border)
            .child(
                Button::new("tab-home")
                    .icon(IconName::LayoutDashboard)
                    .tooltip("工具首页")
                    .ghost()
                    .selected(self.route == Route::Tools)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.route = Route::Tools;
                        cx.notify();
                    })),
            )
            .children(self.open_tools.iter().copied().map(|id| {
                let name = tool(id).map(|tool| tool.name).unwrap_or(id);
                h_flex()
                    .items_center()
                    .child(
                        Button::new(SharedString::from(format!("tab-{id}")))
                            .label(name)
                            .ghost()
                            .selected(self.route == Route::Tool(id))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.route = Route::Tool(id);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new(SharedString::from(format!("close-{id}")))
                            .icon(IconName::Close)
                            .tooltip("关闭标签")
                            .ghost()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.close_tool(id);
                                cx.notify();
                            })),
                    )
            }))
    }

    fn render_tools(&self, palette: Palette, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .gap_5()
            .child(
                h_flex()
                    .mt_2()
                    .items_end()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.text)
                                    .child("全部工具"),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(palette.muted)
                                    .child("选择一个工具，立即开始处理"),
                            ),
                    )
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_xs()
                            .text_color(palette.muted)
                            .child("无需联网 · 即开即用"),
                    ),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(3)
                    .gap_5()
                    .children(TOOL_REGISTRY.iter().map(|tool| {
                        let (icon, accent, accent_soft) = tool_visual(tool, palette);
                        self.panel(palette)
                            .id(SharedString::from(format!("tool-card-{}", tool.id)))
                            .h(px(190.0))
                            .p_0()
                            .overflow_hidden()
                            .cursor_pointer()
                            .hover(move |style| style.border_color(accent).shadow_md())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.navigate_tool(tool.id);
                                cx.notify();
                            }))
                            .child(
                                v_flex()
                                    .p_5()
                                    .h_full()
                                    .child(
                                        h_flex().items_center().child(
                                            div()
                                                .size_11()
                                                .rounded_xl()
                                                .bg(accent_soft)
                                                .text_color(accent)
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(Icon::new(icon).text_color(accent)),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .mt_4()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .child(tool.name),
                                    )
                                    .child(
                                        div()
                                            .mt_1()
                                            .text_sm()
                                            .line_height(relative(1.35))
                                            .text_color(palette.muted)
                                            .max_h(px(38.0))
                                            .overflow_hidden()
                                            .child(tool.description),
                                    )
                                    .child(
                                        div()
                                            .mt_3()
                                            .px_2()
                                            .py(px(3.0))
                                            .rounded_full()
                                            .bg(accent_soft)
                                            .text_xs()
                                            .text_color(accent)
                                            .w(px(82.0))
                                            .text_center()
                                            .child(tool.badge),
                                    ),
                            )
                    })),
            )
            .into_any_element()
    }

    fn render_converter(
        &self,
        id: &'static str,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let manifest = tool(id).unwrap();
        let is_image = id == "image-to-text";
        let is_markdown = id == "pdf-to-markdown";
        let language_zh_entity = cx.entity().downgrade();
        let language_en_entity = cx.entity().downgrade();
        let overwrite_entity = cx.entity().downgrade();
        let embed_images_entity = cx.entity().downgrade();
        v_flex()
            .gap_5()
            .child(self.heading(manifest.name, manifest.description, palette))
            .child(
                h_flex()
                    .gap_5()
                    .items_start()
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_4()
                            .child(
                                self.panel(palette)
                                    .id("drop-zone")
                                    .h(px(240.0))
                                    .bg(palette.surface_alt)
                                    .border_color(palette.border)
                                    .drag_over::<ExternalPaths>(move |style, _, _, _| {
                                        style.border_color(palette.primary).bg(palette.primary_soft)
                                    })
                                    .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                                        this.add_files(paths.paths().to_vec());
                                        cx.notify();
                                    }))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap_4()
                                    .cursor_pointer()
                                    .hover(|style| {
                                        style.border_color(palette.primary).bg(palette.primary_soft)
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.select_files();
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .size(px(56.0))
                                            .rounded_xl()
                                            .bg(palette.primary_soft)
                                            .text_color(palette.primary)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                Icon::new(IconName::ArrowUp)
                                                    .text_color(palette.primary),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .child(if is_image {
                                                "拖入图片文件"
                                            } else {
                                                "拖入 PDF 文件"
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(palette.muted)
                                            .child("或点击选择文件，可一次添加多个"),
                                    )
                                    .child(
                                        div()
                                            .px_3()
                                            .py_1()
                                            .rounded_full()
                                            .bg(palette.surface)
                                            .border_1()
                                            .border_color(palette.border)
                                            .text_xs()
                                            .text_color(palette.muted)
                                            .child(if is_image {
                                                "PNG · JPG · WEBP · TIFF"
                                            } else {
                                                "PDF · 支持扫描件 OCR"
                                            }),
                                    ),
                            )
                            .when(!self.files.is_empty(), |this| {
                                this.child(
                                    self.panel(palette)
                                        .child(
                                            h_flex()
                                                .child(
                                                    div()
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(palette.text)
                                                        .child(format!(
                                                            "待转换文件  {}",
                                                            self.files.len()
                                                        )),
                                                )
                                                .child(div().flex_1())
                                                .child(
                                                    Button::new("clear-files")
                                                        .label("清空")
                                                        .ghost()
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.files.clear();
                                                            cx.notify();
                                                        })),
                                                ),
                                        )
                                        .children(self.files.iter().enumerate().map(
                                            |(index, path)| {
                                                let path_to_remove = path.clone();
                                                h_flex()
                                                    .mt_2()
                                                    .p_2()
                                                    .rounded_md()
                                                    .bg(palette.surface_alt)
                                                    .items_center()
                                                    .gap_3()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .text_color(palette.text)
                                                            .flex_1()
                                                            .overflow_hidden()
                                                            .child(file_name(path)),
                                                    )
                                                    .child(
                                                        Button::new(SharedString::from(format!(
                                                            "remove-file-{index}"
                                                        )))
                                                        .icon(IconName::Close)
                                                        .tooltip("移除文件")
                                                        .ghost()
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.files.retain(|candidate| {
                                                                    candidate != &path_to_remove
                                                                });
                                                                cx.notify();
                                                            },
                                                        )),
                                                    )
                                            },
                                        )),
                                )
                            }),
                    )
                    .child(
                        self.panel(palette)
                            .w(px(360.0))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.text)
                                    .child("转换选项"),
                            )
                            .child(
                                v_flex()
                                    .gap_3()
                                    .mt_4()
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(option_label("输出目录", palette))
                                            .child(
                                                Button::new("choose-output")
                                                    .icon(IconName::FolderOpen)
                                                    .label(
                                                        if self
                                                            .settings
                                                            .output_directory
                                                            .is_empty()
                                                        {
                                                            "选择输出目录".to_string()
                                                        } else {
                                                            self.settings.output_directory.clone()
                                                        },
                                                    )
                                                    .on_click(cx.listener(
                                                        |this, _, _, cx| {
                                                            this.select_output();
                                                            cx.notify();
                                                        },
                                                    )),
                                            ),
                                    )
                                    .when(!is_image, |this| {
                                        this.child(
                                            v_flex()
                                                .gap_2()
                                                .child(option_label("OCR 模式", palette))
                                                .child(
                                                    div()
                                                        .w_full()
                                                        .h(px(32.0))
                                                        .child(Select::new(
                                                            &self.ocr_mode_select,
                                                        )),
                                                ),
                                        )
                                    })
                                    .child(
                                        v_flex()
                                            .gap_2()
                                            .child(option_label("识别语言", palette))
                                            .child(
                                                h_flex()
                                                    .gap_6()
                                                    .child(
                                                        Checkbox::new("language-zh")
                                                            .label("简体中文")
                                                            .checked(
                                                                self.settings
                                                                    .ocr_languages
                                                                    .contains(
                                                                        &OcrLanguage::SimplifiedChinese,
                                                                    ),
                                                            )
                                                            .on_click(move |_, _, app| {
                                                                let _ = language_zh_entity.update(
                                                                    app,
                                                                    |this, cx| {
                                                                        toggle_language(
                                                                            &mut this
                                                                                .settings
                                                                                .ocr_languages,
                                                                            OcrLanguage::SimplifiedChinese,
                                                                        );
                                                                        this.persist_settings();
                                                                        cx.notify();
                                                                    },
                                                                );
                                                            }),
                                                    )
                                                    .child(
                                                        Checkbox::new("language-en")
                                                            .label("英文")
                                                            .checked(
                                                                self.settings
                                                                    .ocr_languages
                                                                    .contains(
                                                                        &OcrLanguage::English,
                                                                    ),
                                                            )
                                                            .on_click(move |_, _, app| {
                                                                let _ = language_en_entity.update(
                                                                    app,
                                                                    |this, cx| {
                                                                        toggle_language(
                                                                            &mut this
                                                                                .settings
                                                                                .ocr_languages,
                                                                            OcrLanguage::English,
                                                                        );
                                                                        this.persist_settings();
                                                                        cx.notify();
                                                                    },
                                                                );
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .when(!is_image, |this| {
                                        this.child(
                                            v_flex()
                                                .gap_2()
                                                .child(option_label("PDF 密码", palette))
                                                .child(Input::new(&self.password)),
                                        )
                                        .child(
                                            Checkbox::new("overwrite")
                                                .label("允许覆盖同名文件")
                                                .checked(self.overwrite)
                                                .on_click(move |checked, _, app| {
                                                    let _ = overwrite_entity.update(
                                                        app,
                                                        |this, cx| {
                                                            this.overwrite = *checked;
                                                            cx.notify();
                                                        },
                                                    );
                                                }),
                                        )
                                    })
                                    .when(is_markdown, |this| {
                                        this.child(
                                            Checkbox::new("embed-images")
                                                .label("内嵌 Markdown 图片")
                                                .checked(self.embed_images)
                                                .on_click(move |checked, _, app| {
                                                    let _ = embed_images_entity.update(
                                                        app,
                                                        |this, cx| {
                                                            this.embed_images = *checked;
                                                            cx.notify();
                                                        },
                                                    );
                                                }),
                                        )
                                    })
                                    .child(
                                        Button::new("enqueue")
                                            .label(if self.loading {
                                                "正在加入队列…"
                                            } else {
                                                "开始转换"
                                            })
                                            .primary()
                                            .loading(self.loading)
                                            .disabled(self.loading)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.enqueue(cx);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(palette.muted)
                                            .child("任务将串行处理，所有文件只在本机读取。"),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn render_utility(
        &self,
        id: &'static str,
        palette: Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let manifest = tool(id).unwrap();
        if id == "timestamp-converter" {
            return self.render_timestamp(palette, cx);
        }
        if id == "ascii-table" {
            return self.render_ascii(palette, cx);
        }
        let source = self.utility_input.read(cx).value().to_string();
        let (result, error) = match id {
            "text-to-hex" => (text_to_hex(&source), None),
            "hex-to-text" => match hex_to_text(&source) {
                Ok(value) => (value, None),
                Err(_) => (String::new(), Some("请输入有效的十六进制字节。")),
            },
            "base64-codec" if self.codec_mode_encode => (text_to_base64(&source), None),
            "base64-codec" => match base64_to_text(&source) {
                Ok(value) => (value, None),
                Err(_) => (String::new(), Some("请输入有效的 Base64 内容。")),
            },
            "json-formatter" => (self.utility_output.clone(), None),
            _ => (String::new(), None),
        };
        v_flex()
            .gap_5()
            .child(self.heading(manifest.name, manifest.description, palette))
            .when(id == "base64-codec", |this| {
                this.child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("base64-encode")
                                .label("编码")
                                .selected(self.codec_mode_encode)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.codec_mode_encode = true;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("base64-decode")
                                .label("解码")
                                .selected(!self.codec_mode_encode)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.codec_mode_encode = false;
                                    cx.notify();
                                })),
                        ),
                )
            })
            .when(id == "json-formatter", |this| {
                this.child(
                    h_flex()
                        .gap_2()
                        .child(
                            Button::new("json-format")
                                .label("格式化")
                                .primary()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.format_json(false, cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("json-minify")
                                .label("压缩")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.format_json(true, cx);
                                    cx.notify();
                                })),
                        ),
                )
            })
            .child(
                h_flex()
                    .gap_4()
                    .child(
                        self.panel(palette)
                            .flex_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(palette.text)
                                    .mb_3()
                                    .child("输入"),
                            )
                            .child(Input::new(&self.utility_input).h(px(320.0))),
                    )
                    .child(
                        self.panel(palette)
                            .flex_1()
                            .child(
                                h_flex()
                                    .mb_3()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .child("结果"),
                                    )
                                    .child(div().flex_1())
                                    .child(
                                        Button::new("copy-result")
                                            .icon(IconName::Copy)
                                            .label("复制结果")
                                            .disabled(result.is_empty())
                                            .on_click({
                                                let result = result.clone();
                                                cx.listener(move |this, _, _, app| {
                                                    this.copy_text(result.clone(), app);
                                                })
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("utility-output")
                                    .h(px(320.0))
                                    .overflow_y_scroll()
                                    .p_3()
                                    .rounded_md()
                                    .bg(palette.surface_alt)
                                    .text_color(palette.text)
                                    .font_family("monospace")
                                    .child(result),
                            )
                            .when_some(error, |this, error| {
                                this.child(
                                    div()
                                        .mt_2()
                                        .text_sm()
                                        .text_color(palette.danger)
                                        .child(error),
                                )
                            }),
                    ),
            )
            .into_any_element()
    }

    fn render_timestamp(&self, palette: Palette, cx: &mut Context<Self>) -> AnyElement {
        let value = self.timestamp.read(cx).value().to_string();
        let summary = timestamp_summary(&value).ok();
        v_flex()
            .gap_5()
            .child(self.heading(
                "时间戳转换",
                "Unix 秒/毫秒时间戳与本地日期时间互转",
                palette,
            ))
            .child(
                self.panel(palette).child(
                    h_flex()
                        .gap_3()
                        .child(
                            v_flex()
                                .flex_1()
                                .gap_2()
                                .child("Unix 时间戳")
                                .child(Input::new(&self.timestamp))
                                .child(
                                    Button::new("timestamp-to-date")
                                        .label("转换为日期")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.convert_timestamp(true, window, cx);
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(div().text_2xl().text_color(palette.primary).child("⇄"))
                        .child(
                            v_flex()
                                .flex_1()
                                .gap_2()
                                .child("本地日期时间")
                                .child(Input::new(&self.date_time))
                                .child(
                                    Button::new("date-to-timestamp")
                                        .label("转换为时间戳")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.convert_timestamp(false, window, cx);
                                            cx.notify();
                                        })),
                                ),
                        ),
                ),
            )
            .when_some(summary, |this, values| {
                this.child(
                    div().grid().grid_cols(2).gap_3().children(
                        [
                            ("秒", values.0.to_string()),
                            ("毫秒", values.1.to_string()),
                            ("本地时间", values.2),
                            ("UTC / ISO 8601", values.3),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (label, value))| {
                            self.panel(palette)
                                .child(div().text_sm().text_color(palette.muted).child(label))
                                .child(
                                    h_flex()
                                        .mt_2()
                                        .child(
                                            div()
                                                .flex_1()
                                                .text_color(palette.text)
                                                .child(value.clone()),
                                        )
                                        .child(
                                            Button::new(SharedString::from(format!(
                                                "copy-time-{index}"
                                            )))
                                            .label("复制")
                                            .ghost()
                                            .on_click({
                                                let value = value.clone();
                                                cx.listener(move |this, _, _, app| {
                                                    this.copy_text(value.clone(), app)
                                                })
                                            }),
                                        ),
                                )
                        }),
                    ),
                )
            })
            .into_any_element()
    }

    fn render_ascii(&self, palette: Palette, cx: &mut Context<Self>) -> AnyElement {
        let query = self.ascii_search.read(cx).value().to_string();
        let rows = ascii_rows(&query);
        let row_count = rows.len();
        v_flex()
            .gap_5()
            .child(self.heading(
                "ASCII 表查询",
                "按字符、十进制、十六进制或名称查询 ASCII 码",
                palette,
            ))
            .child(
                h_flex()
                    .gap_3()
                    .child(Input::new(&self.ascii_search).flex_1())
                    .child(
                        div()
                            .text_color(palette.muted)
                            .child(format!("{row_count} / 128")),
                    ),
            )
            .child(
                self.panel(palette)
                    .p_0()
                    .overflow_hidden()
                    .child(ascii_header(palette))
                    .child(
                        uniform_list(
                            "ascii-rows",
                            row_count,
                            cx.processor(move |_, range: std::ops::Range<usize>, _, _| {
                                range
                                    .map(|index| ascii_row(rows[index].clone(), palette))
                                    .collect()
                            }),
                        )
                        .h(px(470.0))
                        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::FitList),
                    ),
            )
            .into_any_element()
    }

    fn render_tasks(&self, palette: Palette, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .gap_5()
            .child(
                h_flex()
                    .child(self.heading(
                        "任务中心",
                        "查看转换进度、失败原因和最近的输出。",
                        palette,
                    ))
                    .child(div().flex_1())
                    .when(
                        self.jobs.iter().any(|job| job.status.is_finished()),
                        |this| {
                            this.child(Button::new("clear-finished").label("清除已完成").on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.clear_finished(cx);
                                    cx.notify();
                                }),
                            ))
                        },
                    ),
            )
            .when(self.jobs.is_empty(), |this| {
                this.child(
                    self.panel(palette)
                        .h(px(240.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .text_color(palette.text)
                                .child("暂无任务"),
                        )
                        .child(
                            div()
                                .text_color(palette.muted)
                                .child("从任意转换工具发起任务后，它会出现在这里。"),
                        ),
                )
            })
            .children(self.jobs.iter().map(|job| {
                let id_cancel = job.id.clone();
                let id_retry = job.id.clone();
                let id_reveal = job.id.clone();
                self.panel(palette).mb_3().child(
                    h_flex()
                        .items_start()
                        .gap_4()
                        .child(
                            div()
                                .size_11()
                                .rounded_lg()
                                .bg(palette.primary_soft)
                                .text_color(palette.primary)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child("DOC"),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .gap_2()
                                .child(
                                    h_flex()
                                        .child(
                                            div()
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(palette.text)
                                                .child(file_name(&job.input_path)),
                                        )
                                        .child(div().flex_1())
                                        .child(
                                            div()
                                                .text_sm()
                                                .text_color(status_color(job.status, palette))
                                                .child(status_label(job.status)),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(palette.muted)
                                        .child(format!("来源  {}", job.input_path)),
                                )
                                .when_some(job.output_path.clone(), |this, output| {
                                    this.child(
                                        div()
                                            .text_xs()
                                            .text_color(palette.muted)
                                            .child(format!("输出  {output}")),
                                    )
                                })
                                .when_some(job.error.clone(), |this, error| {
                                    this.child(
                                        div()
                                            .text_sm()
                                            .text_color(palette.danger)
                                            .child(error.message),
                                    )
                                })
                                .when(!job.status.is_finished(), |this| {
                                    this.child(
                                        h_flex()
                                            .gap_3()
                                            .items_center()
                                            .child(
                                                div()
                                                    .h(px(6.0))
                                                    .flex_1()
                                                    .rounded_full()
                                                    .bg(palette.surface_alt)
                                                    .child(
                                                        div()
                                                            .h_full()
                                                            .w(relative(
                                                                job.progress as f32 / 100.0,
                                                            ))
                                                            .rounded_full()
                                                            .bg(palette.primary),
                                                    ),
                                            )
                                            .child(format!("{:.0}%", job.progress)),
                                    )
                                }),
                        )
                        .when(!job.status.is_finished(), |this| {
                            this.child(
                                Button::new(SharedString::from(format!("cancel-{}", job.id)))
                                    .label("取消")
                                    .danger()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.cancel_job(id_cancel.clone(), cx);
                                    })),
                            )
                        })
                        .when(
                            matches!(job.status, JobStatus::Failed | JobStatus::Cancelled),
                            |this| {
                                this.child(
                                    Button::new(SharedString::from(format!("retry-{}", job.id)))
                                        .label("重试")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.retry_job(id_retry.clone(), cx);
                                        })),
                                )
                            },
                        )
                        .when(job.status == JobStatus::Completed, |this| {
                            this.child(
                                Button::new(SharedString::from(format!("reveal-{}", job.id)))
                                    .icon(IconName::FolderOpen)
                                    .tooltip("在文件管理器中定位")
                                    .ghost()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.reveal_job(&id_reveal);
                                        cx.notify();
                                    })),
                            )
                        }),
                )
            }))
            .into_any_element()
    }

    fn render_settings(&self, palette: Palette, cx: &mut Context<Self>) -> AnyElement {
        let open_after_entity = cx.entity().downgrade();
        let chinese_entity = cx.entity().downgrade();
        let english_entity = cx.entity().downgrade();
        v_flex()
            .gap_5()
            .child(self.heading(
                "设置",
                "调整所有文档工具共用的默认行为。",
                palette,
            ))
            .child(
                self.panel(palette)
                    .child(setting_title("通用", palette))
                    .child(
                        setting_row(
                            "外观模式",
                            "选择浅色、暗夜或跟随系统",
                            div()
                                .w(px(180.0))
                                .h(px(32.0))
                                .child(Select::new(&self.theme_select)),
                            palette,
                        ),
                    )
                    .child(
                        setting_row(
                            "默认输出目录",
                            "新任务默认保存到这里",
                            Button::new("setting-output")
                                .icon(IconName::FolderOpen)
                                .label(if self.settings.output_directory.is_empty() {
                                    "选择目录".into()
                                } else {
                                    self.settings.output_directory.clone()
                                })
                                .max_w(px(360.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.select_output();
                                    cx.notify();
                                })),
                            palette,
                        ),
                    )
                    .child(
                        setting_row(
                            "转换完成后打开文件",
                            "任务成功后自动打开输出文件",
                            Checkbox::new("setting-open-after")
                                .label("自动打开")
                                .checked(self.settings.open_after_complete)
                                .on_click(move |checked, _, app| {
                                    let _ = open_after_entity.update(app, |this, cx| {
                                        this.settings.open_after_complete = *checked;
                                        this.persist_settings();
                                        cx.notify();
                                    });
                                }),
                            palette,
                        ),
                    ),
            )
            .child(
                self.panel(palette)
                    .child(setting_title("OCR", palette))
                    .child(
                        setting_row(
                            "默认 OCR 模式",
                            "自动、始终或不使用 OCR",
                            div()
                                .w(px(180.0))
                                .h(px(32.0))
                                .child(Select::new(&self.ocr_mode_select)),
                            palette,
                        ),
                    )
                    .child(
                        h_flex()
                            .py_4()
                            .items_center()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .child("默认识别语言")
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(palette.muted)
                                            .child("至少保留一种语言"),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_6()
                                    .child(
                                        Checkbox::new("setting-zh")
                                    .label("简体中文")
                                            .checked(
                                        self.settings
                                            .ocr_languages
                                            .contains(&OcrLanguage::SimplifiedChinese),
                                            )
                                            .on_click(move |_, _, app| {
                                                let _ = chinese_entity.update(app, |this, cx| {
                                                    toggle_language(
                                                        &mut this.settings.ocr_languages,
                                                        OcrLanguage::SimplifiedChinese,
                                                    );
                                                    this.persist_settings();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(
                                        Checkbox::new("setting-en")
                                            .label("英文")
                                            .checked(
                                                self.settings
                                                    .ocr_languages
                                                    .contains(&OcrLanguage::English),
                                            )
                                            .on_click(move |_, _, app| {
                                                let _ = english_entity.update(app, |this, cx| {
                                                    toggle_language(
                                                        &mut this.settings.ocr_languages,
                                                        OcrLanguage::English,
                                                    );
                                                    this.persist_settings();
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(
                self.panel(palette)
                    .child(setting_title("隐私", palette))
                    .child(
                        h_flex()
                            .gap_3()
                            .p_4()
                            .rounded_lg()
                            .bg(palette.surface_alt)
                            .text_color(palette.success)
                            .child(Icon::new(IconName::CircleCheck))
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(palette.muted)
                                    .child("Toolbox 不上传文件、不记录文档内容，也不包含遥测。任务路径和设置仅保存在本机。"),
                            ),
                    ),
            )
            .into_any_element()
    }
}

impl Render for ToolboxApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::for_theme(self.settings.theme, window);
        {
            let primary: Hsla = palette.primary.into();
            let component_theme = ComponentTheme::global_mut(cx);
            component_theme.primary = primary;
            component_theme.primary_hover = primary.opacity(0.9);
            component_theme.primary_active = primary.opacity(0.82);
            component_theme.primary_foreground = rgb(0xffffff).into();
            component_theme.ring = primary;
            component_theme.radius = px(8.0);
            component_theme.radius_lg = px(12.0);
            component_theme.shadow = true;
        }
        let page = match self.route {
            Route::Tools => self.render_tools(palette, cx),
            Route::Tasks => self.render_tasks(palette, cx),
            Route::Settings => self.render_settings(palette, cx),
            Route::Tool(id @ ("pdf-to-word" | "pdf-to-markdown" | "image-to-text")) => {
                self.render_converter(id, palette, cx)
            }
            Route::Tool(id) => self.render_utility(id, palette, cx),
        };

        h_flex()
            .id("toolbox-root")
            .key_context("Toolbox")
            .size_full()
            .bg(palette.background)
            .text_color(palette.text)
            .child(self.render_sidebar(palette, cx))
            .child(
                v_flex()
                    .relative()
                    .h_full()
                    .flex_1()
                    .overflow_hidden()
                    .when(
                        matches!(self.route, Route::Tools | Route::Tool(_))
                            && !self.open_tools.is_empty(),
                        |this| this.child(self.render_tabs(palette, cx)),
                    )
                    .child(
                        v_flex()
                            .id("page-scroll")
                            .relative()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_8()
                            .pb_8()
                            .child(div().w_full().max_w(px(1120.0)).mx_auto().child(page))
                            .when_some(self.notice.clone(), |this, notice| {
                                this.child(
                                    h_flex()
                                        .absolute()
                                        .bottom(px(20.0))
                                        .right(px(24.0))
                                        .max_w(px(560.0))
                                        .p_3()
                                        .rounded_lg()
                                        .bg(palette.surface)
                                        .border_1()
                                        .border_color(palette.danger)
                                        .text_color(palette.danger)
                                        .child(notice)
                                        .child(
                                            Button::new("dismiss-notice")
                                                .icon(IconName::Close)
                                                .tooltip("关闭提示")
                                                .ghost()
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.notice = None;
                                                    cx.notify();
                                                })),
                                        ),
                                )
                            }),
                    ),
            )
    }
}

fn tool_visual(tool: &toolbox::ToolManifest, palette: Palette) -> (IconName, Rgba, Rgba) {
    let icon = match tool.id {
        "pdf-to-word" => IconName::File,
        "pdf-to-markdown" => IconName::ALargeSmall,
        "image-to-text" => IconName::GalleryVerticalEnd,
        "hex-to-text" => IconName::CaseSensitive,
        "text-to-hex" => IconName::SquareTerminal,
        "json-formatter" => IconName::Frame,
        "timestamp-converter" => IconName::Calendar,
        "ascii-table" => IconName::BookOpen,
        "base64-codec" => IconName::Replace,
        _ => IconName::Asterisk,
    };
    let (accent, soft) = match tool.category {
        ToolCategory::Document => (palette.document, palette.document_soft),
        ToolCategory::Image => (palette.image, palette.image_soft),
        ToolCategory::Developer => (palette.developer, palette.developer_soft),
        ToolCategory::Reference => (palette.reference, palette.reference_soft),
    };
    (icon, accent, soft)
}

fn toggle_language(languages: &mut Vec<OcrLanguage>, language: OcrLanguage) {
    if languages.contains(&language) {
        if languages.len() > 1 {
            languages.retain(|candidate| *candidate != language);
        }
    } else {
        languages.push(language);
    }
}

fn file_name(path: &str) -> String {
    PathBuf::from(path)
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string())
}

fn status_label(status: JobStatus) -> &'static str {
    match status {
        JobStatus::Queued => "等待中",
        JobStatus::Analyzing => "正在分析",
        JobStatus::Converting => "正在转换",
        JobStatus::Ocr => "正在识别文字",
        JobStatus::Writing => "正在写入",
        JobStatus::Completed => "已完成",
        JobStatus::Failed => "失败",
        JobStatus::Cancelled => "已取消",
    }
}

fn status_color(status: JobStatus, palette: Palette) -> Rgba {
    match status {
        JobStatus::Completed => palette.success,
        JobStatus::Failed | JobStatus::Cancelled => palette.danger,
        _ => palette.primary,
    }
}

fn setting_title(title: &'static str, palette: Palette) -> Div {
    div()
        .pb_3()
        .mb_1()
        .border_b_1()
        .border_color(palette.border)
        .text_lg()
        .font_weight(FontWeight::BOLD)
        .text_color(palette.text)
        .child(title)
}

fn option_label(label: &'static str, palette: Palette) -> Div {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.muted)
        .child(label)
}

fn setting_row(
    title: &'static str,
    description: &'static str,
    control: impl IntoElement,
    palette: Palette,
) -> Div {
    h_flex()
        .py_4()
        .items_center()
        .child(
            v_flex()
                .flex_1()
                .child(title)
                .child(div().text_sm().text_color(palette.muted).child(description)),
        )
        .child(control)
}

fn ascii_header(palette: Palette) -> Div {
    h_flex()
        .h(px(44.0))
        .bg(palette.surface_alt)
        .border_b_1()
        .border_color(palette.border)
        .children(
            ["字符", "名称", "十进制", "十六进制", "八进制", "二进制"]
                .into_iter()
                .map(|label| {
                    div()
                        .w(relative(1.0 / 6.0))
                        .px_3()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(label)
                }),
        )
}

fn ascii_row(
    row: (u8, String, String, String, String, String),
    palette: Palette,
) -> impl IntoElement {
    let code = row.0;
    h_flex()
        .id(SharedString::from(format!("ascii-row-{code}")))
        .w_full()
        .h(px(44.0))
        .border_b_1()
        .border_color(palette.border)
        .children(
            [
                row.1,
                if row.2.is_empty() {
                    "—".into()
                } else {
                    row.2
                },
                row.0.to_string(),
                format!("0x{}", row.3),
                row.4,
                row.5,
            ]
            .into_iter()
            .map(|value| {
                div()
                    .w(relative(1.0 / 6.0))
                    .h_full()
                    .px_3()
                    .flex()
                    .items_center()
                    .text_sm()
                    .text_color(palette.text)
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .child(value)
            }),
        )
}

fn reveal_in_file_manager(path: &std::path::Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg("/select,")
            .arg(path)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        let directory = path.parent().unwrap_or(path);
        Command::new("xdg-open")
            .arg(directory)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}
