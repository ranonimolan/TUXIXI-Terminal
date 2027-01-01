// SPDX-License-Identifier: GPL-3.0
// Copyright (c) 2026 ranonimolan-wq / TUXIXI. All rights reserved.

//! Lightweight winter snow overlay (GTK4 Cairo DrawingArea).
//!
//! Mirrors the Python `SnowCanvas`: a snowbank at the bottom of the
//! terminal plus an optional ultra-light 20 FPS snowfall. The full
//! procedural snow profile from the Python version is approximated with a
//! simple sine snowbank so the overlay stays cheap.

use gtk4::prelude::*;
use gtk4::{DrawingArea, Overlay};
use std::cell::RefCell;
use std::rc::Rc;

pub fn wrap_with_snow_overlay(term: &gtk4::Widget) -> (Overlay, DrawingArea) {
    let overlay = Overlay::new();
    overlay.set_child(Some(term));

    let area = DrawingArea::new();
    area.set_hexpand(true);
    area.set_vexpand(true);
    // The snow layer is purely decorative: it must never steal pointer
    // events, otherwise the VTE terminal underneath becomes unresponsive.
    area.set_can_target(false);
    // Transparent overlay so terminal stays visible underneath.
    overlay.add_overlay(&area);

    let state = Rc::new(RefCell::new(SnowState {
        enabled: true,
        falling: true,
        phase: 0.0,
    }));
    let state_draw = state.clone();
    area.set_draw_func(move |_da, cr, w, h| {
        let st = state_draw.borrow();
        if !st.enabled {
            return;
        }
        // Snowbank
        let base = (h as f64) * 0.12;
        cr.set_source_rgba(0.95, 0.97, 1.0, 0.85);
        cr.move_to(0.0, h as f64);
        let mut x = 0.0;
        while x <= w as f64 {
            let y = (h as f64) - base - ( (x * 0.02 + st.phase).sin() * 6.0 );
            cr.line_to(x, y);
            x += 4.0;
        }
        cr.line_to(w as f64, h as f64);
        cr.close_path();
        let _ = cr.fill();

        if st.falling {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.7);
            for i in 0..40 {
                let fx = ((i as f64 * 37.0 + st.phase * 30.0) % (w as f64)).abs();
                let fy = ((i as f64 * 13.0 + st.phase * 60.0) % (h as f64)).abs();
                cr.arc(fx, fy, 1.5, 0.0, std::f64::consts::TAU);
                let _ = cr.fill();
            }
        }
    });

    // 20 FPS animation tick when falling.
    let area_tick = area.clone();
    let state_tick = state.clone();
    gtk4::glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
        let mut st = state_tick.borrow_mut();
        if st.enabled && st.falling {
            st.phase += 0.05;
            area_tick.queue_draw();
        }
        gtk4::glib::ControlFlow::Continue
    });

    (overlay, area)
}

struct SnowState {
    enabled: bool,
    falling: bool,
    phase: f64,
}
