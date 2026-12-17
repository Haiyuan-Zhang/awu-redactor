use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use eframe::egui::{self, Color32, RichText};
use redactor_runtime::{load_settings, run_batch, BatchReport, FileStatus, RunSettings};

const ACCENT: Color32 = Color32::from_rgb(15, 138, 134);
const MUTED: Color32 = Color32::from_rgb(107, 107, 107);
const OK_GREEN: Color32 = Color32::from_rgb(46, 125, 50);
const WARN_AMBER: Color32 = Color32::from_rgb(176, 125, 22);
const INCOMPLETE_ORANGE: Color32 = Color32::from_rgb(200, 96, 20);
const ERROR_RED: Color32 = Color32::from_rgb(190, 45, 45);

enum RunState {
    Idle,
    Running,
    Done(Result<BatchReport, String>),
}

pub struct AwuRedactorApp {
    ctx: egui::Context,
    config_path: Option<PathBuf>,
    settings: Result<RunSettings, String>,
    input: String,
    output: String,
    state: RunState,
    receiver: Option<Receiver<Result<BatchReport, String>>>,
}

impl AwuRedactorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::fonts::install_cjk_fonts(&cc.egui_ctx);
        Self {
            ctx: cc.egui_ctx.clone(),
            config_path: None,
            settings: load_settings(None, None),
            input: String::new(),
            output: String::new(),
            state: RunState::Idle,
            receiver: None,
        }
    }

    fn set_config(&mut self, path: Option<PathBuf>) {
        let settings = load_settings(path.as_deref(), None);
        self.config_path = path;
        self.settings = settings;
        self.state = RunState::Idle;
    }

    fn poll_receiver(&mut self) {
        let Some(receiver) = &self.receiver else {
            return;
        };
        let outcome = match receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => {
                self.ctx.request_repaint_after(Duration::from_millis(100));
                None
            }
            Err(TryRecvError::Disconnected) => Some(Err("后台任务异常结束，请重试".to_string())),
        };
        if let Some(result) = outcome {
            self.receiver = None;
            self.state = RunState::Done(result);
        }
    }

    fn start_run(&mut self) {
        let settings = match &self.settings {
            Ok(settings) => settings.clone(),
            Err(_) => return,
        };
        let input = PathBuf::from(self.input.trim());
        let output = PathBuf::from(self.output.trim());
        if input.as_os_str().is_empty() || output.as_os_str().is_empty() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        let ctx = self.ctx.clone();
        self.state = RunState::Running;
        self.receiver = Some(receiver);
        std::thread::spawn(move || {
            let result = run_batch(&input, &output, &settings);
            let _ = sender.send(result);
            ctx.request_repaint();
        });
    }
}

impl eframe::App for AwuRedactorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_receiver();
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(4.0);
                    ui.heading(RichText::new("阿悟文件脱敏工具").size(28.0).color(ACCENT));
                    ui.label(
                        RichText::new("完全离线 · 本地处理 · DOCX / XLSX / PPTX（兼容 .doc / .xls）")
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new("与命令行 awu-redactor 共用同一份 JSON 配置文件和同一套脱敏内核，结果逐字节一致。")
                            .color(MUTED),
                    );
                    ui.add_space(10.0);
                    ui.separator();
                    self.config_section(ui);
                    ui.separator();
                    self.input_section(ui);
                    ui.separator();
                    self.result_section(ui);
                });
        });
    }
}

