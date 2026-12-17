#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod fonts;
mod timer;
mod tray;
mod wake;

use eframe::egui::{self, ViewportCommand};
use std::time::{Duration, Instant};
use timer::{Phase, Timer};
use wake::Wake;

const APP_TITLE: &str = "RemindRest - 休息提醒助手";
const APP_ICON: &[u8] = include_bytes!("../assets/icon-64.png");

#[cfg(target_os = "windows")]
use winreg::enums::*;
#[cfg(target_os = "windows")]
use winreg::RegKey;

struct EmojiDrop {
    emoji: &'static str,
    x: f32,
    y: f32,
    speed: f32,
}

struct RestReminderApp {
    timer: Timer,
    work_input: String,
    rest_input: String,
    drops: Vec<EmojiDrop>,
    last_frame: Instant,
    auto_start_enabled: bool,
    tray: tray::Tray,
    wake: Wake,
    hidden: bool,
    wake_scheduled: bool,
    quitting: bool,
}

impl RestReminderApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        icon: egui::IconData,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        fonts::setup_fonts(&cc.egui_ctx);
        let timer = Timer::default();
        let wake = Wake::new(cc)?;
        Ok(Self {
            work_input: (timer.work.as_secs() / 60).to_string(),
            rest_input: (timer.rest.as_secs() / 60).to_string(),
            timer,
            drops: Vec::new(),
            last_frame: Instant::now(),
            auto_start_enabled: check_auto_start(),
            tray: tray::init(&wake, icon)?,
            wake,
            hidden: false,
            wake_scheduled: false,
            quitting: false,
        })
    }

    fn update_emojis(&mut self, ctx: &egui::Context, now: Instant) {
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;
        let screen = ctx.screen_rect();
        if fastrand::f32() < 0.1 {
            for _ in 0..2 {
                self.drops.push(EmojiDrop {
                    emoji: Self::random_emoji(),
                    x: fastrand::f32() * screen.width(),
                    y: -30.0,
                    speed: 100.0 + fastrand::f32() * 150.0,
                });
            }
        }
        for d in &mut self.drops {
            d.y += d.speed * dt;
        }
        self.drops.retain(|d| d.y < screen.bottom() + 50.0);
    }

    fn random_emoji() -> &'static str {
        let list = [
            "😀", "😂", "😎", "🤩", "😭", "🔥", "🍓", "🍉", "💎", "✨", "🎉", "❤️", "🚀",
        ];
        list[fastrand::usize(..list.len())]
    }

    fn render_overlay(&mut self, ctx: &egui::Context, now: Instant) {
        egui::CentralPanel::default()
            .frame(egui::Frame {
                fill: egui::Color32::from_rgba_premultiplied(200, 240, 210, 240),
                ..Default::default()
            })
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.0);
                    ui.label(
                        egui::RichText::new("☕ 休息时间")
                            .size(60.0)
                            .color(egui::Color32::BLACK),
                    );
                    ui.label(
                        egui::RichText::new(self.timer.format_time(now))
                            .size(100.0)
                            .strong()
                            .color(egui::Color32::BLACK),
                    );
                    ui.add_space(50.0);
                    if ui
                        .button(egui::RichText::new("跳过休息").size(20.0))
                        .clicked()
                    {
                        self.timer.phase = Phase::Ready;
                    }
                });
            });
    }

    fn render_main(&mut self, ctx: &egui::Context, now: Instant) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(20.0);
            let working = matches!(self.timer.phase, Phase::Working { .. });
            let paused = matches!(self.timer.phase, Phase::Paused(_));
            let time_color = if working {
                egui::Color32::from_rgb(200, 80, 80)
            } else {
                egui::Color32::GRAY
            };
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(self.timer.format_time(now))
                        .size(60.0)
                        .color(time_color),
                );
                ui.label(if working {
                    "🔥 专注中"
                } else {
                    "⏸ 已暂停"
                });
            });
            ui.add_space(30.0);
            ui.columns(3, |cols| {
                if cols[0]
                    .button(if paused {
                        "继续专注"
                    } else {
                        "开始专注"
                    })
                    .clicked()
                {
                    self.timer.start_work(now);
                }
                if paused {
                    if cols[1].button("重置").clicked() {
                        self.timer.phase = Phase::Ready;
                    }
                } else if cols[1]
                    .add_enabled(working, egui::Button::new("暂停"))
                    .clicked()
                {
                    self.timer.pause(now);
                }
                if cols[2].button("休息一下").clicked() {
                    self.timer.start_rest(now);
                }
            });
            ui.separator();
            ui.collapsing("设置", |ui| {
                edit_minutes(
                    ui,
                    "专注时长(分):",
                    &mut self.work_input,
                    &mut self.timer.work,
                );
                edit_minutes(
                    ui,
                    "休息时长(分):",
                    &mut self.rest_input,
                    &mut self.timer.rest,
                );
                if ui
                    .checkbox(&mut self.auto_start_enabled, "开机自启")
                    .changed()
                    && toggle_auto_start(self.auto_start_enabled).is_err()
                {
                    self.auto_start_enabled = check_auto_start();
                }
            });
            ui.add_space(20.0);
            if ui.button("隐藏到托盘").clicked() {
                self.hidden = true;
            }
        });
    }

    fn render_emojis(&self, ctx: &egui::Context) {
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("emojis"),
        ));
        let font = egui::FontId::proportional(40.0);
        for d in &self.drops {
            painter.text(
                egui::pos2(d.x, d.y),
                egui::Align2::CENTER_CENTER,
                d.emoji,
                font.clone(),
                egui::Color32::WHITE,
            );
        }
    }
}

