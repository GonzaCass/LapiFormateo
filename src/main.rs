#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod debloat;
mod discovery;
mod downloads;
mod drivers;
mod maintenance;
mod usb;
mod util;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use eframe::egui::{self, Color32, FontId, RichText, Rounding, Stroke, Vec2};

const ICON_BYTES: &[u8] = include_bytes!("../PostFormateo.ico");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Backup,
    Usb,
    Restore,
    Folders,
    Drivers,
    Apps,
    Windows,
    Activity,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UsbTab {
    Windows,
    Linux,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DriverTab {
    Asus,
    Updates,
    Offline,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppsTab {
    Catalog,
    Runtimes,
    Uninstaller,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WinTab {
    Debloat,
    Inbox,
    Tweaks,
}

enum BgMsg {
    Hardware(Result<discovery::HardwareInfo, String>),
    Versions(HashMap<String, downloads::AppVersion>),
    Asus(Result<Vec<drivers::AsusDriver>, String>),
    Updates(Result<Vec<drivers::DriverUpdate>, String>),
    Inbox(Result<HashSet<String>, String>),
    UsbDrives(Result<Vec<usb::UsbDrive>, String>),
    InstalledApps(Vec<maintenance::InstalledApp>),
    IsoLoaded(Result<usb::IsoInfo, String>),
    Log(String),
    JobDone(String, bool),
    RefreshLocal,
    SnapshotLoaded(Result<backup::LoadedSnapshot, String>),
}

struct ArchPrompt {
    name: String,
    base_url: String,
}

struct LapiApp {
    page: Page,
    usb_tab: UsbTab,
    driver_tab: DriverTab,
    apps_tab: AppsTab,
    win_tab: WinTab,
    dark_mode: bool,
    is_admin: bool,
    scanning: bool,
    busy_label: Option<String>,
    cancel_flag: Arc<AtomicBool>,

    tx: Sender<BgMsg>,
    rx: Receiver<BgMsg>,

    // Data
    hardware: Option<discovery::HardwareInfo>,
    backup_targets: Vec<backup::BackupTarget>,
    custom_targets: Vec<backup::BackupTarget>,
    user_folders: Vec<discovery::UserFolderState>,
    debloat_rules: Vec<debloat::DebloatRule>,
    user_tweaks: Vec<debloat::UserTweak>,
    inbox_installed: Option<HashSet<String>>,
    app_versions: HashMap<String, downloads::AppVersion>,
    asus_drivers: Vec<drivers::AsusDriver>,
    wu_drivers: Vec<drivers::DriverUpdate>,
    usb_drives: Vec<usb::UsbDrive>,
    installed_apps: Option<Vec<maintenance::InstalledApp>>,
    snapshot: Option<backup::LoadedSnapshot>,

    // Selections & filters
    sel_backup: HashSet<String>,
    sel_restore: HashSet<String>,
    sel_folders: HashSet<String>,
    sel_asus: HashSet<String>,
    sel_updates: HashSet<String>,
    sel_apps: HashSet<String>,
    sel_runtimes: HashSet<String>,
    sel_debloat: HashSet<String>,
    sel_inbox: HashSet<String>,
    sel_tweaks: HashSet<String>,

    backup_path: String,
    folder_path: String,
    backup_filter: String,
    backup_group: String,
    show_missing_backup: bool,
    restore_replace: bool,
    app_filter: String,
    app_group: String,
    installed_filter: String,
    debloat_group: String,

    iso_info: Option<usb::IsoInfo>,
    linux_img: Option<usb::LinuxImageInfo>,
    selected_usb_disk: Option<i32>,
    unattend: usb::UnattendOptions,
    arch_prompt: Option<ArchPrompt>,

    logs: Vec<String>,
    toast: Option<(String, bool, std::time::Instant)>,
    logo_tex: Option<egui::TextureHandle>,
}

impl LapiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            page: Page::Home,
            usb_tab: UsbTab::Windows,
            driver_tab: DriverTab::Asus,
            apps_tab: AppsTab::Catalog,
            win_tab: WinTab::Debloat,
            dark_mode: true,
            is_admin: util::is_admin(),
            scanning: false,
            busy_label: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            tx,
            rx,
            hardware: None,
            backup_targets: backup::catalog(&[]),
            custom_targets: vec![],
            user_folders: discovery::inspect_user_folders(),
            debloat_rules: debloat::rules(),
            user_tweaks: debloat::user_tweaks(),
            inbox_installed: None,
            app_versions: HashMap::new(),
            asus_drivers: vec![],
            wu_drivers: vec![],
            usb_drives: vec![],
            installed_apps: None,
            snapshot: None,
            sel_backup: HashSet::new(),
            sel_restore: HashSet::new(),
            sel_folders: HashSet::new(),
            sel_asus: HashSet::new(),
            sel_updates: HashSet::new(),
            sel_apps: HashSet::new(),
            sel_runtimes: HashSet::new(),
            sel_debloat: HashSet::new(),
            sel_inbox: HashSet::new(),
            sel_tweaks: HashSet::new(),
            backup_path: String::new(),
            folder_path: String::new(),
            backup_filter: String::new(),
            backup_group: "all".into(),
            show_missing_backup: false,
            restore_replace: false,
            app_filter: String::new(),
            app_group: "all".into(),
            installed_filter: String::new(),
            debloat_group: "all".into(),
            iso_info: None,
            linux_img: None,
            selected_usb_disk: None,
            unattend: usb::UnattendOptions::default(),
            arch_prompt: None,
            logs: vec![],
            toast: None,
            logo_tex: load_logo_texture(&cc.egui_ctx),
        };
        apply_theme(&cc.egui_ctx, true);
        app.start_scan();
        app
    }

    fn push_log(&mut self, msg: String) {
        let now = chrono::Local::now().format("%H:%M:%S");
        self.logs.push(format!("[{now}] {msg}"));
    }

    fn set_toast(&mut self, msg: impl Into<String>, error: bool) {
        self.toast = Some((msg.into(), error, std::time::Instant::now()));
    }

    fn refresh_local(&mut self) {
        self.backup_targets = backup::catalog(&self.custom_targets);
        self.user_folders = discovery::inspect_user_folders();
        self.debloat_rules = debloat::rules();
        self.user_tweaks = debloat::user_tweaks();
    }

    fn start_scan(&mut self) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.refresh_local();

        let tx1 = self.tx.clone();
        thread::spawn(move || {
            let hw = discovery::detect_hardware();
            if let Ok(ref info) = hw {
                if info.asus_supported {
                    let _ = tx1.send(BgMsg::Asus(drivers::fetch_asus_drivers(info)));
                }
            }
            let _ = tx1.send(BgMsg::Hardware(hw));
        });

        let tx2 = self.tx.clone();
        thread::spawn(move || {
            let _ = tx2.send(BgMsg::Versions(downloads::detect_installed_versions()));
        });

        let tx3 = self.tx.clone();
        thread::spawn(move || {
            let _ = tx3.send(BgMsg::Inbox(debloat::installed_inbox_apps()));
        });

        let tx4 = self.tx.clone();
        thread::spawn(move || {
            let _ = tx4.send(BgMsg::Updates(drivers::scan_windows_update()));
        });

        let tx5 = self.tx.clone();
        thread::spawn(move || {
            let _ = tx5.send(BgMsg::UsbDrives(usb::list_usb_drives()));
        });
    }

    fn spawn_job<F>(&mut self, title: &str, work: F)
    where
        F: FnOnce(Sender<BgMsg>, Arc<AtomicBool>) -> Result<String, String> + Send + 'static,
    {
        if self.busy_label.is_some() {
            self.set_toast("Ya hay una tarea en curso.", true);
            return;
        }
        self.cancel_flag.store(false, Ordering::Relaxed);
        self.busy_label = Some(title.to_string());
        self.push_log(title.to_string());
        let tx = self.tx.clone();
        let cancel = self.cancel_flag.clone();
        thread::spawn(move || match work(tx.clone(), cancel) {
            Ok(msg) => {
                let _ = tx.send(BgMsg::JobDone(msg, false));
            }
            Err(err) => {
                let _ = tx.send(BgMsg::Log(err.clone()));
                let _ = tx.send(BgMsg::JobDone(err, true));
            }
        });
    }

    fn poll_messages(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                BgMsg::Hardware(Ok(hw)) => {
                    if self.backup_path.is_empty() {
                        if let Some(ref s) = hw.suggested_backup {
                            self.backup_path = s.clone();
                        }
                    }
                    self.hardware = Some(hw);
                    self.scanning = false;
                }
                BgMsg::Hardware(Err(e)) => {
                    self.push_log(format!("Hardware: {e}"));
                    self.scanning = false;
                }
                BgMsg::Versions(map) => self.app_versions = map,
                BgMsg::Asus(Ok(list)) => self.asus_drivers = list,
                BgMsg::Asus(Err(e)) => self.push_log(format!("ASUS: {e}")),
                BgMsg::Updates(Ok(list)) => self.wu_drivers = list,
                BgMsg::Updates(Err(e)) => self.push_log(format!("Windows Update: {e}")),
                BgMsg::Inbox(Ok(set)) => self.inbox_installed = Some(set),
                BgMsg::Inbox(Err(e)) => self.push_log(format!("Apps opcionales: {e}")),
                BgMsg::UsbDrives(Ok(list)) => self.usb_drives = list,
                BgMsg::UsbDrives(Err(e)) => self.push_log(format!("USB: {e}")),
                BgMsg::InstalledApps(list) => self.installed_apps = Some(list),
                BgMsg::IsoLoaded(Ok(info)) => {
                    self.set_toast(format!("ISO cargada: {}", info.name), false);
                    self.iso_info = Some(info);
                }
                BgMsg::IsoLoaded(Err(e)) => self.set_toast(e, true),
                BgMsg::Log(line) => self.push_log(line),
                BgMsg::JobDone(summary, is_err) => {
                    self.busy_label = None;
                    self.set_toast(summary, is_err);
                    self.refresh_local();
                }
                BgMsg::RefreshLocal => self.refresh_local(),
                BgMsg::SnapshotLoaded(Ok(snap)) => {
                    self.sel_restore.clear();
                    self.snapshot = Some(snap);
                    self.set_toast("Respaldo cargado correctamente.", false);
                }
                BgMsg::SnapshotLoaded(Err(e)) => self.set_toast(e, true),
            }
        }
    }
}

