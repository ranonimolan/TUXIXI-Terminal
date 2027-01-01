// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! Minimal GTK4 split-pane helper: wraps a Terminal in a Paned on demand.

use gtk4::prelude::*;
use gtk4::{gio, glib, Orientation, Paned};
use vte4::{Terminal, TerminalExt, TerminalExtManual};

pub fn spawn_terminal(settings_font: &str, settings_font_size: i32, theme: &str) -> Terminal {
    let term = Terminal::new();
    let font = gtk4::pango::FontDescription::from_string(&format!("{} {}", settings_font, settings_font_size));
    term.set_font(Some(&font));
    let (fg, bg) = crate::theme::theme_colors(theme);
    let fg_rgba = gtk4::gdk::RGBA::parse(&fg).unwrap_or(gtk4::gdk::RGBA::BLACK);
    let bg_rgba = gtk4::gdk::RGBA::parse(&bg).unwrap_or(gtk4::gdk::RGBA::BLACK);
    term.set_colors(Some(&fg_rgba), Some(&bg_rgba), &[]);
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
    term
}

pub fn split_horizontal(existing: &Terminal, font: &str, font_size: i32, theme: &str) -> Paned {
    let paned = Paned::new(Orientation::Horizontal);
    paned.set_hexpand(true);
    paned.set_vexpand(true);
    paned.set_start_child(Some(existing));
    paned.set_end_child(Some(&spawn_terminal(font, font_size, theme)));
    paned.set_position(480);
    paned
}