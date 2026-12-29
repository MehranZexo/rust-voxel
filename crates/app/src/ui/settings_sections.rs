use crate::ui::menu::neon_button;
use crate::ui::{HudState, UiAction};

fn title(text: &str) -> egui::RichText {
    egui::RichText::new(text).color(egui::Color32::from_rgb(0, 180, 255))
}

fn hint(text: &str) -> egui::RichText {
    egui::RichText::new(text)
        .small()
        .color(egui::Color32::from_rgb(150, 165, 195))
}

pub fn skin(ctx: &egui::Context, ui: &mut egui::Ui, hud: &HudState<'_>) -> UiAction {
    let mut action = UiAction::None;
    ui.collapsing(title("🧍 Player skin"), |ui| {
        let id = egui::Id::new("skin_path_settings");
        let mut path = ctx.data_mut(|d| d.get_persisted::<String>(id).unwrap_or_default());
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut path)
                    .hint_text("skins/my-skin.png")
                    .desired_width(280.0),
            );
            if neon_button(ui, "Apply", egui::Color32::from_rgb(0, 255, 220), 78.0)
                && !path.trim().is_empty()
            {
                action = UiAction::SetPlayerSkin(path.trim().to_owned());
            }
        });
        ctx.data_mut(|d| d.insert_persisted(id, path));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if let Some(tex) = hud.skin_preview {
                ui.add(egui::Image::new((tex, egui::vec2(48.0, 96.0))));
                ui.add_space(10.0);
            }
            ui.label(hint(
                "Minecraft skin PNG · 64×64\ninside the project folder",
            ));
        });
    });
    action
}

pub fn graphics(ui: &mut egui::Ui, render_distance: i32, vsync: bool, scale: f32) -> UiAction {
    let mut action = UiAction::None;
    let gray = egui::Color32::from_rgb(120, 140, 170);
    ui.collapsing(title("🖥 Graphics"), |ui| {
        ui.horizontal(|ui| {
            if neon_button(ui, "Low", gray, 68.0) {
                action = UiAction::SetPreset(0);
            }
            if neon_button(ui, "Medium", gray, 80.0) {
                action = UiAction::SetPreset(1);
            }
            if neon_button(ui, "High", gray, 68.0) {
                action = UiAction::SetPreset(2);
            }
        });
        ui.add_space(6.0);
        let mut distance = render_distance;
        if ui
            .add(egui::Slider::new(&mut distance, 2..=12).text("render distance"))
            .changed()
        {
            action = UiAction::SetRenderDistance(distance);
        }
        let mut resolution = scale;
        if ui
            .add(egui::Slider::new(&mut resolution, 0.5..=1.0).text("resolution scale"))
            .changed()
        {
            action = UiAction::SetResolutionScale(resolution);
        }
        let label = format!("VSync: {}", if vsync { "On" } else { "Off" });
        if neon_button(ui, &label, egui::Color32::from_rgb(0, 180, 255), 160.0) {
            action = UiAction::ToggleVsync;
        }
        ui.label(hint(
            "Lower resolution scale = higher FPS. Applies instantly.",
        ));
    });
    action
}

pub fn controls(ui: &mut egui::Ui, hud: &HudState<'_>) -> UiAction {
    let mut action = UiAction::None;
    ui.collapsing(title("🖱 Controls"), |ui| {
        ui.label(format!("Mouse sensitivity: {:.4}", hud.sensitivity));
        let mut sensitivity = hud.sensitivity;
        if ui
            .add(egui::Slider::new(&mut sensitivity, 0.0005..=0.0080).text("sensitivity"))
            .changed()
        {
            action = UiAction::SetSensitivity(sensitivity);
        }
        let camera = if hud.third_person {
            "Camera: Third person  (F5)"
        } else {
            "Camera: First person  (F5)"
        };
        if neon_button(ui, camera, egui::Color32::from_rgb(0, 180, 255), 260.0) {
            action = UiAction::ToggleThirdPerson;
        }
        ui.label(hint(
            "WASD move · Space jump · Shift run · Ctrl crouch\nE inventory · T chat · 1-9 hotbar",
        ));
    });
    action
}

pub fn audio(ui: &mut egui::Ui, hud: &HudState<'_>) -> UiAction {
    let mut action = UiAction::None;
    ui.collapsing(title("🔊 Audio"), |ui| {
        ui.horizontal(|ui| {
            if neon_button(
                ui,
                if hud.muted {
                    "🔇 Unmute mic"
                } else {
                    "🎤 Mute mic"
                },
                egui::Color32::from_rgb(255, 60, 120),
                140.0,
            ) {
                action = UiAction::ToggleMute;
            }
            if neon_button(
                ui,
                if hud.local_monitor {
                    "🔊 Monitor: ON"
                } else {
                    "🔈 Monitor: OFF"
                },
                egui::Color32::from_rgb(0, 255, 220),
                150.0,
            ) {
                action = UiAction::ToggleMonitor;
            }
        });
        ui.label(hint("Hold V to talk · M to mute"));
        if let Some(cap) = hud.capture {
            ui.add_space(4.0);
            ui.label(format!(
                "Input: {} Hz · {} ch   |   PTT: {}",
                cap.sample_rate,
                cap.channels,
                if hud.ptt_active { "HELD" } else { "idle" }
            ));
            ui.add(
                egui::ProgressBar::new(cap.rms.clamp(0.0, 1.0))
                    .desired_width(300.0)
                    .text(format!("level {:.3}", cap.rms)),
            );
        }
    });
    action
}

pub fn devices(ctx: &egui::Context, ui: &mut egui::Ui, hud: &HudState<'_>) -> UiAction {
    let mut action = UiAction::None;
    let _ = ctx;
    ui.collapsing(title("🎚 Audio devices"), |ui| {
        let Some(audio) = hud.audio else {
            ui.label(hint("No audio host detected."));
            return;
        };
        let input_label = if hud.selected_input.is_empty() {
            audio
                .default_input
                .clone()
                .unwrap_or_else(|| "(default)".to_string())
        } else {
            hud.selected_input.to_string()
        };
        egui::ComboBox::from_label("Microphone")
            .selected_text(input_label)
            .width(300.0)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(hud.selected_input.is_empty(), "(default)")
                    .clicked()
                {
                    action = UiAction::SelectInputDevice(String::new());
                }
                for dev in &audio.input_devices {
                    if ui
                        .selectable_label(hud.selected_input == dev, dev)
                        .clicked()
                    {
                        action = UiAction::SelectInputDevice(dev.clone());
                    }
                }
            });
        let output_label = if hud.selected_output.is_empty() {
            audio
                .default_output
                .clone()
                .unwrap_or_else(|| "(default)".to_string())
        } else {
            hud.selected_output.to_string()
        };
        egui::ComboBox::from_label("Speaker")
            .selected_text(output_label)
            .width(300.0)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(hud.selected_output.is_empty(), "(default)")
                    .clicked()
                {
                    action = UiAction::SelectOutputDevice(String::new());
                }
                for dev in &audio.output_devices {
                    if ui
                        .selectable_label(hud.selected_output == dev, dev)
                        .clicked()
                    {
                        action = UiAction::SelectOutputDevice(dev.clone());
                    }
                }
            });
        ui.label(hint("Changing a device restarts audio instantly."));
    });
    action
}