fn edit_minutes(ui: &mut egui::Ui, label: &str, text: &mut String, duration: &mut Duration) {
    ui.horizontal(|ui| {
        ui.label(label);
        let response = ui.text_edit_singleline(text);
        if response.changed() {
            if let Some(seconds) = text
                .trim()
                .parse::<u64>()
                .ok()
                .and_then(|m| m.checked_mul(60))
                .filter(|&s| s > 0)
            {
                *duration = Duration::from_secs(seconds);
            }
        }
        if response.lost_focus() {
            *text = (duration.as_secs() / 60).to_string();
        }
    });
}

fn show_window(ctx: &egui::Context, fullscreen: bool) {
    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    if fullscreen {
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
    }
    ctx.send_viewport_cmd(ViewportCommand::Focus);
}

impl eframe::App for RestReminderApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.quitting {
            return;
        }
        let mut show = false;
        for message in self.tray.messages.try_iter() {
            match message {
                tray::Action::Show => show = true,
                tray::Action::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    // eframe 在下一帧处理 Close，隐藏时也要唤醒这一帧。
                    self.wake.notify();
                    return;
                }
            }
        }

        let now = Instant::now();
        let was_hidden = self.hidden;
        let was_resting = self.timer.is_resting();
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.hidden = true;
        }

        self.timer.tick(now);
        if self.timer.is_resting() {
            self.render_overlay(ctx, now);
        } else {
            self.render_main(ctx, now);
        }

        let resting = self.timer.is_resting();
        let entering_rest = resting && !was_resting;
        if was_resting && !resting {
            self.drops.clear();
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            if !self.hidden && !show {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
        }
        if show || entering_rest {
            self.hidden = false;
            show_window(ctx, resting);
            self.last_frame = now;
        } else if self.hidden && !was_hidden {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }

        let background = self.hidden || (minimized && !show && !entering_rest);
        if resting && !background {
            self.update_emojis(ctx, now);
            self.render_emojis(ctx);
        }
        let next = self.timer.repaint_after(now, background);
        if self.wake_scheduled && (!background || next.is_none()) {
            self.wake.cancel();
            self.wake_scheduled = false;
        }
        if let Some(delay) = next {
            if background && self.wake.schedule(delay) {
                self.wake_scheduled = true;
            } else {
                if self.hidden {
                    // 极端情况下系统未能创建计时器，保持窗口可重绘。
                    self.hidden = false;
                    show_window(ctx, resting);
                }
                ctx.request_repaint_after(delay);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn check_auto_start() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run")
        .and_then(|k| k.get_value::<String, _>("RestReminder"))
        .is_ok()
}

#[cfg(target_os = "windows")]
fn toggle_auto_start(enable: bool) -> std::io::Result<()> {
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run")?
        .0;
    if enable {
        let path = std::env::current_exe()?;
        key.set_value("RestReminder", &path.to_string_lossy().as_ref())?;
    } else {
        let _ = key.delete_value("RestReminder");
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
fn check_auto_start() -> bool {
    false
}
#[cfg(not(target_os = "windows"))]
fn toggle_auto_start(_: bool) -> std::io::Result<()> {
    Ok(())
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(APP_ICON).expect("无法读取内嵌的 RemindRest 图标");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon.clone())
            .with_inner_size([400.0, 550.0])
            .with_min_inner_size([300.0, 400.0])
            .with_close_button(true)
            .with_minimize_button(true)
            .with_maximize_button(false),
        ..Default::default()
    };
    eframe::run_native(
        APP_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(RestReminderApp::new(cc, icon)?))),
    )
}

#[test]
fn window_and_tray_icon_matches_an_explorer_icon() {
    let icon = eframe::icon_data::from_png_bytes(APP_ICON).unwrap();
    assert_eq!((icon.width, icon.height), (64, 64));
    assert!(icon.rgba.chunks_exact(4).any(|pixel| pixel[3] == 0));
    assert!(icon.rgba.chunks_exact(4).any(|pixel| pixel[3] == 255));
    let ico = include_bytes!("../assets/RemindRest.ico");
    assert!(ico.windows(APP_ICON.len()).any(|frame| frame == APP_ICON));
}
