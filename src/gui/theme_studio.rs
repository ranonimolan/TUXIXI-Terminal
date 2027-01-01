// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! Theme Studio dialog: theme + font selection with live preview.

use gtk4::prelude::*;
use gtk4::{ApplicationWindow, Box as GtkBox, Button, ComboBoxText, Label, Orientation, Window};
use std::cell::RefCell;
use std::rc::Rc;

pub fn show(
    parent: &ApplicationWindow,
    settings_mgr: Rc<RefCell<crate::settings::SettingsManager>>,
    tabs: Rc<RefCell<crate::gui::tabs::TabManager>>,
) {
    let win = Window::builder()
        .title("Theme Studio")
        .default_width(360)
        .default_height(420)
        .transient_for(parent)
        .modal(true)
        .build();

    let vbox = GtkBox::new(Orientation::Vertical, 8);
    vbox.set_margin_top(8);
    vbox.set_margin_bottom(8);
    vbox.set_margin_start(8);
    vbox.set_margin_end(8);

    let preview = Label::new(Some("The quick brown fox jumps over the lazy dog"));
    preview.set_halign(gtk4::Align::Start);
    preview.add_css_class("monospace");
    vbox.append(&preview);

    // Theme selector
    let theme_combo = ComboBoxText::new();
    let themes = ["default", "dark", "light", "solarized", "gruvbox", "nord", "dracula"];
    for t in themes {
        theme_combo.append_text(t);
    }
    let cur = crate::settings::SettingsManager::get(&settings_mgr.borrow()).theme.clone();
    if let Some(pos) = themes.iter().position(|t| *t == cur) {
        theme_combo.set_active(Some(pos as u32));
    }
    vbox.append(&Label::new(Some("Theme:")));
    vbox.append(&theme_combo);

    // Font selector
    let font_combo = ComboBoxText::new();
    let fonts = ["Monospace", "DejaVu Sans Mono", "JetBrains Mono", "Fira Code", "Hack"];
    for f in fonts {
        font_combo.append_text(f);
    }
    vbox.append(&Label::new(Some("Font:")));
    vbox.append(&font_combo);

    // Font size
    let size_combo = ComboBoxText::new();
    for s in ["10", "11", "12", "13", "14", "16", "18", "20"] {
        size_combo.append_text(s);
    }
    size_combo.set_active(Some(4)); // 14
    vbox.append(&Label::new(Some("Font size:")));
    vbox.append(&size_combo);

    // Apply button: pushes changes to SettingsManager and re-applies
    // them to every live terminal tab.
    let apply = Button::with_label("Apply");
    let mgr_apply = settings_mgr.clone();
    let theme_c_apply = theme_combo.clone();
    let font_c_apply = font_combo.clone();
    let size_c_apply = size_combo.clone();
    let win_c_apply = win.clone();
    let tabs_apply = tabs.clone();
    apply.connect_clicked(move |_| {
        let mut s = crate::settings::SettingsManager::get(&mgr_apply.borrow()).clone();
        if let Some(t) = theme_c_apply.active_text() {
            s.theme = t.to_string();
        }
        if let Some(f) = font_c_apply.active_text() {
            s.font = f.to_string();
        }
        if let Some(sz) = size_c_apply.active_text() {
            if let Ok(n) = sz.parse::<u32>() {
                s.font_size = n;
            }
        }
        mgr_apply.borrow_mut().set(s);
        // Push the new theme/font to all tabs (the GUI listens to the
        // settings manager, but pushing directly makes the effect
        // immediate and independent of listener wiring).
        let snapshot = crate::settings::SettingsManager::get(&mgr_apply.borrow()).clone();
        for t in tabs_apply.borrow().tabs.iter() {
            crate::gui::app::apply_settings(&t.terminal, &snapshot);
        }
        win_c_apply.close();
    });
    vbox.append(&apply);

    let close = Button::with_label("Close");
    let w = win.clone();
    close.connect_clicked(move |_| w.close());
    vbox.append(&close);

    win.set_child(Some(&vbox));
    win.present();
}