impl eframe::App for LapiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_messages();
        if self.scanning || self.busy_label.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }

        // Left Sidebar
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(228.0)
            .frame(
                egui::Frame::none()
                    .fill(if self.dark_mode { Color32::from_rgb(14, 16, 23) } else { Color32::WHITE })
                    .inner_margin(egui::Margin::symmetric(12.0, 16.0))
                    .stroke(Stroke::new(1.0, border_color(self.dark_mode))),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ref tex) = self.logo_tex {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(36.0)));
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new("LapiFormateo").size(16.0).strong());
                        ui.label(RichText::new("100% Rust Nativo").size(11.0).color(muted_color(self.dark_mode)));
                    });
                });
                ui.add_space(16.0);

                let detected_backups = self.backup_targets.iter().filter(|t| t.present).count();
                let drivers_count = self.asus_drivers.len() + self.wu_drivers.len();

                nav_btn(ui, &mut self.page, Page::Home, "Inicio", None, self.dark_mode);
                ui.add_space(10.0);
                ui.label(RichText::new("ANTES DE FORMATEAR").size(10.0).strong().color(muted_color(self.dark_mode)));
                ui.add_space(4.0);
                nav_btn(ui, &mut self.page, Page::Backup, "Crear respaldo", (detected_backups > 0).then(|| detected_backups.to_string()), self.dark_mode);
                nav_btn(ui, &mut self.page, Page::Usb, "USB booteable", None, self.dark_mode);
                ui.add_space(10.0);
                ui.label(RichText::new("DESPUÉS DE FORMATEAR").size(10.0).strong().color(muted_color(self.dark_mode)));
                ui.add_space(4.0);
                nav_btn(ui, &mut self.page, Page::Restore, "Restaurar respaldo", self.snapshot.as_ref().map(|_| "●".into()), self.dark_mode);
                nav_btn(ui, &mut self.page, Page::Folders, "Carpetas de usuario", None, self.dark_mode);
                nav_btn(ui, &mut self.page, Page::Drivers, "Controladores", (drivers_count > 0).then(|| drivers_count.to_string()), self.dark_mode);
                nav_btn(ui, &mut self.page, Page::Apps, "Programas y librerías", Some(downloads::catalog().len().to_string()), self.dark_mode);
                nav_btn(ui, &mut self.page, Page::Windows, "Ajustar Windows", None, self.dark_mode);
                ui.add_space(10.0);
                nav_btn(ui, &mut self.page, Page::Activity, "Actividad", (!self.logs.is_empty()).then(|| self.logs.len().to_string()), self.dark_mode);

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(4.0);
                    let status_text = if self.scanning {
                        "Escaneando equipo…"
                    } else if let Some(ref hw) = self.hardware {
                        &hw.os
                    } else {
                        "Listo"
                    };
                    let dot_color = if self.scanning { Color32::from_rgb(252, 211, 77) } else { Color32::from_rgb(110, 231, 183) };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("●").color(dot_color));
                        ui.label(RichText::new(status_text).size(12.0));
                    });
                    ui.separator();
                });
            });

        // Top Bar
        egui::TopBottomPanel::top("topbar")
            .exact_height(52.0)
            .frame(
                egui::Frame::none()
                    .fill(if self.dark_mode { Color32::from_rgb(12, 14, 21) } else { Color32::from_rgb(248, 249, 253) })
                    .inner_margin(egui::Margin::symmetric(20.0, 10.0))
                    .stroke(Stroke::new(1.0, border_color(self.dark_mode))),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("LapiFormateo").color(muted_color(self.dark_mode)));
                    ui.label(RichText::new("/").color(muted_color(self.dark_mode)));
                    ui.label(RichText::new(page_title(self.page)).strong());

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(if self.dark_mode { "Tema claro" } else { "Tema oscuro" }).clicked() {
                            self.dark_mode = !self.dark_mode;
                            apply_theme(ctx, self.dark_mode);
                        }
                        if ui.add_enabled(!self.scanning, egui::Button::new(if self.scanning { "Detectando…" } else { "Actualizar detección" })).clicked() {
                            self.start_scan();
                        }
                        if self.is_admin {
                            pill(ui, "Administrador", Color32::from_rgb(110, 231, 183));
                        } else if ui.button("Abrir como Admin").clicked() {
                            if let Err(e) = util::elevate_self() {
                                self.set_toast(e, true);
                            } else {
                                std::process::exit(0);
                            }
                        }
                    });
                });
            });

        // Bottom Job Bar
        if let Some(ref job_title) = self.busy_label.clone() {
            egui::TopBottomPanel::bottom("job_bar")
                .exact_height(46.0)
                .frame(
                    egui::Frame::none()
                        .fill(if self.dark_mode { Color32::from_rgb(22, 24, 38) } else { Color32::from_rgb(236, 234, 252) })
                        .inner_margin(egui::Margin::symmetric(20.0, 8.0))
                        .stroke(Stroke::new(1.0, accent_color(self.dark_mode))),
                )
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(job_title).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Detener").clicked() {
                                self.cancel_flag.store(true, Ordering::Relaxed);
                            }
                            if ui.button("Ver actividad").clicked() {
                                self.page = Page::Activity;
                            }
                        });
                    });
                });
        }

        // Main Content
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(if self.dark_mode { Color32::from_rgb(9, 10, 15) } else { Color32::from_rgb(243, 244, 249) })
                    .inner_margin(egui::Margin::symmetric(26.0, 20.0)),
            )
            .show(ctx, |ui| {
                // Toast Banner
                if let Some((msg, is_err, when)) = self.toast.clone() {
                    if !is_err && when.elapsed().as_secs() > 6 {
                        self.toast = None;
                    } else {
                        let color = if is_err { Color32::from_rgb(253, 164, 175) } else { Color32::from_rgb(110, 231, 183) };
                        card_frame(self.dark_mode)
                            .stroke(Stroke::new(1.2, color))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(msg).color(color).strong());
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("Cerrar").clicked() {
                                            self.toast = None;
                                        }
                                    });
                                });
                            });
                        ui.add_space(10.0);
                    }
                }

                egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                    match self.page {
                        Page::Home => self.view_home(ui),
                        Page::Backup => self.view_backup(ui),
                        Page::Usb => self.view_usb(ui),
                        Page::Restore => self.view_restore(ui),
                        Page::Folders => self.view_folders(ui),
                        Page::Drivers => self.view_drivers(ui),
                        Page::Apps => self.view_apps(ui),
                        Page::Windows => self.view_windows(ui),
                        Page::Activity => self.view_activity(ui),
                    }
                });
            });

        // 32/64-bit Architecture Picker Modal for legacy Windows
        if let Some(prompt) = self.arch_prompt.as_ref().map(|p| (p.name.clone(), p.base_url.clone())) {
            let mut close = false;
            egui::Window::new(format!("¿Qué versión de {}?", prompt.0))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Elegí la arquitectura para la ISO:");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("64 bits (x64)").clicked() {
                            let _ = util::open_shell(&usb::url_for_arch(&prompt.1, Some("x64")));
                            close = true;
                        }
                        if ui.button("32 bits (x86)").clicked() {
                            let _ = util::open_shell(&usb::url_for_arch(&prompt.1, Some("x86")));
                            close = true;
                        }
                        if ui.button("Cancelar").clicked() {
                            close = true;
                        }
                    });
                });
            if close {
                self.arch_prompt = None;
            }
        }
    }
}

