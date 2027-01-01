// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

use gtk4::prelude::*;
use gtk4::{gdk, glib, Application, ApplicationWindow, EventControllerKey};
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
        // Single source of truth: every terminal lives in the tab Stack.
        // (A second, never-shown VTE used to be spawned here, spawning a
        // stray shell process and producing the double-render artifact.)
        let tabs = Rc::new(RefCell::new(crate::gui::tabs::TabManager::new()));
        tabs.borrow_mut().add_tab(
            &settings.font,
            settings.font_size as i32,
            &settings.theme,
        );

        let win = ApplicationWindow::builder()
            .application(app)
            .title("TUXIXI Terminal")
            .default_width(960)
            .default_height(600)
            .build();

        let cur_settings = Rc::new(RefCell::new(settings.clone()));
        let cur_settings_toolbar = cur_settings.clone();

        // Ctrl+Shift shortcuts (capture phase, before VTE consumes them).
        let key_ctrl = EventControllerKey::new();
        key_ctrl.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let tabs_key = tabs.clone();
        let mgr = settings_mgr.clone();
        key_ctrl.connect_key_pressed(move |_ctrl, keyval, _keycode, state| {
            let ctrl = state.contains(gtk4::gdk::ModifierType::CONTROL_MASK);
            let shift = state.contains(gtk4::gdk::ModifierType::SHIFT_MASK);
            if !(ctrl && shift) {
                return glib::Propagation::Proceed;
            }
            match keyval {
                gdk::Key::T | gdk::Key::t => {
                    if mgr.borrow_mut().cycle_theme() {
                        *cur_settings.borrow_mut() =
                            crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                        for t in tabs_key.borrow().tabs.iter() {
                            apply_settings(&t.terminal, &cur_settings.borrow());
                        }
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::P | gdk::Key::p => {
                    // handled by second controller; swallow here
                    glib::Propagation::Proceed
                }
                gdk::Key::G | gdk::Key::g => {
                    if mgr.borrow_mut().toggle_glass() {
                        *cur_settings.borrow_mut() =
                            crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                        for t in tabs_key.borrow().tabs.iter() {
                            apply_settings(&t.terminal, &cur_settings.borrow());
                        }
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::plus | gdk::Key::equal => {
                    mgr.borrow_mut().change_font_size(1);
                    *cur_settings.borrow_mut() =
                        crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                    for t in tabs_key.borrow().tabs.iter() {
                        apply_settings(&t.terminal, &cur_settings.borrow());
                    }
                    glib::Propagation::Stop
                }
                gdk::Key::minus | gdk::Key::underscore => {
                    mgr.borrow_mut().change_font_size(-1);
                    *cur_settings.borrow_mut() =
                        crate::settings::SettingsManager::get(&mgr.borrow()).clone();
                    for t in tabs_key.borrow().tabs.iter() {
                        apply_settings(&t.terminal, &cur_settings.borrow());
                    }
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        win.add_controller(key_ctrl);

        // Update notification bar (24h cached self-check on a background thread).
        // The update is only shown if a *newer version* really exists; if the
        // local binary already matches upstream (up to date), it stays hidden.
        let (bar, label, _copy_btn, close_btn) = update_bar::build_update_bar();
        let bar_c = bar.clone();
        let label_c = label.clone();
        // background check after 2s
        let exe = std::env::current_exe().unwrap_or_default();
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let available_flag = Arc::new(AtomicBool::new(false));
        let flag_for_thread = available_flag.clone();
        glib::timeout_add_seconds_local(2, move || {
            let exe = exe.clone();
            let flag = flag_for_thread.clone();
            std::thread::spawn(move || {
                let available = matches!(
                    crate::update::cached_self_check(&exe),
                    Some(crate::update::SelfCheck::UpdateAvailable { .. })
                );
                flag.store(available, Ordering::Relaxed);
            });
            glib::ControlFlow::Break
        });
        // Only release builds should ever show the update bar; dev builds
        // never match the upstream tarball hash and would falsely claim an
        // update is available.
        let show_bar = !cfg!(debug_assertions);
        // Poll the flag on the main thread and reveal the bar when ready.
        let bar_poll = bar_c.clone();
        let label_poll = label_c.clone();
        let flag_poll = available_flag.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(500), move || {
            if show_bar && flag_poll.load(Ordering::Relaxed) {
                label_poll.set_text("◆ TUXIXI update available — run: tuxixi update");
                bar_poll.set_visible(true);
                glib::ControlFlow::Break
            } else if !show_bar {
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
        let bar_clone2 = bar.clone();
        close_btn.connect_clicked(move |_| {
            bar_clone2.set_visible(false);
        });

        // Vertical container: update bar on top, tabbed terminals below.
        let vbox = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
        vbox.append(&bar);

        // Toolbar row: new tab / split / theme studio / blur badge (mirrors Python)
        let toolbar = crate::gui::tabs::build_toolbar(
            tabs.clone(),
            settings_mgr.clone(),
            cur_settings_toolbar.clone(),
            settings.theme.clone(),
            win.clone(),
        );

        // Winter snow overlay wraps the tab stack so the snow is drawn
        // over the visible surface only.
        let stack_widget = tabs.borrow().stack.clone();
        let snow_on = crate::settings::is_snow_active(&settings.snow_mode) || settings.snow_fall;
        let (overlay, _snow_area) =
            crate::gui::snow::wrap_with_snow_overlay(stack_widget.upcast_ref());
        overlay.set_visible(snow_on);

        vbox.append(&tabs.borrow().tabbar);
        vbox.append(&toolbar);
        vbox.append(&overlay);

        win.set_child(Some(&vbox));

        // Ctrl+Shift+D opens Theme Studio.
        let key2 = gtk4::EventControllerKey::new();
        key2.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let mgr2 = settings_mgr.clone();
        let win2 = win.clone();
        key2.connect_key_pressed(move |_ctrl, keyval, _keycode, state| {
            let ctrl = state.contains(gtk4::gdk::ModifierType::CONTROL_MASK);
            let shift = state.contains(gtk4::gdk::ModifierType::SHIFT_MASK);
            if ctrl && shift && (keyval == gdk::Key::D || keyval == gdk::Key::d) {
                crate::gui::theme_studio::show(&win2, mgr2.clone(), tabs.clone());
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        win.add_controller(key2);

        win.present();
    });

    app.run();
}

pub fn apply_settings(term: &Terminal, s: &Settings) {
    // Font
    let font = gtk4::pango::FontDescription::from_string(&format!("{} {}", s.font, s.font_size));
    term.set_font(Some(&font));

    // Theme colors
    let (fg, bg) = theme::theme_colors(&s.theme);
    let fg_rgba = gtk4::gdk::RGBA::parse(&fg).unwrap_or(gtk4::gdk::RGBA::BLACK);
    let bg_rgba = gtk4::gdk::RGBA::parse(&bg).unwrap_or(gtk4::gdk::RGBA::BLACK);
    term.set_colors(Some(&fg_rgba), Some(&bg_rgba), &[]);
}