// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! Minimal GTK4 tab container: a Stack of VTE terminals with a tab bar.

use gtk4::prelude::*;
use gtk4::{Box as GtkBox, Button, Orientation, Stack, ApplicationWindow};
use gtk4::{gio, glib};
use std::cell::RefCell;
use std::rc::Rc;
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
        self.stack.add_named(&term, Some(&name));

        let btn = Button::with_label(&format!("Tab {}", idx + 1));
        let stack = self.stack.clone();
        let name_clone = name.clone();
        btn.connect_clicked(move |_| {
            stack.set_visible_child_name(&name_clone);
        });
        self.tabbar.append(&btn);

        self.tabs.push(Tab { name: name.clone(), terminal: term });
        self.stack.set_visible_child_name(&name);
        idx
    }

    pub fn close_tab(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        let tab = self.tabs.remove(idx);
        self.stack.remove(&tab.terminal);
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

static PANE_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn static_atomic_counter() -> usize {
    PANE_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1
}

impl Clone for TabManager {
    fn clone(&self) -> Self {
        Self {
            stack: self.stack.clone(),
            tabbar: self.tabbar.clone(),
            tabs: Vec::new(), // terminals are not cloneable; UI never clones the Vec
        }
    }
}

pub fn build_toolbar(
    tabs: Rc<RefCell<TabManager>>,
    settings_mgr: Rc<RefCell<crate::settings::SettingsManager>>,
    cur_settings: Rc<RefCell<crate::settings::Settings>>,
    theme: String,
    parent: ApplicationWindow,
) -> GtkBox {
    use gtk4::prelude::*;
    let bar = GtkBox::new(Orientation::Horizontal, 4);

    // New tab
    let add_btn = Button::with_label("+");
    add_btn.set_tooltip_text(Some("New Tab (Ctrl+Shift+Enter)"));
    let tabs_add = tabs.clone();
    let cur_add = cur_settings.clone();
    add_btn.connect_clicked(move |_| {
        let (font, size, th) = {
            let s = cur_add.borrow();
            (s.font.clone(), s.font_size as i32, s.theme.clone())
        };
        tabs_add.borrow_mut().add_tab(&font, size, &th);
    });
    bar.append(&add_btn);

    // Split pane (horizontal) of the currently visible terminal
    let split_btn = Button::with_label("◫");
    split_btn.set_tooltip_text(Some("Split pane (horizontal)"));
    let tabs_split = tabs.clone();
    let cur_split = cur_settings.clone();
    split_btn.connect_clicked(move |_| {
        let stack = tabs_split.borrow().stack.clone();
        let visible = match stack.visible_child() {
            Some(w) => w,
            None => return,
        };
        // Only split if the visible child is a Terminal (not already a Paned).
        if visible.downcast_ref::<Terminal>().is_none() {
            return;
        }
        let (font, size, th) = {
            let s = cur_split.borrow();
            (s.font.clone(), s.font_size as i32, s.theme.clone())
        };
        // remove from stack, wrap in Paned with a new terminal
        stack.remove(&visible);
        let paned = crate::gui::split::split_horizontal(
            visible.downcast_ref::<Terminal>().unwrap(),
            &font,
            size,
            &th,
        );
        let name = format!(
            "pane-{}",
            static_atomic_counter()
        );
        stack.add_named(&paned, Some(&name));
        stack.set_visible_child_name(&name);
    });
    bar.append(&split_btn);

    // Theme studio
    let studio_btn = Button::with_label("◈");
    studio_btn.set_tooltip_text(Some("Theme & Font Studio (Ctrl+Shift+P)"));
    let mgr_studio = settings_mgr.clone();
    let tabs_studio = tabs.clone();
    let parent_studio = parent.clone();
    studio_btn.connect_clicked(move |_| {
        crate::gui::theme_studio::show(&parent_studio, mgr_studio.clone(), tabs_studio.clone());
    });
    bar.append(&studio_btn);

    // Blur badge (placeholder, hidden by default)
    let blur_badge = gtk4::Label::new(Some(""));
    blur_badge.set_visible(false);
    bar.append(&blur_badge);

    let _ = theme;
    bar
}