impl AwuRedactorApp {
    fn config_section(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("1. 配置文件").strong().size(17.0));
            if ui.button("选择配置文件…").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("阿悟文件脱敏工具配置 (JSON)", &["json"])
                    .pick_file()
                {
                    self.set_config(Some(path));
                }
            }
            if ui.button("恢复内置默认").clicked() {
                self.set_config(None);
            }
        });
        let source = match &self.config_path {
            Some(path) => format!("当前配置：{}", path.display()),
            None => "当前配置：内置默认配置".to_string(),
        };
        ui.label(RichText::new(source).color(MUTED));
        match &self.settings {
            Ok(settings) => {
                let policy_names: Vec<&str> = settings
                    .config
                    .policies
                    .keys()
                    .map(String::as_str)
                    .collect();
                ui.label(format!(
                    "掩码策略 {} 项（{}）· 词典 {} 条 · 批次一致：{}",
                    policy_names.len(),
                    if policy_names.is_empty() {
                        "无".to_string()
                    } else {
                        policy_names.join("、")
                    },
                    settings.config.dictionary.entries.len(),
                    if settings.config.consistent_batch {
                        "开启"
                    } else {
                        "关闭"
                    }
                ));
                match &settings.model_dir {
                    Some(dir) => ui.label(format!("本地 NER 模型：{}", dir.display())),
                    None => ui.colored_label(
                        INCOMPLETE_ORANGE,
                        "本地 NER 模型：未配置（每个文件会如实标记为 INCOMPLETE）",
                    ),
                };
            }
            Err(error) => {
                ui.colored_label(ERROR_RED, format!("配置加载失败：{error}"));
            }
        }
    }

    fn input_section(&mut self, ui: &mut egui::Ui) {
        let running = matches!(self.state, RunState::Running);
        ui.add_enabled_ui(!running, |ui| {
            ui.label(RichText::new("2. 输入与输出").strong().size(17.0));
            ui.horizontal(|ui| {
                ui.label("待处理文件/目录");
                ui.add(
                    egui::TextEdit::singleline(&mut self.input)
                        .desired_width(420.0)
                        .hint_text("选择单个 Office 文件或一个目录"),
                );
                if ui.button("选择文件…").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Office 文档", &["docx", "xlsx", "pptx", "doc", "xls"])
                        .pick_file()
                    {
                        self.input = path.display().to_string();
                    }
                }
                if ui.button("选择目录…").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.input = path.display().to_string();
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("脱敏结果输出目录");
                ui.add(
                    egui::TextEdit::singleline(&mut self.output)
                        .desired_width(420.0)
                        .hint_text("原文件永不被修改，结果写入此目录"),
                );
                if ui.button("选择目录…").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.output = path.display().to_string();
                    }
                }
            });
            let can_run = self.settings.is_ok()
                && !self.input.trim().is_empty()
                && !self.output.trim().is_empty();
            ui.add_space(6.0);
            if ui
                .add_enabled(
                    can_run,
                    egui::Button::new(RichText::new("开始脱敏").strong()),
                )
                .clicked()
            {
                self.start_run();
            }
            if running {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("正在离线处理，请稍候…");
                });
            }
        });
    }

    fn result_section(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("3. 结果").strong().size(17.0));
        match &self.state {
            RunState::Idle => {
                ui.label(RichText::new("尚未开始。").color(MUTED));
            }
            RunState::Running => {
                ui.label(RichText::new("处理中…").color(MUTED));
            }
            RunState::Done(Err(error)) => {
                ui.colored_label(ERROR_RED, format!("处理失败：{error}"));
            }
            RunState::Done(Ok(report)) => {
                let (pass, warning, incomplete, error) = report_counts(report);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("总计 {}", report.files.len())).strong());
                    ui.colored_label(OK_GREEN, format!("通过 {pass}"));
                    ui.colored_label(WARN_AMBER, format!("警告 {warning}"));
                    ui.colored_label(INCOMPLETE_ORANGE, format!("不完整 {incomplete}"));
                    ui.colored_label(ERROR_RED, format!("错误 {error}"));
                });
                if incomplete > 0 {
                    ui.label(
                        RichText::new("INCOMPLETE 表示存在未被覆盖的内容（例如未配置本地 NER 模型或文档含不支持载体），不等同于 WARNING。")
                            .color(INCOMPLETE_ORANGE),
                    );
                }
                ui.add_space(4.0);
                for file in &report.files {
                    ui.group(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            let status = file.status;
                            ui.colored_label(
                                status_color(status),
                                RichText::new(format!("[{}]", status_label(status))).strong(),
                            );
                            ui.label(RichText::new(&file.input).strong());
                            ui.label(format!("替换 {} 处", file.replacement_count));
                        });
                        ui.label(RichText::new(format!("输出：{}", file.output)).color(MUTED));
                        for message in &file.errors {
                            ui.colored_label(ERROR_RED, format!("错误：{message}"));
                        }
                        for message in &file.incomplete {
                            ui.colored_label(INCOMPLETE_ORANGE, format!("未完成：{message}"));
                        }
                        for message in &file.warnings {
                            ui.colored_label(WARN_AMBER, format!("警告：{message}"));
                        }
                    });
                }
            }
        }
    }
}

fn report_counts(report: &BatchReport) -> (usize, usize, usize, usize) {
    let mut pass = 0;
    let mut warning = 0;
    let mut incomplete = 0;
    let mut error = 0;
    for file in &report.files {
        match file.status {
            FileStatus::Pass => pass += 1,
            FileStatus::Warning => warning += 1,
            FileStatus::Incomplete => incomplete += 1,
            FileStatus::Error => error += 1,
        }
    }
    (pass, warning, incomplete, error)
}

fn status_label(status: FileStatus) -> &'static str {
    match status {
        FileStatus::Pass => "PASS",
        FileStatus::Warning => "WARNING",
        FileStatus::Incomplete => "INCOMPLETE",
        FileStatus::Error => "ERROR",
    }
}

fn status_color(status: FileStatus) -> Color32 {
    match status {
        FileStatus::Pass => OK_GREEN,
        FileStatus::Warning => WARN_AMBER,
        FileStatus::Incomplete => INCOMPLETE_ORANGE,
        FileStatus::Error => ERROR_RED,
    }
}
