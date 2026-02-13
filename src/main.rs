#![windows_subsystem = "windows"]
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::thread;

struct ExternalIpApp {
    ip: String,
    status: String,
    is_fetching: bool,
    result: Arc<Mutex<Option<String>>>,
}

impl Default for ExternalIpApp {
    fn default() -> Self {
        Self {
            ip: "—".into(),
            status: "Press \"Get it!\" to fetch external IP.".into(),
            is_fetching: false,
            result: Arc::new(Mutex::new(None)),
        }
    }
}

impl eframe::App for ExternalIpApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        apply_custom_theme(ctx);

        // Check if background thread finished
        if self.is_fetching {
            if let Ok(mut guard) = self.result.lock() {
                if let Some(value) = guard.take() {
                    self.ip = value.clone();
                    self.status = if value.starts_with("Error:") {
                        "Failed to fetch external IP.".into()
                    } else {
                        "External IP fetched successfully.".into()
                    };
                    self.is_fetching = false;
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);

                ui.heading("🌐 External IP");
                ui.add_space(15.0);

                ui.group(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.label("External IP address of this computer:");
                        ui.add_space(6.0);

                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.ip)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(200.0)
                                    .interactive(false)
                                    .frame(true),
                            );

                            // Copy button on the right
                            if ui.button("📋 Copy").clicked() {
                                ctx.output_mut(|o| o.copied_text = self.ip.clone());
                                self.status = "IP copied to clipboard.".into();
                            }
                        });

                        ui.add_space(10.0);
                        ui.label(&self.status);
                    });
                });

                ui.add_space(20.0);

                ui.horizontal_centered(|ui| {
                    if ui
                        .add_enabled(!self.is_fetching, egui::Button::new("🔍 Get IP"))
                        .clicked()
                    {
                        self.is_fetching = true;
                        self.status = "Fetching external IP...".into();

                        let ctx2 = ctx.clone();
                        let result = self.result.clone();

                        thread::spawn(move || {
                            let fetched = fetch_external_ip()
                                .unwrap_or_else(|e| format!("Error: {e}"));

                            if let Ok(mut guard) = result.lock() {
                                *guard = Some(fetched);
                            }

                            ctx2.request_repaint();
                        });
                    }

                    if ui.button("❌ Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });
    }
}

fn apply_custom_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.visuals.window_rounding = 8.0.into();
    style.visuals.widgets.inactive.rounding = 6.0.into();
    style.visuals.widgets.hovered.rounding = 6.0.into();
    style.visuals.widgets.active.rounding = 6.0.into();

    // Light purple accent
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(140, 90, 200);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(160, 110, 220);
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(120, 70, 180);

    ctx.set_style(style);
}

fn fetch_external_ip() -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let resp = reqwest::blocking::get("https://api.ipify.org")?.text()?;
    Ok(resp.trim().to_string())
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([360.0, 220.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "External IP",
        options,
        Box::new(|_cc| Box::new(ExternalIpApp::default())),
    )
}