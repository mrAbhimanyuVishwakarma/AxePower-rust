use crate::app::AxePowerApp;
use crate::theme::{accent_button, card_frame, elevated_card_frame, section_heading, SkinPalette};
use axepower_core::models::{PlaybackStatus, RepeatMode};
use axepower_core::services::music::lyrics::active_lyric_index;
use egui::{RichText, Ui};

fn fmt_time(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn render(app: &mut AxePowerApp, ui: &mut Ui, p: &SkinPalette) {
    section_heading(
        ui,
        p,
        "AxePower Music",
        "Local SQLite library, real-time audio decoding (MP3/FLAC/OGG/WAV/AAC), synced LRC lyrics, and LAN remote control.",
    );

    let snap = app.music_service.snapshot();
    elevated_card_frame(p, Some(p.accent)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                if let Some(ref track) = snap.current_track {
                    ui.label(RichText::new(&track.title).size(22.0).strong().color(p.text_primary));
                    ui.label(
                        RichText::new(format!("{}  •  {}", track.artist, track.album))
                            .size(13.5)
                            .color(p.text_secondary),
                    );
                } else {
                    ui.label(RichText::new("Nothing playing").size(20.0).strong().color(p.text_primary));
                    ui.label(RichText::new("Add a music folder below and click Scan Library.").size(12.5).color(p.text_muted));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("✨ Ambient Mode").clicked() {
                    app.ambient_mode_open = !app.ambient_mode_open;
                }
            });
        });
        ui.add_space(10.0);

        let mut pos = snap.position_secs as f32;
        let max_dur = (snap.duration_secs as f32).max(1.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(fmt_time(snap.position_secs)).size(11.5).color(p.text_muted));
            let sl = ui.add(egui::Slider::new(&mut pos, 0.0..=max_dur).show_value(false));
            if sl.drag_stopped() {
                app.music_service.seek(pos as f64);
            }
            ui.label(RichText::new(fmt_time(snap.duration_secs)).size(11.5).color(p.text_muted));
        });

        ui.horizontal(|ui| {
            if ui.button("⏮ Prev").clicked() {
                app.music_service.previous();
            }
            let play_lbl = if snap.status == PlaybackStatus::Playing {
                "⏸ Pause"
            } else {
                "▶ Play"
            };
            if accent_button(ui, p, play_lbl).clicked() {
                app.music_service.toggle_play_pause();
            }
            if ui.button("⏭ Next").clicked() {
                app.music_service.next();
            }
            if ui.button("⏹ Stop").clicked() {
                app.music_service.stop();
            }
            let shuf_lbl = if snap.shuffle { "🔀 Shuffle: ON" } else { "🔀 Shuffle" };
            if ui.button(shuf_lbl).clicked() {
                app.music_service.toggle_shuffle();
            }
            let rep_lbl = match snap.repeat {
                RepeatMode::Off => "🔁 Repeat: Off",
                RepeatMode::All => "🔁 Repeat: All",
                RepeatMode::One => "🔂 Repeat: One",
            };
            if ui.button(rep_lbl).clicked() {
                app.music_service.cycle_repeat();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut vol = snap.volume;
                if ui
                    .add(egui::Slider::new(&mut vol, 0.0..=1.0).text("Vol"))
                    .changed()
                {
                    app.music_service.set_volume(vol);
                }
                if ui.button(if snap.muted { "🔇" } else { "🔊" }).clicked() {
                    app.music_service.toggle_mute();
                }
            });
        });
    });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.music_folder_input)
                .hint_text("Music folder path to scan (e.g. /home/user/Music)")
                .desired_width(340.0),
        );
        if accent_button(ui, p, "Scan Folder").clicked() {
            let folder = app.music_folder_input.trim().to_string();
            if !folder.is_empty() && !app.settings.music.library_folders.contains(&folder) {
                app.settings.music.library_folders.push(folder);
                app.save_settings();
            }
            app.scan_music_library();
        }
        ui.add(
            egui::TextEdit::singleline(&mut app.music_search)
                .hint_text("Search title, artist, album...")
                .desired_width(220.0),
        );
        if ui.button("Refresh").clicked() {
            app.reload_music_tracks();
        }
    });

    ui.add_space(10.0);
    ui.columns(2, |cols| {
        card_frame(p).show(&mut cols[0], |ui| {
            ui.label(
                RichText::new(format!("Library ({} tracks)", app.music_tracks.len()))
                    .size(14.5)
                    .strong(),
            );
            let q = app.music_search.to_ascii_lowercase();
            let filtered: Vec<_> = app
                .music_tracks
                .iter()
                .filter(|t| {
                    q.is_empty()
                        || t.title.to_ascii_lowercase().contains(&q)
                        || t.artist.to_ascii_lowercase().contains(&q)
                        || t.album.to_ascii_lowercase().contains(&q)
                })
                .cloned()
                .collect();

            egui::ScrollArea::vertical()
                .id_salt("music_lib_scroll")
                .max_height(300.0)
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.label(RichText::new("No local tracks indexed yet.").color(p.text_muted));
                    } else {
                        for (i, t) in filtered.iter().enumerate() {
                            ui.horizontal(|ui| {
                                if ui.button("▶").clicked() {
                                    app.music_service.play_tracks(filtered.clone(), i);
                                }
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&t.title).strong().size(13.0));
                                    ui.label(
                                        RichText::new(format!("{} • {}", t.artist, fmt_time(t.duration_secs)))
                                            .size(11.0)
                                            .color(p.text_muted),
                                    );
                                });
                            });
                            ui.separator();
                        }
                    }
                });
        });

        card_frame(p).show(&mut cols[1], |ui| {
            ui.label(RichText::new("Queue & Synced Lyrics").size(14.5).strong());
            let q_items = app.music_service.queue_items();
            ui.label(RichText::new(format!("Up Next ({} queued)", q_items.len())).size(12.0).color(p.text_secondary));
            egui::ScrollArea::vertical()
                .id_salt("music_queue_scroll")
                .max_height(130.0)
                .show(ui, |ui| {
                    for (i, item) in q_items.iter().enumerate() {
                        let is_cur = snap.queue_index == Some(i);
                        let label = if is_cur {
                            RichText::new(format!("♫ {} — {}", item.track.artist, item.track.title))
                                .color(p.accent)
                                .strong()
                        } else {
                            RichText::new(format!("{} — {}", item.track.artist, item.track.title))
                        };
                        if ui.selectable_label(is_cur, label).clicked() {
                            app.music_service.play_index(i);
                        }
                    }
                });
            ui.separator();
            ui.label(RichText::new("Lyrics").size(12.0).color(p.text_secondary));
            if app.music_lyrics.is_empty() {
                ui.label(RichText::new("No lyrics loaded for this track.").size(12.0).color(p.text_muted));
            } else {
                let active_idx = active_lyric_index(&app.music_lyrics, snap.position_secs);
                egui::ScrollArea::vertical()
                    .id_salt("music_lyrics_scroll")
                    .max_height(130.0)
                    .show(ui, |ui| {
                        for (i, line) in app.music_lyrics.iter().enumerate() {
                            let is_active = active_idx == Some(i);
                            ui.label(
                                RichText::new(&line.text)
                                    .size(if is_active { 14.5 } else { 12.5 })
                                    .strong()
                                    .color(if is_active { p.accent } else { p.text_muted }),
                            );
                        }
                    });
            }
        });
    });
}
