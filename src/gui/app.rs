// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

use gtk4::prelude::*;
use gtk4::{gio, glib, Application, ApplicationWindow};
use vte4::{Terminal, TerminalExt, TerminalExtManual};

use crate::settings::{Settings, SettingsManager};
use crate::theme;

pub fn run() {
    let settings_mgr = SettingsManager::load_default_location();
    let settings = settings_mgr.get().clone();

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
        win.set_child(Some(&term));
        win.present();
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