impl LapiApp {
    fn view_home(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        // Hero Card
        egui::Frame::none()
            .fill(if dark { Color32::from_rgb(23, 19, 44) } else { Color32::from_rgb(28, 22, 54) })
            .rounding(Rounding::same(16.0))
            .inner_margin(egui::Margin::same(24.0))
            .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(173, 152, 255, 80)))
            .show(ui, |ui| {
                ui.columns(2, |cols| {
                    cols[0].vertical(|ui| {
                        ui.add_space(10.0);
                        ui.label(RichText::new("LapiFormateo").size(34.0).strong().color(Color32::WHITE));
                        ui.add_space(16.0);
                        ui.horizontal_wrapped(|ui| {
                            if primary_btn(ui, "Crear respaldo").clicked() {
                                self.page = Page::Backup;
                            }
                            if ui.button(RichText::new("Restaurar respaldo").color(Color32::WHITE)).clicked() {
                                self.page = Page::Restore;
                            }
                            if ui.button(RichText::new("USB booteable").color(Color32::WHITE)).clicked() {
                                self.page = Page::Usb;
                            }
                        });
                    });
                    cols[1].vertical(|ui| {
                        ui.label(RichText::new("INVENTARIO DEL EQUIPO").size(10.5).strong().color(Color32::from_rgb(200, 185, 255)));
                        if let Some(ref hw) = self.hardware {
                            ui.label(RichText::new(&hw.board).size(20.0).strong().color(Color32::WHITE));
                            ui.add_space(6.0);
                            ui.label(RichText::new(format!("Sistema: {} · Build {}", hw.os, hw.build)).color(Color32::from_rgb(225, 220, 245)));
                            ui.label(RichText::new(format!("CPU: {}", hw.cpu)).color(Color32::from_rgb(225, 220, 245)));
                            if !hw.gpus.is_empty() {
                                ui.label(RichText::new(format!("GPU: {}", hw.gpus.join(" · "))).color(Color32::from_rgb(225, 220, 245)));
                            }
                            ui.label(RichText::new(format!("Memoria: {}", util::fmt_gb(hw.memory))).color(Color32::from_rgb(225, 220, 245)));
                        } else {
                            ui.label(RichText::new("Detectando hardware…").color(Color32::from_rgb(200, 195, 230)));
                        }
                    });
                });
            });

        ui.add_space(16.0);

        // KPI Row
        let vols = self.hardware.as_ref().map(|h| h.volumes.len()).unwrap_or(0);
        let data_routes = self.backup_targets.iter().filter(|t| t.present).count();
        let installed = self.app_versions.values().filter(|v| v.installed.is_some()).count();
        let drv_count = self.asus_drivers.len() + self.wu_drivers.len();

        ui.columns(4, |cols| {
            if kpi_card(&mut cols[0], &vols.to_string(), "Unidades detectadas", dark) { self.page = Page::Folders; }
            if kpi_card(&mut cols[1], &data_routes.to_string(), "Rutas con datos", dark) { self.page = Page::Backup; }
            if kpi_card(&mut cols[2], &installed.to_string(), "Programas instalados", dark) { self.page = Page::Apps; }
            if kpi_card(&mut cols[3], &drv_count.to_string(), "Controladores hallados", dark) { self.page = Page::Drivers; }
        });

        // Disks Strip
        if let Some(ref hw) = self.hardware {
            if !hw.volumes.is_empty() {
                ui.add_space(18.0);
                ui.label(RichText::new("Unidades detectadas").size(16.0).strong());
                ui.add_space(8.0);
                let vols_clone = hw.volumes.clone();
                ui.horizontal_wrapped(|ui| {
                    for v in &vols_clone {
                        let used = v.size.saturating_sub(v.free);
                        let frac = if v.size > 0 { used as f32 / v.size as f32 } else { 0.0 };
                        card_frame(dark).show(ui, |ui| {
                            ui.set_min_width(220.0);
                            ui.horizontal(|ui| {
                                let name = if v.label.is_empty() { "Disco local" } else { &v.label };
                                ui.label(RichText::new(format!("{} {}", v.root, name)).strong());
                                if v.separate == Some(true) {
                                    pill(ui, "Disco separado", Color32::from_rgb(110, 231, 183));
                                }
                            });
                            ui.add(egui::ProgressBar::new(frac).desired_width(220.0).desired_height(8.0));
                            ui.label(RichText::new(format!("{} libres de {}", util::fmt_gb(v.free), util::fmt_gb(v.size))).size(11.5).color(muted_color(dark)));
                        });
                    }
                });
            }
        }
    }

    fn view_backup(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("Crear respaldo").size(26.0).strong());
        ui.add_space(10.0);

        card_frame(dark).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Destino del respaldo:").strong());
                ui.add(egui::TextEdit::singleline(&mut self.backup_path).desired_width(420.0).hint_text("Elegí una carpeta en otro disco"));
                if ui.button("Cambiar").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.backup_path = p.to_string_lossy().into_owned();
                    }
                }
            });
        });
        ui.add_space(10.0);

        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.backup_filter).desired_width(260.0).hint_text("Buscar datos o aplicaciones…"));
            ui.checkbox(&mut self.show_missing_backup, "Ver rutas sin datos");
            if ui.button("+ Agregar carpeta").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                    let label = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string_lossy().into_owned());
                    let id = format!("custom-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
                    self.sel_backup.insert(id.clone());
                    self.custom_targets.push(backup::BackupTarget {
                        id, group: "Personalizado".into(), label, path: p, filter: backup::FilterKind::All, custom: true, present: true, running: vec![],
                    });
                    self.refresh_local();
                }
            }
            if ui.button("+ Agregar archivo").clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() {
                    let label = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string_lossy().into_owned());
                    let id = format!("custom-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
                    self.sel_backup.insert(id.clone());
                    self.custom_targets.push(backup::BackupTarget {
                        id, group: "Personalizado".into(), label, path: p, filter: backup::FilterKind::All, custom: true, present: true, running: vec![],
                    });
                    self.refresh_local();
                }
            }
        });

        // Category chips
        let mut groups: Vec<String> = vec!["all".into()];
        for t in &self.backup_targets {
            if (self.show_missing_backup || t.present) && !groups.contains(&t.group) {
                groups.push(t.group.clone());
            }
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for g in &groups {
                let label = if g == "all" { "Todos" } else { g.as_str() };
                if ui.selectable_label(self.backup_group == *g, label).clicked() {
                    self.backup_group = g.clone();
                }
            }
        });
        ui.add_space(8.0);

        let q = self.backup_filter.to_ascii_lowercase();
        let visible: Vec<backup::BackupTarget> = self
            .backup_targets
            .iter()
            .filter(|t| {
                (self.show_missing_backup || t.present)
                    && (self.backup_group == "all" || t.group == self.backup_group)
                    && (q.is_empty()
                        || t.label.to_ascii_lowercase().contains(&q)
                        || t.group.to_ascii_lowercase().contains(&q)
                        || t.path.to_string_lossy().to_ascii_lowercase().contains(&q))
            })
            .cloned()
            .collect();

        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} seleccionados", self.sel_backup.len())).strong());
            if ui.small_button("Seleccionar visibles").clicked() {
                for t in &visible {
                    if t.present { self.sel_backup.insert(t.id.clone()); }
                }
            }
            if ui.small_button("Limpiar").clicked() {
                self.sel_backup.clear();
            }
            let can_run = !self.sel_backup.is_empty() && !self.backup_path.is_empty() && self.busy_label.is_none();
            if ui.add_enabled(can_run, egui::Button::new(RichText::new("Crear respaldo (SHA-256)").strong()).fill(accent_color(dark))).clicked() {
                let chosen: Vec<backup::BackupTarget> = self.backup_targets.iter().filter(|t| self.sel_backup.contains(&t.id)).cloned().collect();
                let dst = PathBuf::from(&self.backup_path);
                self.spawn_job("Creando respaldo verificado (SHA-256)", move |tx, cancel| {
                    let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                    let (root, issues) = backup::create_backup(&dst, &chosen, &log, &cancel)?;
                    if let Ok(snap) = backup::load_snapshot(&root.join(backup::MANIFEST)) {
                        let _ = tx.send(BgMsg::SnapshotLoaded(Ok(snap)));
                    }
                    Ok(format!("Respaldo guardado en {} ({issues} incidencias).", root.display()))
                });
            }
        });
        ui.add_space(8.0);

        for t in &visible {
            card_frame(dark).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut checked = self.sel_backup.contains(&t.id);
                    ui.add_enabled_ui(t.present, |ui| {
                        if ui.checkbox(&mut checked, "").changed() {
                            if checked { self.sel_backup.insert(t.id.clone()); } else { self.sel_backup.remove(&t.id); }
                        }
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&t.label).strong());
                        ui.label(RichText::new(t.path.to_string_lossy()).size(11.5).color(muted_color(dark)));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !t.running.is_empty() {
                            pill(ui, &format!("En uso ({})", t.running.join(", ")), Color32::from_rgb(252, 211, 77));
                        } else if t.present {
                            pill(ui, "Detectada", Color32::from_rgb(110, 231, 183));
                        } else {
                            pill(ui, "Sin datos", muted_color(dark));
                        }
                        pill(ui, &t.group, accent_color(dark));
                    });
                });
            });
            ui.add_space(4.0);
        }
    }

    fn view_usb(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("USB booteable").size(26.0).strong());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.usb_tab, UsbTab::Windows, "Windows (95 → 11) + Debloat");
            ui.selectable_value(&mut self.usb_tab, UsbTab::Linux, "Linux y Retro Gaming (ISO / IMG)");
        });
        ui.add_space(12.0);

        if self.usb_tab == UsbTab::Windows {
            ui.label(RichText::new("1. Versiones de Windows e imagen ISO").size(16.0).strong());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for w in usb::windows_versions() {
                    card_frame(dark).show(ui, |ui| {
                        ui.set_width(245.0);
                        ui.label(RichText::new(w.name).strong().size(14.0));
                        ui.label(RichText::new(w.description).size(11.5).color(muted_color(dark)));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            pill(ui, w.tag, accent_color(dark));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Obtener ISO").clicked() {
                                    if w.dual_arch {
                                        self.arch_prompt = Some(ArchPrompt { name: w.name.into(), base_url: w.url.into() });
                                    } else {
                                        let _ = util::open_shell(w.url);
                                    }
                                }
                            });
                        });
                    });
                }
            });
            ui.add_space(10.0);
            card_frame(dark).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ref iso) = self.iso_info {
                        ui.label(RichText::new(format!("ISO: {} ({} · {})", iso.name, iso.image_file, util::fmt_mb(iso.size))).strong());
                    } else {
                        ui.label("Ninguna ISO de Windows seleccionada.");
                    }
                    if ui.button("Elegir archivo ISO").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("ISO", &["iso"]).pick_file() {
                            let tx = self.tx.clone();
                            thread::spawn(move || { let _ = tx.send(BgMsg::IsoLoaded(usb::inspect_iso(&p))); });
                        }
                    }
                });
            });

            ui.add_space(12.0);
            ui.label(RichText::new("2. Personalizar y debloatear (autounattend.xml)").size(16.0).strong());
            ui.add_space(6.0);
            card_frame(dark).show(ui, |ui| {
                ui.columns(2, |cols| {
                    cols[0].checkbox(&mut self.unattend.bypass_requirements, "Sin requisitos TPM 2.0 / Secure Boot / RAM / CPU");
                    cols[0].checkbox(&mut self.unattend.bypass_ms_account, "Omitir cuenta Microsoft (cuenta local BypassNRO)");
                    cols[0].checkbox(&mut self.unattend.skip_privacy, "Saltar preguntas de privacidad en OOBE");
                    cols[0].checkbox(&mut self.unattend.disable_telemetry, "Desactivar telemetría y apps patrocinadas");
                    cols[0].checkbox(&mut self.unattend.disable_ai_bloat, "Desactivar Copilot, Recall, Widgets y Edge 2.º plano");
                    cols[1].checkbox(&mut self.unattend.remove_bloat_apps, "Quitar bloatware preinstalado al instalar");
                    cols[1].checkbox(&mut self.unattend.gaming_performance, "Perfil Gaming (Máximo rendimiento + sin Game DVR)");
                    cols[1].checkbox(&mut self.unattend.classic_explorer, "Explorador clásico (Win10 + extensiones + Finalizar tarea)");
                    cols[1].checkbox(&mut self.unattend.copy_app_to_usb, "Copiar LapiFormateo.exe al pendrive USB");
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Usuario local automático (opcional):");
                    ui.add(egui::TextEdit::singleline(&mut self.unattend.local_user).desired_width(220.0).hint_text("Vacío = elegir al instalar"));
                });
            });
        } else {
            ui.label(RichText::new("1. Distribuciones Linux y Retro Gaming").size(16.0).strong());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for d in usb::linux_distros() {
                    card_frame(dark).show(ui, |ui| {
                        ui.set_width(245.0);
                        ui.label(RichText::new(d.name).strong().size(14.0));
                        ui.label(RichText::new(d.description).size(11.5).color(muted_color(dark)));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            pill(ui, d.category, if d.category == "Retro Gaming" { Color32::from_rgb(192, 177, 255) } else { Color32::from_rgb(125, 211, 252) });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Descargar").clicked() {
                                    let _ = util::open_shell(d.url);
                                }
                            });
                        });
                    });
                }
            });
            ui.add_space(10.0);
            card_frame(dark).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ref img) = self.linux_img {
                        ui.label(RichText::new(format!("Imagen: {} ({} · {})", img.name, img.format, util::fmt_mb(img.size))).strong());
                    } else {
                        ui.label("Elegí un archivo .iso, .img o .img.gz (Linux, Batocera, Recalbox).");
                    }
                    if ui.button("Elegir imagen").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Imagen", &["iso", "img", "gz"]).pick_file() {
                            match usb::inspect_linux_image(&p) {
                                Ok(info) => { self.set_toast(format!("Imagen cargada: {}", info.name), false); self.linux_img = Some(info); }
                                Err(e) => self.set_toast(e, true),
                            }
                        }
                    }
                });
            });
        }

        // Step 3: Shared USB Picker
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("3. Unidad USB destino (solo pendrives extraíbles)").size(16.0).strong());
            if ui.small_button("Actualizar USB").clicked() {
                let tx = self.tx.clone();
                thread::spawn(move || { let _ = tx.send(BgMsg::UsbDrives(usb::list_usb_drives())); });
            }
        });
        ui.add_space(6.0);
        if self.usb_drives.is_empty() {
            card_frame(dark).show(ui, |ui| { ui.label("No se detectaron pendrives USB conectados."); });
        } else {
            for d in self.usb_drives.clone() {
                let sel = self.selected_usb_disk == Some(d.number);
                card_frame(dark).stroke(Stroke::new(if sel { 1.6 } else { 1.0 }, if sel { accent_color(dark) } else { border_color(dark) })).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(sel, RichText::new(format!("Disco #{} · {} ({})", d.number, d.friendly_name, util::fmt_gb(d.size))).strong()).clicked() {
                            self.selected_usb_disk = Some(d.number);
                        }
                        ui.label(RichText::new(d.letters.join(", ")).color(muted_color(dark)));
                    });
                });
            }
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if self.usb_tab == UsbTab::Windows {
                if ui.button("Exportar autounattend.xml + scripts").clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        let opts = self.unattend.clone();
                        self.spawn_job("Generando autounattend.xml y scripts", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let p = usb::export_unattend(&dir, &opts, &log)?;
                            Ok(format!("Archivos exportados en {}", p.display()))
                        });
                    }
                }
                let can = self.is_admin && self.iso_info.is_some() && self.selected_usb_disk.is_some() && self.busy_label.is_none();
                if ui.add_enabled(can, egui::Button::new("Crear USB booteable Windows").fill(accent_color(dark))).clicked() {
                    let disk = self.selected_usb_disk.unwrap();
                    let iso = self.iso_info.clone().unwrap();
                    let opts = self.unattend.clone();
                    self.spawn_job("Preparando USB booteable Windows", move |tx, _| {
                        let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                        let root = usb::create_windows_usb(disk, &iso, &opts, &log)?;
                        Ok(format!("USB booteable listo en {root}"))
                    });
                }
            } else {
                let can = self.is_admin && self.linux_img.is_some() && self.selected_usb_disk.is_some() && self.busy_label.is_none();
                if ui.add_enabled(can, egui::Button::new("Grabar imagen en USB (DD)").fill(accent_color(dark))).clicked() {
                    let disk = self.selected_usb_disk.unwrap();
                    let img = self.linux_img.clone().unwrap();
                    self.spawn_job("Grabando imagen Linux/Retro en USB", move |tx, cancel| {
                        let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                        let drive = usb::flash_raw_usb(disk, &img, &log, &cancel)?;
                        Ok(format!("Imagen grabada correctamente en {drive}"))
                    });
                }
            }
        });
    }

    fn view_restore(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("Restaurar respaldo").size(26.0).strong());
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if primary_btn(ui, "Abrir respaldo (respaldo.json)").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Respaldo", &["json"]).pick_file() {
                    match backup::load_snapshot(&p) {
                        Ok(s) => { self.sel_restore.clear(); self.snapshot = Some(s); }
                        Err(e) => self.set_toast(e, true),
                    }
                }
            }
            if let Some(ref snap) = self.snapshot {
                pill(ui, &format!("{} archivos", snap.snapshot.files.len()), Color32::from_rgb(110, 231, 183));
                pill(ui, &format!("{} elementos", snap.snapshot.targets.len()), accent_color(dark));
            }
        });
        ui.add_space(10.0);
        if let Some(mut snap) = self.snapshot.clone() {
            ui.checkbox(&mut self.restore_replace, "Reemplazar archivos distintos y guardar copia anterior (.bak)");
            ui.add_space(8.0);
            for t in &snap.snapshot.targets {
                card_frame(dark).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut chk = self.sel_restore.contains(&t.id);
                        if ui.checkbox(&mut chk, "").changed() {
                            if chk { self.sel_restore.insert(t.id.clone()); } else { self.sel_restore.remove(&t.id); }
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(&t.label).strong());
                            let dst = snap.destinations.get(&t.id).map(|s| s.as_str()).unwrap_or("Sin destino elegido");
                            ui.label(RichText::new(dst).size(11.5).color(muted_color(dark)));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Cambiar destino").clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                    snap.destinations.insert(t.id.clone(), p.to_string_lossy().into_owned());
                                    self.sel_restore.insert(t.id.clone());
                                }
                            }
                            let cnt = snap.file_counts.get(&t.id).copied().unwrap_or(0);
                            pill(ui, &format!("{cnt} arch."), muted_color(dark));
                        });
                    });
                });
                ui.add_space(4.0);
            }
            self.snapshot = Some(snap.clone());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Verificar integridad SHA-256").clicked() {
                    let s = snap.clone();
                    self.spawn_job("Verificando respaldo (SHA-256)", move |tx, cancel| {
                        let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                        let errs = backup::verify_snapshot(&s, None, &log, &cancel)?;
                        Ok(format!("Verificación terminada ({errs} errores)."))
                    });
                }
                let can = !self.sel_restore.is_empty() && self.busy_label.is_none();
                if ui.add_enabled(can, egui::Button::new("Restaurar selección").fill(accent_color(dark))).clicked() {
                    let s = snap.clone();
                    let sel = self.sel_restore.clone();
                    let rep = self.restore_replace;
                    self.spawn_job("Restaurando respaldo", move |tx, cancel| {
                        let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                        let issues = backup::restore_snapshot(&s, &sel, rep, &log, &cancel)?;
                        Ok(format!("Restauración terminada ({issues} incidencias)."))
                    });
                }
            });
        } else {
            card_frame(dark).show(ui, |ui| { ui.label("Abrí un archivo respaldo.json para verificar o restaurar."); });
        }
    }

    fn view_folders(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("Carpetas de usuario").size(26.0).strong());
        ui.add_space(10.0);
        card_frame(dark).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Carpeta base en otra unidad:").strong());
                ui.add(egui::TextEdit::singleline(&mut self.folder_path).desired_width(400.0).hint_text("Ej. D:\\Usuario"));
                if ui.button("Elegir").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_folder() {
                        self.folder_path = p.to_string_lossy().into_owned();
                    }
                }
            });
        });
        ui.add_space(10.0);
        for f in self.user_folders.clone() {
            card_frame(dark).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mut chk = self.sel_folders.contains(&f.key);
                    ui.add_enabled_ui(!f.cloud, |ui| {
                        if ui.checkbox(&mut chk, "").changed() {
                            if chk { self.sel_folders.insert(f.key.clone()); } else { self.sel_folders.remove(&f.key); }
                        }
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&f.label).strong());
                        ui.label(RichText::new(f.current.to_string_lossy()).size(11.5).color(muted_color(dark)));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if f.cloud {
                            pill(ui, "OneDrive", Color32::from_rgb(252, 211, 77));
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);
        let can = !self.sel_folders.is_empty() && !self.folder_path.is_empty() && self.busy_label.is_none();
        if ui.add_enabled(can, egui::Button::new("Cambiar ubicaciones").fill(accent_color(dark))).clicked() {
            let keys: Vec<String> = self.sel_folders.iter().cloned().collect();
            let base = PathBuf::from(&self.folder_path);
            self.spawn_job("Reubicando carpetas de usuario", move |tx, cancel| {
                let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                let errs = discovery::move_user_folders(&keys, &base, &log, &cancel);
                Ok(format!("Carpetas procesadas ({errs} incidencias)."))
            });
        }
    }

    fn view_drivers(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("Controladores").size(26.0).strong());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.driver_tab, DriverTab::Asus, format!("Catálogo ASUS ({})", self.asus_drivers.len()));
            ui.selectable_value(&mut self.driver_tab, DriverTab::Updates, format!("Windows Update ({})", self.wu_drivers.len()));
            ui.selectable_value(&mut self.driver_tab, DriverTab::Offline, "Sin conexión (PnPUtil)");
        });
        ui.add_space(10.0);

        match self.driver_tab {
            DriverTab::Asus => {
                ui.horizontal(|ui| {
                    if ui.button("Abrir soporte ASUS").clicked() { let _ = util::open_shell(drivers::ASUS_PAGE); }
                    let can = !self.sel_asus.is_empty() && self.busy_label.is_none();
                    if ui.add_enabled(can, egui::Button::new("Descargar ZIP seleccionados").fill(accent_color(dark))).clicked() {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            let sel: Vec<drivers::AsusDriver> = self.asus_drivers.iter().filter(|d| self.sel_asus.contains(&d.id)).cloned().collect();
                            self.spawn_job("Descargando drivers ASUS", move |tx, cancel| {
                                let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                                let errs = drivers::download_asus(&sel, &dir, &log, &cancel);
                                Ok(format!("Drivers ASUS descargados ({errs} errores)."))
                            });
                        }
                    }
                });
                ui.add_space(8.0);
                for d in self.asus_drivers.clone() {
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut chk = self.sel_asus.contains(&d.id);
                            if ui.checkbox(&mut chk, "").changed() {
                                if chk { self.sel_asus.insert(d.id.clone()); } else { self.sel_asus.remove(&d.id); }
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&d.name).strong());
                                ui.label(RichText::new(format!("{} · v{} · {}", d.category, d.version, d.date)).size(11.5).color(muted_color(dark)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                pill(ui, &d.match_text, if d.match_text.contains("detectado") { Color32::from_rgb(110, 231, 183) } else { muted_color(dark) });
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
            DriverTab::Updates => {
                ui.horizontal(|ui| {
                    let can = self.is_admin && !self.sel_updates.is_empty() && self.busy_label.is_none();
                    if ui.add_enabled(can, egui::Button::new("Instalar selección").fill(accent_color(dark))).clicked() {
                        let sel: Vec<drivers::DriverUpdate> = self.wu_drivers.iter().filter(|u| self.sel_updates.contains(&u.id)).cloned().collect();
                        self.spawn_job("Instalando drivers de Windows Update", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let errs = drivers::apply_windows_updates(&sel, true, &log)?;
                            Ok(format!("Drivers procesados ({errs} errores)."))
                        });
                    }
                });
                ui.add_space(8.0);
                for u in self.wu_drivers.clone() {
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut chk = self.sel_updates.contains(&u.id);
                            if ui.checkbox(&mut chk, "").changed() {
                                if chk { self.sel_updates.insert(u.id.clone()); } else { self.sel_updates.remove(&u.id); }
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&u.name).strong());
                                ui.label(RichText::new(format!("{} · {}", u.provider, u.class)).size(11.5).color(muted_color(dark)));
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
            DriverTab::Offline => {
                ui.columns(2, |cols| {
                    card_frame(dark).show(&mut cols[0], |ui| {
                        ui.label(RichText::new("Exportar controladores").size(16.0).strong());
                        ui.label("Guarda todos los drivers de terceros instalados con PnPUtil.");
                        ui.add_space(8.0);
                        if ui.add_enabled(self.is_admin && self.busy_label.is_none(), egui::Button::new("Exportar drivers").fill(accent_color(dark))).clicked() {
                            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                self.spawn_job("Exportando drivers (PnPUtil)", move |tx, _| {
                                    let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                                    let out = drivers::export_drivers(&dir, &log)?;
                                    Ok(format!("Exportados en {out}"))
                                });
                            }
                        }
                    });
                    card_frame(dark).show(&mut cols[1], |ui| {
                        ui.label(RichText::new("Instalar desde carpeta INF").size(16.0).strong());
                        ui.label("Aplica los drivers compatibles desde una copia exportada.");
                        ui.add_space(8.0);
                        if ui.add_enabled(self.is_admin && self.busy_label.is_none(), egui::Button::new("Instalar desde carpeta")).clicked() {
                            if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                                self.spawn_job("Instalando drivers INF (PnPUtil)", move |tx, _| {
                                    let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                                    drivers::import_drivers(&dir, &log)?;
                                    Ok("Controladores procesados.".into())
                                });
                            }
                        }
                    });
                });
            }
        }
    }

    fn view_apps(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("Programas y librerías").size(26.0).strong());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.apps_tab, AppsTab::Catalog, format!("Catálogo ({})", downloads::catalog().len()));
            ui.selectable_value(&mut self.apps_tab, AppsTab::Runtimes, format!("Librerías y Runtimes ({})", maintenance::runtimes().len()));
            if ui.selectable_label(self.apps_tab == AppsTab::Uninstaller, "Desinstalador y Cleaner").clicked() {
                self.apps_tab = AppsTab::Uninstaller;
                if self.installed_apps.is_none() {
                    let tx = self.tx.clone();
                    thread::spawn(move || { let _ = tx.send(BgMsg::InstalledApps(maintenance::list_installed_apps())); });
                }
            }
        });
        ui.add_space(10.0);

        match self.apps_tab {
            AppsTab::Catalog => {
                let catalog = downloads::catalog();
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.app_filter).desired_width(260.0).hint_text("Buscar programas…"));
                    let can = !self.sel_apps.is_empty() && self.busy_label.is_none();
                    if ui.add_enabled(can, egui::Button::new("Descargar instaladores")).clicked() {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            let sel: Vec<downloads::AppPackage> = catalog.iter().filter(|a| self.sel_apps.contains(a.id)).cloned().collect();
                            self.spawn_job("Descargando instaladores", move |tx, cancel| {
                                let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                                let errs = downloads::process_packages(&sel, Some(&dir), false, &log, &cancel);
                                Ok(format!("Descargas finalizadas ({errs} errores)."))
                            });
                        }
                    }
                    if ui.add_enabled(can, egui::Button::new("Instalar o actualizar").fill(accent_color(dark))).clicked() {
                        let sel: Vec<downloads::AppPackage> = catalog.iter().filter(|a| self.sel_apps.contains(a.id)).cloned().collect();
                        self.spawn_job("Instalando programas", move |tx, cancel| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let errs = downloads::process_packages(&sel, None, true, &log, &cancel);
                            let _ = tx.send(BgMsg::Versions(downloads::detect_installed_versions()));
                            Ok(format!("Instalación finalizada ({errs} errores)."))
                        });
                    }
                });
                let mut groups: Vec<String> = vec!["all".into()];
                for a in &catalog {
                    if !groups.iter().any(|g| g == a.group) { groups.push(a.group.into()); }
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for g in &groups {
                        let lbl = if g == "all" { "Todos" } else { g.as_str() };
                        if ui.selectable_label(self.app_group == *g, lbl).clicked() { self.app_group = g.clone(); }
                    }
                });
                ui.add_space(8.0);
                let q = self.app_filter.to_ascii_lowercase();
                for a in &catalog {
                    if (self.app_group != "all" && self.app_group != a.group)
                        || (!q.is_empty() && !a.name.to_ascii_lowercase().contains(&q) && !a.group.to_ascii_lowercase().contains(&q))
                    {
                        continue;
                    }
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut chk = self.sel_apps.contains(a.id);
                            if ui.checkbox(&mut chk, "").changed() {
                                if chk { self.sel_apps.insert(a.id.into()); } else { self.sel_apps.remove(a.id); }
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(a.name).strong());
                                ui.label(RichText::new(format!("{} · {:?}", a.group, a.source)).size(11.5).color(muted_color(dark)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Sitio").clicked() { let _ = util::open_shell(a.page); }
                                if let Some(v) = self.app_versions.get(a.id) {
                                    if let Some(ref inst) = v.installed {
                                        pill(ui, inst, Color32::from_rgb(110, 231, 183));
                                    }
                                }
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
            AppsTab::Runtimes => {
                let rts = maintenance::runtimes();
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Pack Gaming completo").clicked() {
                        self.sel_runtimes.clear();
                        for r in &rts { if r.gaming_pack { self.sel_runtimes.insert(r.id.into()); } }
                    }
                    if ui.small_button("Todos los Visual C++").clicked() {
                        self.sel_runtimes.clear();
                        for r in &rts { if r.id.contains("VCRedist") { self.sel_runtimes.insert(r.id.into()); } }
                    }
                    if ui.add_enabled(self.is_admin && self.busy_label.is_none(), egui::Button::new("Habilitar .NET Framework 3.5")).clicked() {
                        self.spawn_job("Habilitando .NET Framework 3.5", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            maintenance::enable_netfx3(&log)
                        });
                    }
                    let can = !self.sel_runtimes.is_empty() && self.busy_label.is_none();
                    if ui.add_enabled(can, egui::Button::new("Instalar librerías seleccionadas").fill(accent_color(dark))).clicked() {
                        let sel: Vec<maintenance::RuntimePackage> = rts.iter().filter(|r| self.sel_runtimes.contains(r.id)).cloned().collect();
                        self.spawn_job("Instalando librerías y redistributables", move |tx, cancel| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let errs = maintenance::install_runtimes(&sel, &log, &cancel);
                            Ok(format!("Librerías instaladas ({errs} errores)."))
                        });
                    }
                });
                ui.add_space(8.0);
                for r in &rts {
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut chk = self.sel_runtimes.contains(r.id);
                            if ui.checkbox(&mut chk, "").changed() {
                                if chk { self.sel_runtimes.insert(r.id.into()); } else { self.sel_runtimes.remove(r.id); }
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(r.name).strong());
                                ui.label(RichText::new(r.description).size(11.5).color(muted_color(dark)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                pill(ui, r.group, accent_color(dark));
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
            AppsTab::Uninstaller => {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.installed_filter).desired_width(260.0).hint_text("Buscar programa instalado…"));
                    if ui.button("Actualizar lista").clicked() {
                        let tx = self.tx.clone();
                        thread::spawn(move || { let _ = tx.send(BgMsg::InstalledApps(maintenance::list_installed_apps())); });
                    }
                    if ui.add_enabled(self.busy_label.is_none(), egui::Button::new("Limpiar temporales y shaders").fill(accent_color(dark))).clicked() {
                        self.spawn_job("Limpiando temporales y caché de shaders", move |tx, cancel| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let (files, bytes) = maintenance::clean_temp_files(&log, &cancel);
                            Ok(format!("Limpieza lista: {files} archivos ({:.1} MB).", bytes as f64 / 1_048_576.0))
                        });
                    }
                });
                ui.add_space(8.0);
                if let Some(ref list) = self.installed_apps.clone() {
                    let q = self.installed_filter.to_ascii_lowercase();
                    for app in list.iter().filter(|a| q.is_empty() || a.name.to_ascii_lowercase().contains(&q) || a.publisher.to_ascii_lowercase().contains(&q)) {
                        card_frame(dark).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&app.name).strong());
                                    ui.label(RichText::new(format!("{} · v{} · {}", app.publisher, app.version, app.install_date)).size(11.5).color(muted_color(dark)));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.add_enabled(self.busy_label.is_none(), egui::Button::new("Desinstalar")).clicked() {
                                        let target = app.clone();
                                        self.spawn_job(&format!("Desinstalando {}", target.name), move |tx, _| {
                                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                                            maintenance::uninstall_app(&target, &log)?;
                                            let _ = tx.send(BgMsg::InstalledApps(maintenance::list_installed_apps()));
                                            Ok(format!("Desinstalador de {} finalizado.", target.name))
                                        });
                                    }
                                });
                            });
                        });
                        ui.add_space(4.0);
                    }
                } else {
                    ui.label("Cargando programas instalados…");
                }
            }
        }
    }

    fn view_windows(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("Ajustar y debloatear Windows").size(26.0).strong());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.win_tab, WinTab::Debloat, format!("Debloat y rendimiento ({})", self.debloat_rules.len()));
            ui.selectable_value(&mut self.win_tab, WinTab::Inbox, format!("Aplicaciones opcionales ({})", debloat::inbox_apps().len()));
            ui.selectable_value(&mut self.win_tab, WinTab::Tweaks, format!("Preferencias ({})", self.user_tweaks.len()));
        });
        ui.add_space(10.0);

        match self.win_tab {
            WinTab::Debloat => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Perfiles:");
                    for (preset, lbl) in [("recommended", "Recomendado"), ("gaming", "Gaming"), ("privacy", "Privacidad")] {
                        if ui.small_button(lbl).clicked() {
                            self.sel_debloat.clear();
                            for r in &self.debloat_rules {
                                if r.presets.contains(&preset) && (!r.requires_admin || self.is_admin) {
                                    self.sel_debloat.insert(r.id.into());
                                }
                            }
                        }
                    }
                    if ui.add_enabled(self.is_admin && self.busy_label.is_none(), egui::Button::new("Punto de restauración")).clicked() {
                        self.spawn_job("Creando punto de restauración", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            debloat::create_restore_point(&log)
                        });
                    }
                    let can = !self.sel_debloat.is_empty() && self.busy_label.is_none();
                    if ui.add_enabled(can, egui::Button::new("Revertir")).clicked() {
                        let ids: Vec<String> = self.sel_debloat.iter().cloned().collect();
                        self.spawn_job("Revirtiendo debloat", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let errs = debloat::run_debloat(&ids, true, &log);
                            Ok(format!("Cambios revertidos ({errs} errores)."))
                        });
                    }
                    if ui.add_enabled(can, egui::Button::new("Aplicar debloat").fill(accent_color(dark))).clicked() {
                        let ids: Vec<String> = self.sel_debloat.iter().cloned().collect();
                        self.spawn_job("Aplicando debloat y optimización", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let errs = debloat::run_debloat(&ids, false, &log);
                            Ok(format!("Debloat aplicado ({errs} errores)."))
                        });
                    }
                });
                ui.add_space(8.0);
                for r in self.debloat_rules.clone() {
                    let disabled = r.requires_admin && !self.is_admin;
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut chk = self.sel_debloat.contains(r.id);
                            ui.add_enabled_ui(!disabled, |ui| {
                                if ui.checkbox(&mut chk, "").changed() {
                                    if chk { self.sel_debloat.insert(r.id.into()); } else { self.sel_debloat.remove(r.id); }
                                }
                            });
                            ui.vertical(|ui| {
                                ui.label(RichText::new(r.label).strong());
                                ui.label(RichText::new(r.description).size(11.5).color(muted_color(dark)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                pill(ui, if r.active { "Aplicado" } else { "Por defecto" }, if r.active { Color32::from_rgb(110, 231, 183) } else { muted_color(dark) });
                                if disabled { pill(ui, "Admin", Color32::from_rgb(252, 211, 77)); }
                                pill(ui, r.group, accent_color(dark));
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
            WinTab::Inbox => {
                let can = !self.sel_inbox.is_empty() && self.busy_label.is_none();
                if ui.add_enabled(can, egui::Button::new("Desinstalar selección").fill(Color32::from_rgb(225, 29, 72))).clicked() {
                    let ids: Vec<String> = self.sel_inbox.iter().cloned().collect();
                    self.sel_inbox.clear();
                    self.spawn_job("Desinstalando apps opcionales", move |tx, _| {
                        let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                        let errs = debloat::remove_inbox_apps(&ids, &log);
                        let _ = tx.send(BgMsg::Inbox(debloat::installed_inbox_apps()));
                        Ok(format!("Aplicaciones procesadas ({errs} errores)."))
                    });
                }
                ui.add_space(8.0);
                for app in debloat::inbox_apps() {
                    let installed = self.inbox_installed.as_ref().map(|s| s.contains(&app.package.to_ascii_lowercase()));
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut chk = self.sel_inbox.contains(app.package);
                            ui.add_enabled_ui(installed != Some(false), |ui| {
                                if ui.checkbox(&mut chk, "").changed() {
                                    if chk { self.sel_inbox.insert(app.package.into()); } else { self.sel_inbox.remove(app.package); }
                                }
                            });
                            ui.vertical(|ui| {
                                ui.label(RichText::new(app.label).strong());
                                ui.label(RichText::new(app.package).size(11.5).color(muted_color(dark)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("Microsoft Store").clicked() {
                                    let _ = util::open_shell(&format!("ms-windows-store://pdp/?ProductId={}", app.store_id));
                                }
                                match installed {
                                    Some(true) => pill(ui, "Instalada", Color32::from_rgb(110, 231, 183)),
                                    Some(false) => pill(ui, "No instalada", muted_color(dark)),
                                    None => pill(ui, "Consultando…", muted_color(dark)),
                                }
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
            WinTab::Tweaks => {
                ui.horizontal(|ui| {
                    let can = !self.sel_tweaks.is_empty() && self.busy_label.is_none();
                    if ui.add_enabled(can, egui::Button::new("Revertir")).clicked() {
                        let ids: Vec<String> = self.sel_tweaks.iter().cloned().collect();
                        self.spawn_job("Revirtiendo preferencias", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let errs = debloat::apply_user_tweaks(&ids, true, &log);
                            Ok(format!("Preferencias revertidas ({errs} errores)."))
                        });
                    }
                    if ui.add_enabled(can, egui::Button::new("Aplicar ajustes").fill(accent_color(dark))).clicked() {
                        let ids: Vec<String> = self.sel_tweaks.iter().cloned().collect();
                        self.spawn_job("Aplicando preferencias", move |tx, _| {
                            let log = |m: String| { let _ = tx.send(BgMsg::Log(m)); };
                            let errs = debloat::apply_user_tweaks(&ids, false, &log);
                            Ok(format!("Preferencias aplicadas ({errs} errores)."))
                        });
                    }
                });
                ui.add_space(8.0);
                for t in self.user_tweaks.clone() {
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let mut chk = self.sel_tweaks.contains(t.id);
                            if ui.checkbox(&mut chk, "").changed() {
                                if chk { self.sel_tweaks.insert(t.id.into()); } else { self.sel_tweaks.remove(t.id); }
                            }
                            ui.vertical(|ui| {
                                ui.label(RichText::new(t.label).strong());
                                ui.label(RichText::new(t.description).size(11.5).color(muted_color(dark)));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                pill(ui, if t.active { "Activo" } else { "Sin aplicar" }, if t.active { Color32::from_rgb(110, 231, 183) } else { muted_color(dark) });
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
        }
    }

    fn view_activity(&mut self, ui: &mut egui::Ui) {
        let dark = self.dark_mode;
        ui.label(RichText::new("Actividad").size(26.0).strong());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Copiar registro").clicked() {
                ui.output_mut(|o| o.copied_text = self.logs.join("\n"));
                self.set_toast("Registro copiado al portapapeles.", false);
            }
            if ui.button("Limpiar vista").clicked() {
                self.logs.clear();
            }
        });
        ui.add_space(8.0);
        card_frame(dark).show(ui, |ui| {
            if self.logs.is_empty() {
                ui.label(RichText::new("Todavía no hay tareas registradas en esta sesión.").color(muted_color(dark)));
            } else {
                for line in &self.logs {
                    ui.label(RichText::new(line).font(FontId::monospace(12.0)));
                }
            }
        });
    }
}

fn accent_color(dark: bool) -> Color32 {
    if dark { Color32::from_rgb(169, 146, 255) } else { Color32::from_rgb(99, 66, 204) }
}

fn muted_color(dark: bool) -> Color32 {
    if dark { Color32::from_rgb(156, 162, 188) } else { Color32::from_rgb(90, 92, 118) }
}

fn border_color(dark: bool) -> Color32 {
    if dark { Color32::from_rgba_unmultiplied(255, 255, 255, 24) } else { Color32::from_rgba_unmultiplied(25, 22, 43, 28) }
}

fn card_frame(dark: bool) -> egui::Frame {
    egui::Frame::none()
        .fill(if dark { Color32::from_rgb(19, 21, 32) } else { Color32::WHITE })
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::symmetric(14.0, 10.0))
        .stroke(Stroke::new(1.0, border_color(dark)))
}

fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::none()
        .fill(Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28))
        .rounding(Rounding::same(99.0))
        .inner_margin(egui::Margin::symmetric(8.0, 2.0))
        .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 80)))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(color));
        });
}

