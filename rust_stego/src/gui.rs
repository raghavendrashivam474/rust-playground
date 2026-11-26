use crate::stego;
use eframe::egui::{self, Color32};
use image::{ImageBuffer, Rgba};
use std::fs;
use std::path::Path;

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([620.0, 520.0])
            .with_title("RUST_STEGO — Encrypted PNG Vault"),
        ..Default::default()
    };

    eframe::run_native(
        "RUST_STEGO",
        options,
        Box::new(|_cc| Ok(Box::new(StegoApp::new()))),
    )
}

#[derive(PartialEq)]
enum Mode {
    HideText,
    HideFile,
    Reveal,
}

struct StegoApp {
    mode: Mode,
    cover_path: String,
    output_path: String,
    secret_file_path: String,
    secret_text: String,
    password: String,
    status: String,
    revealed_preview: String,
}

impl StegoApp {
    fn new() -> Self {
        Self {
            mode: Mode::HideText,
            cover_path: "cover.png".into(),
            output_path: "secret.png".into(),
            secret_file_path: "".into(),
            secret_text: "Top secret message!".into(),
            password: "mypassword".into(),
            status: "Ready. Generate a sample cover PNG or select your own.".into(),
            revealed_preview: String::new(),
        }
    }
}

impl eframe::App for StegoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().set_visuals(egui::Visuals::dark());

        let panel_frame = egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::same(18));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new("RUST_STEGO Vault")
                            .color(Color32::from_rgb(80, 210, 255))
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Generate 800x600 Cover PNG").clicked() {
                            let img = ImageBuffer::from_fn(800, 600, |x, y| {
                                Rgba([
                                    ((x as f32 / 800.0) * 210.0 + 25.0) as u8,
                                    ((y as f32 / 600.0) * 190.0 + 35.0) as u8,
                                    (((x + y) as f32 / 1400.0) * 220.0 + 30.0) as u8,
                                    255,
                                ])
                            });
                            if img.save(&self.cover_path).is_ok() {
                                self.status = format!("Created '{}' (Capacity: ~180 KB)", self.cover_path);
                            }
                        }
                    });
                });

                ui.add_space(10.0);

                // Mode Tabs
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.mode, Mode::HideText, "1. Hide Secret Text");
                    ui.selectable_value(&mut self.mode, Mode::HideFile, "2. Hide Any File");
                    ui.selectable_value(&mut self.mode, Mode::Reveal, "3. Reveal & Extract");
                });

                ui.separator();
                ui.add_space(8.0);

                match self.mode {
                    Mode::HideText => {
                        ui.label("Cover PNG Path:");
                        ui.text_edit_singleline(&mut self.cover_path);
                        ui.label("Output Stego PNG Path:");
                        ui.text_edit_singleline(&mut self.output_path);
                        ui.label("Encryption Password:");
                        ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
                        ui.label("Secret Message:");
                        ui.add(
                            egui::TextEdit::multiline(&mut self.secret_text)
                                .desired_rows(4)
                                .desired_width(f32::INFINITY),
                        );

                        ui.add_space(8.0);
                        if ui.button("🔒 Encrypt & Hide Message").clicked() {
                            match stego::hide_text(
                                Path::new(&self.cover_path),
                                Path::new(&self.output_path),
                                &self.secret_text,
                                &self.password,
                            ) {
                                Ok(bytes) => {
                                    self.status = format!(
                                        "Success! Hid {} encrypted bytes in '{}'.",
                                        bytes, self.output_path
                                    );
                                }
                                Err(e) => self.status = format!("Error: {}", e),
                            }
                        }
                    }
                    Mode::HideFile => {
                        ui.label("Cover PNG Path:");
                        ui.text_edit_singleline(&mut self.cover_path);
                        ui.label("Secret File Path (e.g., report.pdf, keys.zip):");
                        ui.text_edit_singleline(&mut self.secret_file_path);
                        ui.label("Output Stego PNG Path:");
                        ui.text_edit_singleline(&mut self.output_path);
                        ui.label("Encryption Password:");
                        ui.add(egui::TextEdit::singleline(&mut self.password).password(true));

                        ui.add_space(8.0);
                        if ui.button("🔒 Encrypt & Hide File Inside PNG").clicked() {
                            match stego::hide_file(
                                Path::new(&self.cover_path),
                                Path::new(&self.output_path),
                                Path::new(self.secret_file_path.trim()),
                                &self.password,
                            ) {
                                Ok(bytes) => {
                                    self.status = format!(
                                        "Success! Embedded {} bytes into '{}'.",
                                        bytes, self.output_path
                                    );
                                }
                                Err(e) => self.status = format!("Error: {}", e),
                            }
                        }
                    }
                    Mode::Reveal => {
                        ui.label("Stego PNG Path to Inspect:");
                        ui.text_edit_singleline(&mut self.output_path);
                        ui.label("Decryption Password:");
                        ui.add(egui::TextEdit::singleline(&mut self.password).password(true));

                        ui.add_space(8.0);
                        if ui.button("🔓 Decrypt & Extract").clicked() {
                            match stego::reveal_payload(Path::new(&self.output_path), &self.password) {
                                Ok(payload) => {
                                    let out_name = format!("extracted_{}", payload.filename);
                                    let _ = fs::write(&out_name, &payload.data);
                                    self.status = format!(
                                        "Extracted '{}' ({} bytes) -> saved as '{}'",
                                        payload.filename,
                                        payload.data.len(),
                                        out_name
                                    );
                                    self.revealed_preview = String::from_utf8(payload.data)
                                        .unwrap_or_else(|_| "[Binary file extracted to disk]".into());
                                }
                                Err(e) => {
                                    self.status = format!("Error: {}", e);
                                    self.revealed_preview.clear();
                                }
                            }
                        }

                        if !self.revealed_preview.is_empty() {
                            ui.add_space(8.0);
                            ui.label("Extracted Preview:");
                            ui.add(
                                egui::TextEdit::multiline(&mut self.revealed_preview)
                                    .desired_rows(5)
                                    .desired_width(f32::INFINITY),
                            );
                        }
                    }
                }

                ui.add_space(12.0);
                ui.separator();
                ui.label(egui::RichText::new(&self.status).color(Color32::LIGHT_GREEN));
            });
    }
}
