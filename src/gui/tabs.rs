// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! Minimal GTK4 tab container: a Stack of VTE terminals with a tab bar.

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Orientation, Stack};
use gtk4::{gio, glib};
// use std::cell::RefCell;
// use std::rc::Rc;
use vte4::{Terminal, TerminalExt, TerminalExtManual};

pub struct TabManager {
    pub stack: Stack,
    pub tabbar: GtkBox,
    pub tabs: Vec<Tab>,
}

pub struct Tab {
    pub name: String,
    pub terminal: Terminal,
}

impl TabManager {
    pub fn new() -> Self {
        Self {
            stack: Stack::new(),
            tabbar: GtkBox::new(Orientation::Horizontal, 4),
            tabs: Vec::new(),
        }
    }

    pub fn add_tab(&mut self, font: &str, font_size: i32, theme: &str) -> usize {
        let term = Terminal::new();
        let font_desc = gtk4::pango::FontDescription::from_string(&format!("{} {}", font, font_size));
        term.set_font(Some(&font_desc));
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

        let idx = self.tabs.len();
        let name = format!("tab-{}", idx);
        let page = self.stack.add_named(&term, Some(&name));
        let _ = page;

        let btn = Button::with_label(&format!("Tab {}", idx + 1));
        let stack = self.stack.clone();
        let name_clone = name.clone();
        btn.connect_clicked(move |_| {
            stack.set_visible_child_name(&name_clone);
        });
        self.tabbar.append(&btn);

        self.tabs.push(Tab { name, terminal: term });
        self.stack.set_visible_child_name(&format!("tab-{}", idx));
        idx
    }

    pub fn close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        let tab = self.tabs.remove(idx);
        self.stack.remove(&tab.terminal);
        // Remove corresponding button
        if let Some(child) = self.tabbar.first_child() {
            let mut cur = Some(child);
            let mut i = 0;
            while let Some(w) = cur {
                if i == idx {
                    self.tabbar.remove(&w);
                    break;
                }
                cur = w.next_sibling();
                i += 1;
            }
        }
        if !self.tabs.is_empty() {
            let new_idx = idx.min(self.tabs.len() - 1);
            self.stack.set_visible_child_name(&self.tabs[new_idx].name);
        }
    }

    pub fn active_terminal(&self) -> Option<&Terminal> {
        let name = self.stack.visible_child_name()?;
        self.tabs.iter().find(|t| t.name == name).map(|t| &t.terminal)
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }
}