fn primary_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(Color32::from_rgb(20, 13, 41)))
            .fill(Color32::from_rgb(186, 166, 255))
            .rounding(Rounding::same(9.0)),
    )
}

fn nav_btn(ui: &mut egui::Ui, current: &mut Page, target: Page, label: &str, badge: Option<String>, dark: bool) {
    let active = *current == target;
    let fill = if active {
        Color32::from_rgba_unmultiplied(155, 130, 255, 36)
    } else {
        Color32::TRANSPARENT
    };
    let text_color = if active {
        accent_color(dark)
    } else if dark {
        Color32::from_rgb(210, 214, 232)
    } else {
        Color32::from_rgb(45, 44, 66)
    };
    egui::Frame::none()
        .fill(fill)
        .rounding(Rounding::same(9.0))
        .inner_margin(egui::Margin::symmetric(10.0, 7.0))
        .show(ui, |ui| {
            let resp = ui.horizontal(|ui| {
                let r = ui.add(egui::Label::new(RichText::new(label).size(13.0).color(text_color).strong()).sense(egui::Sense::click()));
                if let Some(b) = badge {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        pill(ui, &b, accent_color(dark));
                    });
                }
                r
            });
            if resp.inner.clicked() || resp.response.interact(egui::Sense::click()).clicked() {
                *current = target;
            }
        });
}

