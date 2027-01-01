// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! Lightweight Theme Studio dialog: lists available themes and applies selection.

use gtk4::prelude::*;
use gtk4::{ApplicationWindow, Button, ListBox, ListBoxRow, Orientation, ScrolledWindow, Window};
use std::rc::Rc;
use std::cell::RefCell;

pub fn show(parent: &ApplicationWindow, settings_mgr: Rc<RefCell<crate::settings::SettingsManager>>) {
    let win = Window::builder()
        .title("Theme Studio")
        .default_width(320)
        .default_height(400)
        .transient_for(parent)
        .modal(true)
        .build();

    let vbox = gtk4::Box::new(Orientation::Vertical, 8);
    let scrolled = ScrolledWindow::new();
    let list = ListBox::new();
    scrolled.set_child(Some(&list));
    scrolled.set_vexpand(true);
    vbox.append(&scrolled);

    let themes = ["default", "dark", "light", "solarized", "gruvbox", "nord", "dracula"];
    for t in themes {
        let row = ListBoxRow::new();
        let btn = Button::with_label(t);
        let mgr = settings_mgr.clone();
        let parent_win = win.clone();
        btn.connect_clicked(move |_| {
            let mut s = crate::settings::SettingsManager::get(&mgr.borrow()).clone();
            s.theme = t.to_string();
            mgr.borrow_mut().set(s);
            parent_win.close();
        });
        row.set_child(Some(&btn));
        list.append(&row);
    }

    let close = Button::with_label("Close");
    let w = win.clone();
    close.connect_clicked(move |_| w.close());
    vbox.append(&close);

    win.set_child(Some(&vbox));
    win.present();
}
