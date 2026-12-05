// FARO QEMU MANAGER (C) R.Trunk 2026
// VM Detail Tabs and Hardware Controls component

// Display tab of the VM detail panel.

use crate::ui::theme::card_frame;
use crate::config::{SharedFolder, WinqAudio};

use super::offers::*;
use super::VmDetailView;

impl<'a> VmDetailView<'a> {
    /// Tab 3: Display & Graphics
    pub(super) fn show_display_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.i18n.t("tab_display"));
        ui.add_space(6.0);

        if self.vm.winq.is_some() {
            self.show_winq_display(ui);
            return;
        }
        card_frame(ui.visuals()).show(ui, |ui| {
            egui::Grid::new("vm_display_grid")
                .num_columns(2)
                .spacing([20.0, 14.0])
                .show(ui, |ui| {
                    // VGA Type
                    ui.label(egui::RichText::new(self.i18n.t("vga_type")).strong());
                    ui.horizontal(|ui| {
                        let vga_options = offered_vga_types(self.vm.arch);
                        egui::ComboBox::from_id_salt("detail_vga_combo")
                            .selected_text(&self.vm.display.vga_type)
                            .show_ui(ui, |ui| {
                                for opt in &vga_options {
                                    ui.selectable_value(
                                        &mut self.vm.display.vga_type,
                                        opt.to_string(),
                                        *opt,
                                    );
                                }
                            });
                        let hint = match self.vm.display.vga_type.as_str() {
                            "virtio-vga" => self.i18n.t("hint_vga_virtio"),
                            "std" => self.i18n.t("hint_vga_std"),
                            "qxl" => self.i18n.t("hint_vga_qxl"),
                            "cirrus" => self.i18n.t("hint_vga_cirrus"),
                            "none" => self.i18n.t("hint_vga_none"),
                            _ => "",
                        };
                        ui.label(
                            egui::RichText::new(hint)
                                .size(11.0)
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                    ui.end_row();

                    // Display Backend
                    ui.label(egui::RichText::new(self.i18n.t("backend")).strong());
                    ui.horizontal(|ui| {
                        let backend_options = ["default", "gtk", "sdl", "none"];
                        egui::ComboBox::from_id_salt("detail_display_backend_combo")
                            .selected_text(&self.vm.display.display_backend)
                            .show_ui(ui, |ui| {
                                for opt in &backend_options {
                                    ui.selectable_value(
                                        &mut self.vm.display.display_backend,
                                        opt.to_string(),
                                        *opt,
                                    );
                                }
                            });
                        let hint = match self.vm.display.display_backend.as_str() {
                            "default" => self.i18n.t("hint_display_default"),
                            "gtk" => self.i18n.t("hint_display_gtk"),
                            "sdl" => self.i18n.t("hint_display_sdl"),
                            "none" => self.i18n.t("hint_display_none"),
                            _ => "",
                        };
                        ui.label(
                            egui::RichText::new(hint)
                                .size(11.0)
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                    ui.end_row();

                    // Fullscreen
                    ui.label(egui::RichText::new(self.i18n.t("fullscreen")).strong());
                    ui.checkbox(
                        &mut self.vm.display.fullscreen,
                        self.i18n.t("fullscreen_hint"),
                    );
                    ui.end_row();
                });
        });
    }

    fn show_winq_display(&mut self, ui: &mut egui::Ui) {
        let winq = self.vm.winq.as_mut().expect("WINQ-EMU profile");
        let i18n = self.i18n;
        card_frame(ui.visuals()).show(ui, |ui| {
            ui.label("WINQ-EMU · SDL · VirGL");
            ui.horizontal(|ui| {
                ui.label(i18n.t("winq_preferred_resolution"));
                let (width, height) = winq.preferred_resolution;
                egui::ComboBox::from_id_salt("winq_preferred_resolution")
                    .selected_text(format!("{width} × {height}"))
                    .show_ui(ui, |ui| {
                        for (width, height) in [(1280, 800), (1920, 1080), (2560, 1440), (3840, 2160)] {
                            ui.selectable_value(
                                &mut winq.preferred_resolution,
                                (width, height),
                                format!("{width} × {height}"),
                            );
                        }
                    });
            });
            ui.label(i18n.t("winq_refresh"));
            ui.checkbox(&mut winq.venus, i18n.t("winq_venus"));
            ui.add_enabled_ui(winq.venus, |ui| {
                ui.horizontal(|ui| {
                    ui.label(i18n.t("winq_gpu_memory"));
                    ui.add(egui::DragValue::new(&mut winq.host_memory_gib).range(1..=16).suffix(" GiB"));
                });
            });
            ui.checkbox(&mut self.vm.display.fullscreen, i18n.t("fullscreen"));
            ui.checkbox(&mut winq.usb_tablet, i18n.t("winq_usb_tablet"));
            ui.label(i18n.t(if winq.usb_tablet {
                "winq_tablet_input"
            } else {
                "winq_captured_input"
            }));
            ui.checkbox(&mut winq.clipboard, i18n.t("winq_clipboard"));
            ui.checkbox(&mut winq.video_decode, i18n.t("winq_video_decode"));
            ui.horizontal(|ui| {
                ui.label(i18n.t("winq_audio"));
                egui::ComboBox::from_id_salt("winq_audio")
                    .selected_text(winq.audio.label())
                    .show_ui(ui, |ui| {
                        for audio in [WinqAudio::Virtio, WinqAudio::Hda, WinqAudio::Ac97, WinqAudio::Off] {
                            ui.selectable_value(&mut winq.audio, audio, audio.label());
                        }
                    });
            });
        });
        ui.add_space(8.0);
        card_frame(ui.visuals()).show(ui, |ui| {
            ui.heading(i18n.t("winq_shared_folders"));
            if ui.button(i18n.t("winq_add_shared_folder")).clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    let tag = (1..).map(|index| format!("shared{index}"))
                        .find(|tag| !winq.shared_folders.iter().any(|share| share.tag == *tag))
                        .expect("unused mount tag");
                    winq.shared_folders.push(SharedFolder { path, tag, security_model: "mapped-xattr".into() });
                }
            }
            let mut remove = None;
            for (index, share) in winq.shared_folders.iter_mut().enumerate() {
                ui.push_id(index, |ui| {
                    ui.label(share.path.display().to_string());
                    ui.horizontal(|ui| {
                        ui.label(i18n.t("winq_mount_tag"));
                        ui.text_edit_singleline(&mut share.tag);
                        egui::ComboBox::from_id_salt("security_model")
                            .selected_text(&share.security_model)
                            .show_ui(ui, |ui| {
                                for model in ["mapped-xattr", "mapped", "passthrough", "none"] {
                                    ui.selectable_value(&mut share.security_model, model.into(), model);
                                }
                            });
                        if ui.button(i18n.t("remove")).clicked() {
                            remove = Some(index);
                        }
                    });
                });
            }
            if let Some(index) = remove {
                winq.shared_folders.remove(index);
            }
        });
    }
}