fn kpi_card(ui: &mut egui::Ui, value: &str, label: &str, dark: bool) -> bool {
    let resp = card_frame(dark).show(ui, |ui| {
        ui.set_min_height(64.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(value).size(24.0).strong());
            ui.label(RichText::new(label).size(12.0).color(muted_color(dark)));
        });
    });
    resp.response.interact(egui::Sense::click()).clicked()
}

fn page_title(p: Page) -> &'static str {
    match p {
        Page::Home => "Inicio",
        Page::Backup => "Crear respaldo",
        Page::Usb => "USB booteable",
        Page::Restore => "Restaurar respaldo",
        Page::Folders => "Carpetas de usuario",
        Page::Drivers => "Controladores",
        Page::Apps => "Programas y librerías",
        Page::Windows => "Ajustar Windows",
        Page::Activity => "Actividad",
    }
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.window_rounding = Rounding::same(12.0);
    v.widgets.inactive.rounding = Rounding::same(8.0);
    v.widgets.hovered.rounding = Rounding::same(8.0);
    v.widgets.active.rounding = Rounding::same(8.0);
    ctx.set_visuals(v);
}

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(ICON_BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width: w, height: h })
}

fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(ICON_BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
    Some(ctx.load_texture("lapi_logo", color_img, egui::TextureOptions::NEAREST))
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1240.0, 820.0])
        .with_min_inner_size([900.0, 620.0])
        .with_title("LapiFormateo");
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("LapiFormateo", options, Box::new(|cc| Ok(Box::new(LapiApp::new(cc)))))
}
