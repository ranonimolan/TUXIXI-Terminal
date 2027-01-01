// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! GTK4 update notification bar: background 24h cached self-check.

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Label, Orientation};

use crate::update::cached_self_check;

pub fn build_update_bar() -> (GtkBox, Label, Button, Button) {
    let bar = GtkBox::new(Orientation::Horizontal, 8);
    bar.add_css_class("tuxixi-update-bar");
    bar.set_visible(false);

    let label = Label::new(Some(""));
    label.set_xalign(0.0);
    label.set_hexpand(true);
    label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    bar.append(&label);

    let copy_btn = Button::with_label("Update");
    bar.append(&copy_btn);

    let close_btn = Button::with_label("✕");
    bar.append(&close_btn);

    (bar, label, copy_btn, close_btn)
}

pub fn spawn_background_check() {
    // Run cached_self_check on a background thread; UI updates happen via
    // glib idle_add in the caller. Here we just prime the cache.
    std::thread::spawn(|| {
        if let Ok(exe) = std::env::current_exe() {
            let _ = cached_self_check(&exe);
        }
    });
}
