// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

use gtk4::prelude::*;
use gtk4::{gdk, gio, glib, Application, ApplicationWindow, EventControllerKey};
use vte4::{Terminal, TerminalExt, TerminalExtManual};

use crate::settings::{Settings, SettingsManager};
use std::cell::RefCell;
use std::rc::Rc;
use crate::gui::update_bar;
use crate::theme;

pub fn run() {
    let settings_mgr = Rc::new(RefCell::new(SettingsManager::load_default_location()));
    let settings = settings_mgr.borrow().get().clone();

    let app = Application::builder()
        .application_id("org.tuxixi.Terminal")
        .build();

    app.connect_activate(move |app| {
        let term = Terminal::new();
        apply_settings(&term, &settings);

        // Spawn the user's shell.
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
        let argv: Vec<&str> = vec![shell.as_str()];
        let cwd = std::env::var("HOME").unwrap_or_else(|_| "/".to_string());
        let envv: Vec<&str> = vec!["TERM=xterm-256color", "COLORTERM=truecolor"];
        term.spawn_async(
            vte4::PtyFlags::DEFAULT,
            Some(&cwd),
            &argv,
            &envv,
            glib::SpawnFlags::DEFAULT,
            || {},
            -1,
            None::<&gio::Cancellable>,
            |_pid| {},
        );

        let win = ApplicationWindow::builder()
            .application(app)
            .title("TUXIXI Terminal")
            .default_width(960)
            .default_height(600)
            .build();

        // Ctrl+Shift shortcuts (capture phase, before VTE consumes them).
        let key_ctrl = EventControllerKey::new();
        key_ctrl.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let term_clone = term.clone();
        let mgr = settings_mgr.clone();
        let cur_settings = Rc::new(RefCell::new(settings.clone()));
        key_ctrl.connect_key_pressed(move |_ctrl, keyval, _keycode, state| {
            let ctrl = state.contains(gtk4::gdk::ModifierType::CONTROL_MASK);
            let shift = state.contains(gtk4::gdk::ModifierType::SHIFT_MASK);
            if !(ctrl && shift) {
                return glib::Propagation::Proceed;
            }
            match keyval {
                gdk::Key::T | gdk::Key::t => {
                    if mgr.borrow_mut().cycle_theme() {
                        *cur_settings.borrow_mut() = crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                        apply_settings(&term_clone, &cur_settings.borrow());
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::G | gdk::Key::g => {
                    if mgr.borrow_mut().toggle_glass() {
                        *cur_settings.borrow_mut() = crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::plus | gdk::Key::equal => {
                    mgr.borrow_mut().change_font_size(1);
                    *cur_settings.borrow_mut() = crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                    apply_settings(&term_clone, &cur_settings.borrow());
                    glib::Propagation::Stop
                }
                gdk::Key::minus | gdk::Key::underscore => {
                    mgr.borrow_mut().change_font_size(-1);
                    *cur_settings.borrow_mut() = crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                    apply_settings(&term_clone, &cur_settings.borrow());
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        win.add_controller(key_ctrl);

        // Update notification bar (24h cached self-check on a background thread).
        let (bar, label, copy_btn, close_btn) = update_bar::build_update_bar();
        let bar_clone1 = bar.clone();
        let bar_clone2 = bar.clone();
        copy_btn.connect_clicked(move |_| {
            let _ = std::process::Command::new("xdg-open")
                .arg("https://github.com/Tuxixi-Foundation/TUXIXI-Terminal/releases")
                .spawn();
            bar_clone1.set_visible(false);
        });
        close_btn.connect_clicked(move |_| {
            bar_clone2.set_visible(false);
        });

        // Vertical container: update bar on top, terminal below.
        let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        vbox.append(&bar);
        // Winter snow overlay (enabled via snow_mode != "off").
        let snow_on = settings.snow_mode != "off" || settings.snow_fall;
        let (overlay, _snow_area) = crate::gui::snow::wrap_with_snow_overlay(term.upcast_ref());
        overlay.set_visible(snow_on);
        vbox.append(&overlay);
        win.set_child(Some(&vbox));
        win.present();

        // Kick off the background check; when it completes, show the bar if
        // an update is available (via idle_add so we touch GTK from the main
        // thread only).
        if let Ok(exe) = std::env::current_exe() {
            use std::sync::atomic::{AtomicBool, Ordering};
            use std::sync::Arc;
            let ready = Arc::new(AtomicBool::new(false));
            let available = Arc::new(AtomicBool::new(false));
            let ready_c = ready.clone();
            let available_c = available.clone();
            std::thread::spawn(move || {
                let result = crate::update::cached_self_check(&exe);
                available_c.store(
                    matches!(result, Some(crate::update::SelfCheck::UpdateAvailable { .. })),
                    Ordering::Relaxed,
                );
                ready_c.store(true, Ordering::Relaxed);
            });
            let bar_clone = bar.clone();
            let label_clone = label.clone();
            glib::timeout_add_local(std::time::Duration::from_millis(200), move || {
                if ready.load(Ordering::Relaxed) {
                    if available.load(Ordering::Relaxed) {
                        label_clone.set_text("New version available — open Update");
                        bar_clone.set_visible(true);
                    } else {
                        bar_clone.set_visible(false);
                    }
                    glib::ControlFlow::Break
                } else {
                    glib::ControlFlow::Continue
                }
            });
        }
    });

    app.run();
}

fn apply_settings(term: &Terminal, s: &Settings) {
    // Font
    let font = gtk4::pango::FontDescription::from_string(&format!("{} {}", s.font, s.font_size));
    term.set_font(Some(&font));

    // Theme colors
    let (fg, bg) = theme::theme_colors(&s.theme);
    let fg_rgba = gtk4::gdk::RGBA::parse(&fg).unwrap_or(gtk4::gdk::RGBA::BLACK);
    let bg_rgba = gtk4::gdk::RGBA::parse(&bg).unwrap_or(gtk4::gdk::RGBA::BLACK);
    term.set_colors(Some(&fg_rgba), Some(&bg_rgba), &[]);
}
