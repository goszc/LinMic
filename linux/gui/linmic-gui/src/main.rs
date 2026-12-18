mod i18n;
mod monitor;
mod tray;
use gtk::{cairo, glib, prelude::*};
use ksni::blocking::TrayMethods;
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::mpsc,
    time::Duration,
};

const ORB_SIZE: i32 = 148;
const TAU: f64 = std::f64::consts::TAU;

const CSS: &str = r#"
window { background-color: #090d12; color: #eaf4f1; }
label { color: #eaf4f1; }
.brand { font-size: 23px; font-weight: 800; color: #f6fbf9; }
.tagline { font-size: 13px; color: #adbfca; }
.card { background-color: rgba(255, 255, 255, 0.045); border: 1px solid rgba(255, 255, 255, 0.07); border-radius: 16px; padding: 12px 16px; }
.hero-card { background-image: linear-gradient(to bottom right, rgba(94, 234, 212, 0.11), rgba(255, 255, 255, 0.03)); background-color: rgba(255, 255, 255, 0.03); border: 1px solid rgba(255, 255, 255, 0.09); border-radius: 18px; padding: 12px 16px; }
.status-pill { background-color: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 999px; padding: 6px 14px 6px 9px; }
.pill-label { font-size: 11px; font-weight: 700; color: #b8ccc6; }
.hero-title { font-size: 19px; font-weight: 700; color: #f6fbf9; }
.hero-sub { font-size: 13px; color: #adbfca; }
.level-value { font-size: 23px; font-weight: 800; color: #f6fbf9; }
.orb-caption { font-size: 11px; font-weight: 700; color: #7b918d; }
.row-title { font-size: 15px; font-weight: 600; color: #eaf4f1; }
.section-title { font-size: 14px; font-weight: 700; color: #d8e7e3; }
.dim-label { font-size: 13px; color: #adbfca; }
.mono { font-family: monospace; font-size: 12px; color: #adbfca; }
.tabbar { background-color: rgba(255, 255, 255, 0.045); border: 1px solid rgba(255, 255, 255, 0.06); border-radius: 15px; padding: 4px; }
button { background-color: rgba(255, 255, 255, 0.06); background-image: none; color: #eaf4f1; border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 14px; padding: 8px 13px; font-weight: 600; min-height: 0; transition-property: background-color, border-color, color; transition-duration: 160ms; transition-timing-function: ease; }
button:hover { background-color: rgba(255, 255, 255, 0.10); }
button:active { background-color: rgba(255, 255, 255, 0.14); }
button:disabled { opacity: 0.38; }
button.tab-button { background-color: transparent; border-color: transparent; border-radius: 11px; padding: 9px 12px; font-size: 13px; color: #adbfca; }
button.tab-button:hover { background-color: rgba(255, 255, 255, 0.05); color: #eaf4f1; }
button.tab-button:checked { background-color: rgba(94, 234, 212, 0.14); border-color: rgba(94, 234, 212, 0.28); color: #eafff8; }
button.suggested-action { background-image: linear-gradient(135deg, #5eead4, #2dd4bf); background-color: #2dd4bf; color: #052d28; border-color: transparent; }
button.suggested-action:hover { background-image: linear-gradient(135deg, #7af2df, #3ee0cb); }
button.muted-action { background-image: linear-gradient(135deg, #fcd34d, #f59e0b); background-color: #fbbf24; color: #2b1c00; border-color: transparent; }
button.muted-action:hover { background-image: linear-gradient(135deg, #fde68a, #fbbf24); }
button.primary-lg { padding: 16px 20px; font-size: 16px; border-radius: 18px; }
button.ghost { background-color: transparent; border-color: rgba(255, 255, 255, 0.09); color: #b8ccc6; }
button.ghost:hover { background-color: rgba(255, 255, 255, 0.06); color: #f6fbf9; }
button.danger { background-color: rgba(251, 113, 133, 0.08); border-color: rgba(251, 113, 133, 0.22); color: #fda4af; }
button.danger:hover { background-color: rgba(251, 113, 133, 0.16); }
button.chip { background-color: rgba(255, 255, 255, 0.05); border-radius: 999px; padding: 8px 14px; font-size: 13px; }
button.chip:hover { background-color: rgba(94, 234, 212, 0.14); color: #eafff8; }
scale { padding: 4px 0; }
scale trough { background-color: rgba(255, 255, 255, 0.08); border-radius: 999px; min-height: 6px; }
scale highlight { background-color: #5eead4; background-image: linear-gradient(90deg, #2dd4bf, #5eead4); border-radius: 999px; }
scale slider { margin: -6px 0; background-color: #f6fbf9; border-radius: 999px; min-width: 18px; min-height: 18px; border: 1px solid rgba(0, 0, 0, 0.25); }
switch { background-color: rgba(255, 255, 255, 0.10); border-radius: 999px; min-width: 46px; min-height: 26px; }
switch:checked { background-color: #2dd4bf; }
switch slider { background-color: #f6fbf9; border-radius: 999px; min-width: 20px; min-height: 20px; margin: 3px; }
dropdown { background-color: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 12px; padding: 8px 12px; color: #eaf4f1; }
dropdown > button { background-color: transparent; border: none; padding: 0; }
.stat-tile { background-color: rgba(255, 255, 255, 0.04); border: 1px solid rgba(255, 255, 255, 0.06); border-radius: 16px; padding: 14px; }
.stat-label { font-size: 11px; font-weight: 700; color: #adbfca; }
.stat-value { font-size: 20px; font-weight: 700; color: #f6fbf9; }
scrolledwindow { background: transparent; }
scrolledwindow > viewport { background: transparent; }
scrollbar slider { margin: 0; background-color: rgba(255, 255, 255, 0.14); border-radius: 999px; min-width: 5px; min-height: 24px; }
"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tone {
    Mint,
    Amber,
    Sky,
    Dim,
}

fn tone_rgb(tone: Tone) -> (f64, f64, f64) {
    match tone {
        Tone::Mint => (0.369, 0.918, 0.831),
        Tone::Amber => (0.984, 0.749, 0.141),
        Tone::Sky => (0.49, 0.827, 0.988),
        Tone::Dim => (0.42, 0.50, 0.52),
    }
}

fn state_tone(state: &str, muted: bool) -> Tone {
    if muted || state == "MUTED" {
        return Tone::Amber;
    }
    match state {
        "STREAMING" => Tone::Mint,
        "CONNECTED" | "CONNECTING" | "RECONNECTING" | "PAIRING" | "DISCOVERING" => Tone::Sky,
        _ => Tone::Dim,
    }
}

fn draw_backdrop(cr: &cairo::Context, w: f64, h: f64) {
    cr.set_source_rgb(0.035, 0.051, 0.071);
    cr.rectangle(0., 0., w, h);
    let _ = cr.fill();
    let glow = cairo::RadialGradient::new(w * 0.16, h * 0.04, 0., w * 0.16, h * 0.04, w * 0.78);
    glow.add_color_stop_rgba(0.0, 0.18, 0.83, 0.71, 0.17);
    glow.add_color_stop_rgba(0.45, 0.10, 0.47, 0.44, 0.055);
    glow.add_color_stop_rgba(1.0, 0.035, 0.051, 0.071, 0.0);
    let _ = cr.set_source(&glow);
    let _ = cr.paint();
}

fn draw_orb(cr: &cairo::Context, w: f64, h: f64, value: f64, phase: f64, tone: Tone, active: bool) {
    let cx = w / 2.0;
    let cy = h / 2.0;
    let outer = w.min(h) / 2.0 - 10.0;
    let radius = outer - 16.0;
    let (r, g, b) = tone_rgb(tone);
    if active {
        let pulse = 0.5 + 0.5 * (phase * 1.6).sin();
        let halo = cairo::RadialGradient::new(cx, cy, radius * 0.45, cx, cy, outer + 6.0);
        halo.add_color_stop_rgba(0.0, r, g, b, 0.0);
        halo.add_color_stop_rgba(0.72, r, g, b, 0.05 + 0.04 * pulse);
        halo.add_color_stop_rgba(1.0, r, g, b, 0.0);
        let _ = cr.set_source(&halo);
        cr.arc(cx, cy, outer + 6.0, 0., TAU);
        let _ = cr.fill();
    }
    cr.set_source_rgba(1., 1., 1., 0.06);
    cr.set_line_width(1.0);
    cr.arc(cx, cy, outer, 0., TAU);
    let _ = cr.stroke();
    // Tick marks around the dial.
    cr.set_line_width(1.6);
    for tick in 0..60 {
        let angle = tick as f64 * TAU / 60.0;
        let major = tick % 5 == 0;
        cr.set_source_rgba(1., 1., 1., if major { 0.16 } else { 0.06 });
        let r0 = outer - if major { 5.5 } else { 3.5 };
        cr.move_to(cx + angle.cos() * r0, cy + angle.sin() * r0);
        cr.line_to(cx + angle.cos() * outer, cy + angle.sin() * outer);
        let _ = cr.stroke();
    }
    let start = 0.75 * std::f64::consts::PI;
    let sweep = 1.5 * std::f64::consts::PI;
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_source_rgba(1., 1., 1., 0.07);
    cr.set_line_width(9.0);
    cr.arc(cx, cy, radius, start, start + sweep);
    let _ = cr.stroke();
    let clamped = value.clamp(0., 1.);
    if clamped > 0.015 {
        let glow_grad =
            cairo::LinearGradient::new(cx - radius, cy - radius, cx + radius, cy + radius);
        glow_grad.add_color_stop_rgba(0.0, r, g, b, 0.24);
        glow_grad.add_color_stop_rgba(1.0, 0.45, 0.74, 0.99, 0.22);
        let _ = cr.set_source(&glow_grad);
        cr.set_line_width(22.0);
        cr.arc(cx, cy, radius, start, start + sweep * clamped);
        let _ = cr.stroke();
        let grad = cairo::LinearGradient::new(cx - radius, cy - radius, cx + radius, cy + radius);
        grad.add_color_stop_rgba(0.0, r, g, b, 1.0);
        grad.add_color_stop_rgba(0.55, 0.23, 0.86, 0.78, 1.0);
        grad.add_color_stop_rgba(1.0, 0.50, 0.76, 0.99, 1.0);
        let _ = cr.set_source(&grad);
        cr.set_line_width(9.0);
        cr.arc(cx, cy, radius, start, start + sweep * clamped);
        let _ = cr.stroke();
    }
    if active {
        cr.set_line_width(2.4);
        cr.set_source_rgba(r, g, b, 0.5);
        for k in 0..3 {
            let a = phase * 1.15 + k as f64 * TAU / 3.0;
            cr.arc(cx, cy, outer, a, a + 0.5);
            let _ = cr.stroke();
        }
    }
    let disc = cairo::RadialGradient::new(
        cx - outer * 0.28,
        cy - outer * 0.32,
        4.0,
        cx,
        cy,
        radius - 8.0,
    );
    disc.add_color_stop_rgba(0.0, 1., 1., 1., 0.085);
    disc.add_color_stop_rgba(0.55, 1., 1., 1., 0.03);
    disc.add_color_stop_rgba(1.0, 0., 0., 0., 0.06);
    let _ = cr.set_source(&disc);
    cr.arc(cx, cy, radius - 8.0, 0., TAU);
    let _ = cr.fill();
    cr.set_source_rgba(1., 1., 1., 0.055);
    cr.set_line_width(1.0);
    cr.arc(cx, cy, radius - 8.0, 0., TAU);
    let _ = cr.stroke();
}

fn draw_wave(cr: &cairo::Context, w: f64, h: f64, values: &[f32], tone: Tone) {
    let n = values.len().max(1);
    let (r, g, b) = tone_rgb(tone);
    let gap = 4.0;
    let bar_w = ((w - gap * (n as f64 - 1.0)) / n as f64).clamp(2.5, 7.0);
    let total_w = bar_w * n as f64 + gap * (n as f64 - 1.0);
    let x0 = (w - total_w) / 2.0;
    let mid = h / 2.0;
    cr.set_line_cap(cairo::LineCap::Round);
    let grad = cairo::LinearGradient::new(0., 0., 0., h);
    grad.add_color_stop_rgba(0.0, r, g, b, 0.95);
    grad.add_color_stop_rgba(1.0, r * 0.55, g * 0.8, b, 0.6);
    let _ = cr.set_source(&grad);
    for (i, &v) in values.iter().enumerate() {
        let x = x0 + i as f64 * (bar_w + gap) + bar_w / 2.0;
        let amp = (v as f64).clamp(0., 1.).sqrt();
        let half = 1.6 + amp * (h / 2.0 - 3.0);
        cr.set_line_width(bar_w);
        cr.move_to(x, mid - half);
        cr.line_to(x, mid + half);
        let _ = cr.stroke();
    }
}

fn draw_pulse(cr: &cairo::Context, w: f64, h: f64, phase: f64, tone: Tone, active: bool) {
    let cx = w / 2.0;
    let cy = h / 2.0;
    let (r, g, b) = tone_rgb(tone);
    let pulse = if active {
        0.55 + 0.45 * (phase * 2.4).sin()
    } else {
        1.0
    };
    let halo = cairo::RadialGradient::new(cx, cy, 0., cx, cy, 8.0);
    halo.add_color_stop_rgba(0.0, r, g, b, 0.42 * pulse);
    halo.add_color_stop_rgba(1.0, r, g, b, 0.0);
    let _ = cr.set_source(&halo);
    cr.arc(cx, cy, 8.0, 0., TAU);
    let _ = cr.fill();
    cr.set_source_rgba(r, g, b, 0.55 + 0.45 * pulse);
    cr.arc(cx, cy, 3.4, 0., TAU);
    let _ = cr.fill();
}

fn stat_tile(label: &str) -> (gtk::Box, gtk::Label) {
    let tile = gtk::Box::new(gtk::Orientation::Vertical, 4);
    tile.add_css_class("stat-tile");
    let name = gtk::Label::new(Some(label));
    name.add_css_class("stat-label");
    name.set_xalign(0.);
    let value = gtk::Label::new(Some("—"));
    value.add_css_class("stat-value");
    value.set_xalign(0.);
    tile.append(&name);
    tile.append(&value);
    (tile, value)
}

fn build(app: &gtk::Application) {
    let tr = i18n::tr;
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("LinMic")
        .default_width(620)
        .default_height(806)
        .build();
    window.set_size_request(490, 550);
    let css = gtk::CssProvider::new();
    css.load_from_data(CSS);
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("display"),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    // Shared animation state.
    let orb_target = Rc::new(Cell::new(0f64));
    let orb_display = Rc::new(Cell::new(0f64));
    let orb_phase = Rc::new(Cell::new(0f64));
    let orb_tone = Rc::new(Cell::new(Tone::Dim));
    let orb_active = Rc::new(Cell::new(false));
    let pulse_phase = Rc::new(Cell::new(0f64));
    let pulse_tone = Rc::new(Cell::new(Tone::Dim));
    let pulse_active = Rc::new(Cell::new(false));
    let wave_target = Rc::new(RefCell::new(vec![0f32; 32]));
    let wave_display = Rc::new(RefCell::new(vec![0f32; 32]));
    let wave_active = Rc::new(Cell::new(false));
    let wave_tone = Rc::new(Cell::new(Tone::Mint));

    let backdrop = gtk::DrawingArea::new();
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);
    backdrop.set_draw_func(|_, cr, w, h| draw_backdrop(cr, w as f64, h as f64));

    let content = gtk::Box::new(gtk::Orientation::Vertical, 11);
    content.set_margin_top(20);
    content.set_margin_bottom(16);
    content.set_margin_start(24);
    content.set_margin_end(24);

    // Header: brand + state pill.
    let header = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let brand_col = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let title = gtk::Label::new(Some("LinMic"));
    title.add_css_class("brand");
    title.set_xalign(0.);
    let tagline = gtk::Label::new(Some(&tr("Wireless microphone", "Microfone sem fio")));
    tagline.add_css_class("tagline");
    tagline.set_xalign(0.);
    brand_col.append(&title);
    brand_col.append(&tagline);
    header.append(&brand_col);
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    header.append(&spacer);
    let pill = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    pill.add_css_class("status-pill");
    pill.set_valign(gtk::Align::Center);
    let pulse = gtk::DrawingArea::new();
    pulse.set_size_request(16, 16);
    pulse.set_valign(gtk::Align::Center);
    {
        let (phase, tone, active) = (
            pulse_phase.clone(),
            pulse_tone.clone(),
            pulse_active.clone(),
        );
        pulse.set_draw_func(move |_, cr, w, h| {
            draw_pulse(
                cr,
                w as f64,
                h as f64,
                phase.get(),
                tone.get(),
                active.get(),
            )
        });
    }
    let state_pill = gtk::Label::new(Some(&tr("IDLE", "IDLE")));
    state_pill.add_css_class("pill-label");
    pill.append(&pulse);
    pill.append(&state_pill);
    header.append(&pill);
    content.append(&header);

    // Pages.
    let mic_page = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let connection_page = gtk::Box::new(gtk::Orientation::Vertical, 14);
    let health_page = gtk::Box::new(gtk::Orientation::Vertical, 14);

    // Custom segmented tabs.
    let stack = gtk::Stack::new();
    stack.set_transition_type(gtk::StackTransitionType::Crossfade);
    stack.set_transition_duration(220);
    stack.add_titled(&mic_page, Some("mic"), &tr("Microphone", "Microfone"));
    stack.add_titled(
        &connection_page,
        Some("connection"),
        &tr("Connection", "Conexão"),
    );
    stack.add_titled(
        &health_page,
        Some("health"),
        &tr("Diagnostics", "Diagnóstico"),
    );
    stack.set_vhomogeneous(false);
    let tab_bar = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    tab_bar.add_css_class("tabbar");
    let tab_mic = gtk::ToggleButton::with_label(&tr("Microphone", "Microfone"));
    let tab_conn = gtk::ToggleButton::with_label(&tr("Connection", "Conexão"));
    let tab_diag = gtk::ToggleButton::with_label(&tr("Diagnostics", "Diagnóstico"));
    for (button, name) in [
        (&tab_mic, "mic"),
        (&tab_conn, "connection"),
        (&tab_diag, "health"),
    ] {
        button.add_css_class("tab-button");
        button.set_hexpand(true);
        tab_bar.append(button);
        let st = stack.clone();
        button.connect_toggled(move |b| {
            if b.is_active() {
                st.set_visible_child_name(name);
            }
        });
    }
    tab_conn.set_group(Some(&tab_mic));
    tab_diag.set_group(Some(&tab_mic));
    tab_mic.set_active(true);
    content.append(&tab_bar);

    // Microphone page: hero card.
    let hero = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    let signal = gtk::Box::new(gtk::Orientation::Vertical, 5);
    signal.set_valign(gtk::Align::Center);
    signal.set_hexpand(true);
    hero.add_css_class("hero-card");
    let status = gtk::Label::new(Some(&tr("Connecting to daemon…", "Conectando ao daemon…")));
    status.add_css_class("hero-title");
    status.set_xalign(0.);
    status.set_wrap(true);
    let quick_metrics = gtk::Label::new(None);
    quick_metrics.add_css_class("hero-sub");
    quick_metrics.set_xalign(0.);
    quick_metrics.set_wrap(true);
    signal.append(&status);
    signal.append(&quick_metrics);
    let orb_overlay = gtk::Overlay::new();
    orb_overlay.set_halign(gtk::Align::Center);
    orb_overlay.set_size_request(ORB_SIZE, ORB_SIZE);
    orb_overlay.set_margin_top(0);
    orb_overlay.set_margin_bottom(0);
    let orb_canvas = gtk::DrawingArea::new();
    orb_canvas.set_content_width(ORB_SIZE);
    orb_canvas.set_content_height(ORB_SIZE);
    orb_canvas.set_hexpand(true);
    orb_canvas.set_vexpand(true);
    {
        let (display, phase, tone, active) = (
            orb_display.clone(),
            orb_phase.clone(),
            orb_tone.clone(),
            orb_active.clone(),
        );
        orb_canvas.set_draw_func(move |_, cr, w, h| {
            draw_orb(
                cr,
                w as f64,
                h as f64,
                display.get(),
                phase.get(),
                tone.get(),
                active.get(),
            )
        });
    }
    let orb_center = gtk::Box::new(gtk::Orientation::Vertical, 0);
    orb_center.set_halign(gtk::Align::Center);
    orb_center.set_valign(gtk::Align::Center);
    let level = gtk::Label::new(None);
    level.add_css_class("level-value");
    level.set_halign(gtk::Align::Center);
    let orb_caption = gtk::Label::new(Some("dBFS"));
    orb_caption.add_css_class("orb-caption");
    orb_caption.set_halign(gtk::Align::Center);
    orb_center.append(&level);
    orb_center.append(&orb_caption);
    orb_overlay.set_child(Some(&orb_canvas));
    orb_overlay.add_overlay(&orb_center);
    hero.append(&orb_overlay);
    let waveform = gtk::DrawingArea::new();
    waveform.set_content_height(38);
    waveform.set_hexpand(true);
    {
        let (display, tone) = (wave_display.clone(), wave_tone.clone());
        waveform.set_draw_func(move |_, cr, w, h| {
            draw_wave(cr, w as f64, h as f64, &display.borrow(), tone.get())
        });
    }
    signal.append(&waveform);
    let mute = gtk::Button::with_label(&tr("Mute microphone", "Mutar microfone"));
    mute.add_css_class("suggested-action");
    mute.set_height_request(38);
    signal.append(&mute);
    hero.append(&signal);
    mic_page.append(&hero);

    let filter = gtk::Box::new(gtk::Orientation::Vertical, 8);
    filter.add_css_class("card");
    let heading = gtk::Label::new(Some(&tr("Noise suppression", "Redução de ruído")));
    heading.add_css_class("row-title");
    heading.set_xalign(0.);
    filter.append(&heading);
    let modes = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    modes.set_homogeneous(true);
    modes.add_css_class("tabbar");
    let mut options: Vec<(&str, gtk::ToggleButton)> = Vec::new();
    for (key, label) in [
        ("off", tr("Off", "Desligada")),
        ("natural", tr("Natural", "Natural")),
        ("strong", tr("Strong", "Forte")),
    ] {
        let button = gtk::ToggleButton::with_label(&label);
        if let Some((_, first)) = options.first() {
            button.set_group(Some(first));
        }
        button.add_css_class("tab-button");
        button.set_hexpand(true);
        modes.append(&button);
        options.push((key, button));
    }
    filter.append(&modes);
    let hint = gtk::Label::new(None);
    hint.set_wrap(true);
    hint.set_xalign(0.);
    hint.add_css_class("dim-label");
    filter.append(&hint);
    mic_page.append(&filter);

    // Monitor card.
    let monitor_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    monitor_card.add_css_class("card");
    let monitor_head = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let monitor_title = gtk::Label::new(Some(&tr("Hear my microphone", "Ouvir meu microfone")));
    monitor_title.add_css_class("row-title");
    monitor_title.set_xalign(0.);
    monitor_title.set_hexpand(true);
    let listen = gtk::Switch::new();
    listen.set_valign(gtk::Align::Center);
    listen.set_active(false);
    monitor_head.append(&monitor_title);
    monitor_head.append(&listen);
    monitor_card.append(&monitor_head);
    let monitor_note = gtk::Label::new(Some(&tr(
        "Use headphones to avoid feedback. Plays through the default PC output. Pauses while disconnected; off when the interface exits.",
        "Use fones para evitar microfonia. Reproduz na saída padrão do PC. Pausa ao desconectar; desliga ao encerrar a interface.",
    )));
    monitor_note.set_wrap(true);
    monitor_note.set_xalign(0.);
    monitor_note.add_css_class("dim-label");
    monitor_card.append(&monitor_note);
    let monitor_volume_label =
        gtk::Label::new(Some(&tr("Monitor volume (%)", "Volume do retorno (%)")));
    monitor_volume_label.add_css_class("dim-label");
    monitor_volume_label.set_xalign(0.);
    monitor_card.append(&monitor_volume_label);
    let monitor_volume = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0., 100., 1.);
    monitor_volume.set_value(25.);
    monitor_volume.set_draw_value(true);
    monitor_volume.set_sensitive(false);
    monitor_card.append(&monitor_volume);
    let monitor_status = gtk::Label::new(None);
    monitor_status.set_wrap(true);
    monitor_status.set_xalign(0.);
    monitor_status.add_css_class("dim-label");
    monitor_card.append(&monitor_status);
    monitor_note.set_visible(false);
    monitor_volume_label.set_visible(false);
    monitor_volume.set_visible(false);
    monitor_status.set_visible(false);
    listen.connect_active_notify(move |b| {
        monitor_note.set_visible(b.is_active());
        monitor_volume_label.set_visible(b.is_active());
    });

    // Gain card.
    let gain_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    gain_card.add_css_class("card");
    let gain_label = gtk::Label::new(Some(&tr("Receive gain (dB)", "Ganho de recepção (dB)")));
    gain_label.add_css_class("row-title");
    gain_label.set_xalign(0.);
    gain_card.append(&gain_label);
    let gain = gtk::Scale::with_range(gtk::Orientation::Horizontal, -60., 24., 1.);
    gain.set_value(0.);
    gain.set_draw_value(true);
    gain.set_digits(0);
    gain_card.append(&gain);
    let presets = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    for (label, value) in [("0 dB", 0.), ("+6 dB", 6.), ("+12 dB", 12.)] {
        let button = gtk::Button::with_label(label);
        button.add_css_class("chip");
        button.set_hexpand(true);
        let slider = gain.clone();
        button.connect_clicked(move |_| slider.set_value(value));
        presets.append(&button);
    }
    gain_card.append(&presets);
    mic_page.append(&gain_card);
    mic_page.append(&monitor_card);

    // Connection page.
    let pair_card = gtk::Box::new(gtk::Orientation::Vertical, 12);
    pair_card.add_css_class("hero-card");
    let pair_hint = gtk::Label::new(Some(&tr(
        "Open LinMic on your phone, then enter the pairing code shown here.",
        "Abra o LinMic no celular e digite o código de pareamento exibido aqui.",
    )));
    pair_hint.set_wrap(true);
    pair_hint.set_xalign(0.);
    pair_hint.add_css_class("dim-label");
    let pair = gtk::Button::with_label(&tr("Pair a phone", "Parear telefone"));
    pair.add_css_class("suggested-action");
    pair.add_css_class("primary-lg");
    pair.set_height_request(52);
    pair_card.append(&pair_hint);
    pair_card.append(&pair);
    connection_page.append(&pair_card);
    let devices_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    devices_card.add_css_class("card");
    let devices = gtk::Button::with_label(&tr("Paired devices", "Dispositivos pareados"));
    devices.add_css_class("ghost");
    devices.add_css_class("primary-lg");
    devices_card.append(&devices);
    connection_page.append(&devices_card);

    // Diagnostics page.
    let stats_card = gtk::Box::new(gtk::Orientation::Vertical, 14);
    stats_card.add_css_class("card");
    let stats_title = gtk::Label::new(Some(&tr("Diagnostics", "Diagnóstico")));
    stats_title.add_css_class("section-title");
    stats_title.set_xalign(0.);
    let grid = gtk::Grid::new();
    grid.set_column_homogeneous(true);
    grid.set_column_spacing(10);
    grid.set_row_spacing(10);
    let (t_lat, metric_latency) = stat_tile(&tr("Estimated latency", "Latência estimada"));
    let (t_jit, metric_jitter) = stat_tile(&tr("Jitter", "Jitter"));
    let (t_loss, metric_loss) = stat_tile(&tr("Loss", "Perda"));
    let (t_buf, metric_buffer) = stat_tile(&tr("Buffer", "Buffer"));
    let (t_rms, metric_rms) = stat_tile("RMS");
    let (t_peak, metric_peak) = stat_tile(&tr("Peak", "Pico"));
    grid.attach(&t_lat, 0, 0, 1, 1);
    grid.attach(&t_jit, 1, 0, 1, 1);
    grid.attach(&t_loss, 2, 0, 1, 1);
    grid.attach(&t_buf, 0, 1, 1, 1);
    grid.attach(&t_rms, 1, 1, 1, 1);
    grid.attach(&t_peak, 2, 1, 1, 1);
    let metrics = gtk::Label::new(None);
    metrics.set_xalign(0.);
    metrics.set_wrap(true);
    metrics.set_selectable(true);
    metrics.add_css_class("mono");
    stats_card.append(&stats_title);
    stats_card.append(&grid);
    stats_card.append(&metrics);
    health_page.append(&stats_card);
    let lang_card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    lang_card.add_css_class("card");
    let language_label = gtk::Label::new(Some(&tr("Language", "Idioma")));
    language_label.add_css_class("section-title");
    language_label.set_xalign(0.);
    lang_card.append(&language_label);
    let languages = gtk::DropDown::from_strings(&[
        "Português (Brasil)",
        "English",
        "Español",
        "Русский",
        "简体中文",
        "日本語",
    ]);
    languages.set_selected(
        i18n::LANGUAGES
            .iter()
            .position(|v| *v == i18n::language())
            .unwrap_or(1) as u32,
    );
    let weak = window.downgrade();
    languages.connect_selected_notify(move |list| {
        if let Some(code) = i18n::LANGUAGES.get(list.selected() as usize) {
            if let Err(e) = linmic_common::private_write(
                &linmic_common::config_path().with_file_name("ui-language"),
                code.as_bytes(),
            ) {
                eprintln!("Language preference: {e}");
                return;
            }
            if let Some(window) = weak.upgrade() {
                let dialog = gtk::MessageDialog::builder()
                    .transient_for(&window)
                    .modal(true)
                    .buttons(gtk::ButtonsType::Close)
                    .text(i18n::tr(
                        "Restart the interface to apply the language.",
                        "Reinicie a interface para aplicar o idioma.",
                    ))
                    .build();
                dialog.connect_response(|d, _| d.close());
                dialog.present();
            }
        }
    });
    lang_card.append(&languages);
    health_page.append(&lang_card);
    let note = gtk::Label::new(Some(&tr(
        "Closing this window keeps the microphone running. Configure global shortcuts with linmic toggle-mute.",
        "Fechar esta janela mantém o microfone ativo. Configure atalhos globais com linmic toggle-mute.",
    )));
    note.set_wrap(true);
    note.set_xalign(0.);
    note.add_css_class("dim-label");
    note.set_margin_start(4);
    note.set_margin_end(4);
    health_page.append(&note);

    let scroll = gtk::ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scroll.set_child(Some(&stack));
    scroll.set_min_content_height(200);
    content.append(&scroll);
    let disconnect = gtk::Button::with_label(&tr("Disconnect", "Desconectar"));
    disconnect.add_css_class("ghost");
    disconnect.add_css_class("danger");
    content.append(&disconnect);

    let root = gtk::Overlay::new();
    root.set_child(Some(&backdrop));
    root.add_overlay(&content);
    window.set_child(Some(&root));

    // Backend worker thread.
    let (tx, rx) = mpsc::channel::<Value>();
    let (window_tx, window_rx) = mpsc::channel();
    let tray = tray::Tray {
        commands: tx.clone(),
        windows: window_tx,
        muted: false,
    }
    .spawn()
    .ok();
    if tray.is_some() {
        window.connect_close_request(|w| {
            w.hide();
            glib::Propagation::Stop
        });
    }
    let application = app.downgrade();
    let mut last_state = String::new();
    let mut last_mute = None;
    let (events_tx, events_rx) = mpsc::sync_channel::<(String, Value)>(8);
    std::thread::spawn(move || {
        let mut monitor = monitor::Monitor::default();
        monitor.volume = 0.25;
        let mut source = String::new();
        let mut link_active = false;
        let mut monitor_enabled = false;
        let mut volume_dirty = false;
        let mut monitor_error = String::new();
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(v) => {
                    let kind = v["type"].as_str().unwrap_or("").to_owned();
                    let response = if kind == "monitor" {
                        monitor_error.clear();
                        monitor_enabled = v["enabled"].as_bool() == Some(true);
                        let result = if monitor_enabled && link_active && !source.is_empty() {
                            monitor.start(&source)
                        } else {
                            monitor.stop();
                            Ok(())
                        };
                        volume_dirty = true;
                        match result {
                            Ok(()) => {
                                json!({"monitor_active":monitor.running(),"monitor_enabled":monitor_enabled})
                            }
                            Err(e) => {
                                monitor_error = e.to_string();
                                json!({"monitor_error":monitor_error,"monitor_active":false,"monitor_enabled":monitor_enabled})
                            }
                        }
                    } else if kind == "monitor-volume" {
                        monitor.volume = v["value"].as_f64().unwrap_or(0.25).clamp(0., 1.);
                        volume_dirty = true;
                        json!({"monitor_active":monitor.running()})
                    } else {
                        linmic_ipc::request(v).unwrap_or_else(|e| json!({"error":e.to_string()}))
                    };
                    if events_tx.send((kind, response)).is_err() {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    let mut response = linmic_ipc::request(json!({"type":"status"}))
                        .unwrap_or_else(|e| json!({"error":e.to_string()}));
                    source = response["node_name"].as_str().unwrap_or("").to_owned();
                    let state = response["state"].as_str().unwrap_or("");
                    let was_active = link_active;
                    link_active =
                        matches!(state, "STREAMING" | "MUTED" | "CONNECTED" | "RECONNECTING");
                    if monitor_enabled && link_active && !was_active && !source.is_empty() {
                        monitor_error.clear();
                        if let Err(e) = monitor.start(&source) {
                            monitor_error = e.to_string();
                        }
                    } else if !monitor_enabled || !link_active {
                        monitor.stop();
                    }
                    if monitor.running() && volume_dirty {
                        match monitor.apply_volume() {
                            Ok(()) => {
                                volume_dirty = !monitor.volume_ready();
                            }
                            Err(e) => {
                                monitor.stop();
                                monitor_error = e.to_string();
                            }
                        }
                    }
                    response["monitor_active"] = json!(monitor.running());
                    response["monitor_enabled"] = json!(monitor_enabled);
                    if !monitor_error.is_empty() {
                        response["monitor_error"] = json!(monitor_error);
                    }
                    if let Err(mpsc::TrySendError::Disconnected(_)) =
                        events_tx.try_send(("status".into(), response))
                    {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    modes.set_sensitive(false);
    for &(key, ref button) in &options {
        let sender = tx.clone();
        button.connect_clicked(move |b| {
            if b.is_active() {
                let _ = sender.send(json!({"type":"config-set","key":"denoise","value":key}));
            }
        });
    }
    let monitor_updating = Rc::new(Cell::new(false));
    let mu = monitor_updating.clone();
    let t = tx.clone();
    listen.connect_state_set(move |_, active| {
        if !mu.get() {
            let _ = t.send(json!({"type":"monitor","enabled":active}));
        }
        glib::Propagation::Proceed
    });
    let t = tx.clone();
    monitor_volume.connect_value_changed(move |slider| {
        let _ = t.send(json!({"type":"monitor-volume","value":slider.value()/100.}));
    });
    let t = tx.clone();
    mute.connect_clicked(move |_| {
        let _ = t.send(json!({"type":"toggle-mute"}));
    });
    let t = tx.clone();
    disconnect.connect_clicked(move |_| {
        let _ = t.send(json!({"type":"disconnect"}));
    });
    let t = tx.clone();
    pair.connect_clicked(move |_| {
        let _ = t.send(json!({"type":"pair"}));
    });
    let t = tx.clone();
    devices.connect_clicked(move |_| {
        let _ = t.send(json!({"type":"devices"}));
    });
    let updating = Rc::new(RefCell::new(false));
    let pending_gain: Rc<RefCell<Option<(f64, std::time::Instant)>>> = Rc::new(RefCell::new(None));
    let u = updating.clone();
    let pg = pending_gain.clone();
    gain.connect_value_changed(move |slider| {
        if !*u.borrow() {
            *pg.borrow_mut() = Some((slider.value().round(), std::time::Instant::now()));
        }
    });
    let pair_dialog: Rc<RefCell<Option<(u64, gtk::Window)>>> = Rc::new(RefCell::new(None));
    let pair_generation = Rc::new(RefCell::new(0u64));

    // Animation timer (very light when idle: nothing is redrawn unless needed).
    {
        let (orb_display, orb_target, orb_phase, orb_active) = (
            orb_display.clone(),
            orb_target.clone(),
            orb_phase.clone(),
            orb_active.clone(),
        );
        let (pulse_phase, pulse_active, pulse) =
            (pulse_phase.clone(), pulse_active.clone(), pulse.clone());
        let (wave_display, wave_target, wave_active, waveform) = (
            wave_display.clone(),
            wave_target.clone(),
            wave_active.clone(),
            waveform.clone(),
        );
        let orb_canvas = orb_canvas.clone();
        glib::timeout_add_local(Duration::from_millis(50), move || {
            if !pulse.is_mapped() {
                return glib::ControlFlow::Continue;
            }
            let display = orb_display.get();
            let target = orb_target.get();
            let orb_on = orb_active.get();
            if orb_on || (target - display).abs() > 0.001 || display > 0.001 {
                orb_phase.set(orb_phase.get() + 0.03);
                orb_display.set(display + (target - display) * 0.16);
                orb_canvas.queue_draw();
            }
            let p_on = pulse_active.get();
            if p_on {
                pulse_phase.set(pulse_phase.get() + 0.055);
                pulse.queue_draw();
            }
            let mut dirty = false;
            {
                if !waveform.is_mapped() {
                    return glib::ControlFlow::Continue;
                }
                let mut wd = wave_display.borrow_mut();
                let wt = wave_target.borrow();
                for (d, t) in wd.iter_mut().zip(wt.iter()) {
                    let diff = *t - *d;
                    if diff.abs() > 0.0004 {
                        *d += diff * 0.22;
                        dirty = true;
                    }
                }
            }
            if wave_active.get() {
                dirty = true;
            }
            if dirty {
                waveform.queue_draw();
            }
            glib::ControlFlow::Continue
        });
    }

    let weak = window.downgrade();
    glib::timeout_add_local(Duration::from_millis(100), move || {
        let Some(window) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let pending = pending_gain.borrow().as_ref().copied();
        if let Some((value, at)) = pending {
            if at.elapsed() >= Duration::from_millis(350) {
                pending_gain.borrow_mut().take();
                let _ = tx.send(
                    json!({"type":"config-set","key":"gain-db","value":format!("{:.0}", value)}),
                );
            }
        }
        while let Ok(action) = window_rx.try_recv() {
            if action == "open" {
                window.present();
            } else if let Some(app) = application.upgrade() {
                app.quit();
                return glib::ControlFlow::Break;
            }
        }
        while let Ok((kind, v)) = events_rx.try_recv() {
            if let Some(enabled) = v["monitor_enabled"].as_bool() {
                monitor_updating.set(true);
                listen.set_active(enabled);
                monitor_updating.set(false);
            }
            if let Some(active) = v["monitor_active"].as_bool() {
                monitor_volume.set_sensitive(active);
            }
            if let Some(error) = v["monitor_error"].as_str() {
                monitor_status.set_text(&format!(
                    "{}: {error}",
                    tr("Monitor unavailable", "Retorno indisponível")
                ));
            } else if v["monitor_active"].as_bool() == Some(true) {
                monitor_status.set_text(&tr("Local monitoring active", "Retorno local ativo"));
            } else {
                monitor_status.set_text("");
            }
            monitor_volume.set_visible(listen.is_active());
            monitor_status.set_visible(!monitor_status.text().is_empty());
            if let Some(error) = v.get("error").and_then(Value::as_str) {
                modes.set_sensitive(false);
                quick_metrics.set_text("");
                level.set_text("—");
                mute.set_sensitive(false);
                listen.set_sensitive(false);
                status.set_text(&format!(
                    "{}: {error}",
                    tr("Daemon unavailable", "Daemon indisponível")
                ));
                state_pill.set_text(&tr("ERROR", "ERROR"));
                pulse_tone.set(Tone::Amber);
                pulse_active.set(false);
                pulse.queue_draw();
                orb_tone.set(Tone::Dim);
                orb_active.set(false);
                orb_target.set(0.);
                wave_active.set(false);
                continue;
            }
            if kind == "pair" {
                let generation = {
                    let mut g = pair_generation.borrow_mut();
                    *g += 1;
                    *g
                };
                let old = pair_dialog.borrow_mut().take();
                if let Some((_, old)) = old {
                    old.close();
                }
                let dialog = gtk::Window::builder()
                    .transient_for(&window)
                    .modal(true)
                    .title(tr("Pair a phone", "Parear telefone"))
                    .default_width(380)
                    .resizable(false)
                    .build();
                let box_ = gtk::Box::new(gtk::Orientation::Vertical, 20);
                box_.set_margin_top(28);
                box_.set_margin_bottom(28);
                box_.set_margin_start(28);
                box_.set_margin_end(28);
                let instruction = gtk::Label::new(Some(&tr(
                    "Enter this code in LinMic on your phone",
                    "Digite este código no LinMic do celular",
                )));
                instruction.set_wrap(true);
                box_.append(&instruction);
                let code = gtk::Label::new(None);
                let digits = v["code"].as_str().unwrap_or("------");
                code.set_markup(&format!(
                    "<span size=\"34000\" weight=\"bold\">{} {}</span>",
                    &digits[..3],
                    &digits[3..]
                ));
                code.set_selectable(true);
                box_.append(&code);
                let countdown = gtk::Label::new(Some(&tr(
                    "Valid for 2 minutes · one use",
                    "Válido por 2 minutos · uso único",
                )));
                countdown.add_css_class("dim-label");
                box_.append(&countdown);
                let close = gtk::Button::with_label(&tr("Close", "Fechar"));
                close.add_css_class("ghost");
                let weak = dialog.downgrade();
                close.connect_clicked(move |_| {
                    if let Some(w) = weak.upgrade() {
                        w.close();
                    }
                });
                box_.append(&close);
                let commands = tx.clone();
                let current = pair_dialog.clone();
                dialog.connect_close_request(move |_| {
                    let is_current = current
                        .borrow()
                        .as_ref()
                        .is_some_and(|(g, _)| *g == generation);
                    if is_current {
                        *current.borrow_mut() = None;
                        let _ = commands.send(json!({"type":"pair-cancel"}));
                    }
                    glib::Propagation::Proceed
                });
                *pair_dialog.borrow_mut() = Some((generation, dialog.clone()));
                let weak = dialog.downgrade();
                let started = std::time::Instant::now();
                glib::timeout_add_local(Duration::from_secs(1), move || {
                    if weak.upgrade().is_none() {
                        return glib::ControlFlow::Break;
                    }
                    let left = 120u64.saturating_sub(started.elapsed().as_secs());
                    countdown.set_text(&if left == 0 {
                        tr(
                            "Expired. Generate a new code.",
                            "Expirou. Gere um novo código.",
                        )
                    } else {
                        format!("{}: {} s", tr("Expires in", "Expira em"), left)
                    });
                    if left == 0 {
                        code.set_text("— — —");
                        glib::ControlFlow::Break
                    } else {
                        glib::ControlFlow::Continue
                    }
                });
                dialog.set_child(Some(&box_));
                dialog.present();
            } else if kind == "devices" {
                let dialog = gtk::Window::builder()
                    .transient_for(&window)
                    .modal(true)
                    .title(tr("Paired devices", "Dispositivos pareados"))
                    .default_width(360)
                    .build();
                let list = gtk::Box::new(gtk::Orientation::Vertical, 10);
                list.set_margin_top(20);
                list.set_margin_bottom(20);
                list.set_margin_start(20);
                list.set_margin_end(20);
                if let Some(devices) = v["devices"].as_array() {
                    for device in devices {
                        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
                        let name = gtk::Label::new(device["name"].as_str());
                        name.set_xalign(0.);
                        name.set_hexpand(true);
                        row.append(&name);
                        let forget = gtk::Button::with_label(&tr("Forget", "Esquecer"));
                        forget.add_css_class("ghost");
                        let id = device["id"].clone();
                        let t = tx.clone();
                        let row_ref = row.clone();
                        let list_ref = list.clone();
                        forget.connect_clicked(move |b| {
                            let _ = t.send(json!({"type":"forget","id":id}));
                            b.set_sensitive(false);
                            list_ref.remove(&row_ref);
                        });
                        row.append(&forget);
                        list.append(&row);
                    }
                }
                dialog.set_child(Some(&list));
                dialog.present();
            } else if kind == "status" {
                let mode = v["denoise"].as_str().unwrap_or("");
                modes.set_sensitive(!mode.is_empty());
                for (key, button) in &options {
                    if *key == mode && !button.is_active() {
                        button.set_active(true);
                    }
                }
                hint.set_text(&match mode {
                    "strong" => tr(
                        "Reduces background noise and softens pauses.",
                        "Reduz o ruído de fundo e suaviza as pausas.",
                    ),
                    "natural" => tr(
                        "Keeps more of your original voice.",
                        "Preserva mais detalhes da sua voz.",
                    ),
                    "off" => tr(
                        "Original audio without noise suppression.",
                        "Áudio original sem redução de ruído.",
                    ),
                    _ => tr(
                        "Update the LinMic service.",
                        "Atualize o serviço do LinMic.",
                    ),
                });
                let state = v["state"].as_str().unwrap_or("");
                let muted = v["muted"].as_bool().unwrap_or(false);
                if v["pairing_active"].as_bool() == Some(false) {
                    let stale = pair_dialog.borrow_mut().take();
                    if let Some((_, dialog)) = stale {
                        dialog.close();
                    }
                }
                let tone = state_tone(state, muted);
                let peak_db = v["peak_db"].as_f64().unwrap_or(-120.);
                let streaming = state == "STREAMING" && !muted;
                state_pill.set_text(&tr(state, state));
                pulse_tone.set(tone);
                pulse_active.set(matches!(state, "STREAMING" | "RECONNECTING" | "CONNECTING"));
                pulse.queue_draw();
                orb_tone.set(tone);
                orb_active.set(matches!(
                    state,
                    "STREAMING" | "MUTED" | "CONNECTED" | "RECONNECTING"
                ));
                orb_target.set(if streaming {
                    ((peak_db + 60.) / 60.).clamp(0., 1.)
                } else {
                    0.
                });
                wave_tone.set(tone);
                wave_active.set(streaming);
                if let Some(a) = v["waveform"].as_array() {
                    let mut target = wave_target.borrow_mut();
                    for (slot, value) in target.iter_mut().zip(a.iter()) {
                        *slot = value.as_f64().unwrap_or(0.) as f32;
                    }
                    for slot in target.iter_mut().skip(a.len()) {
                        *slot = 0.;
                    }
                }
                level.set_text(&if streaming && peak_db > -90. {
                    format!("{:.0}", peak_db)
                } else {
                    "—".into()
                });
                quick_metrics.set_text(&if state != "IDLE" {
                    format!(
                        "{:.0} ms · {} {:.1}%",
                        v["estimated_latency_ms"].as_f64().unwrap_or(0.),
                        tr("Loss", "Perda"),
                        v["loss_percent"].as_f64().unwrap_or(0.)
                    )
                } else {
                    tr("Pair a phone", "Parear telefone")
                });
                listen.set_sensitive(matches!(
                    state,
                    "STREAMING" | "MUTED" | "CONNECTED" | "RECONNECTING"
                ));
                mute.set_sensitive(matches!(state, "STREAMING" | "MUTED"));
                if muted {
                    mute.remove_css_class("suggested-action");
                    mute.add_css_class("muted-action");
                } else {
                    mute.remove_css_class("muted-action");
                    mute.add_css_class("suggested-action");
                }
                disconnect.set_sensitive(state != "IDLE");
                if !last_state.is_empty()
                    && state != last_state
                    && matches!(state, "IDLE" | "STREAMING")
                {
                    if let Some(app) = application.upgrade() {
                        let notification = gtk::gio::Notification::new("LinMic");
                        notification.set_body(Some(&format!(
                            "{} · {}",
                            tr(state, state),
                            v["phone"].as_str().unwrap_or("")
                        )));
                        app.send_notification(Some("connection"), &notification);
                    }
                }
                last_state = state.into();
                if last_mute != Some(muted) {
                    if let Some(ref tray) = tray {
                        tray.update(|t| t.muted = muted);
                    }
                    last_mute = Some(muted);
                }
                status.set_text(v["phone"].as_str().unwrap_or(&tr(state, state)));
                mute.set_label(&if muted {
                    tr("Unmute microphone", "Ativar microfone")
                } else {
                    tr("Mute microphone", "Mutar microfone")
                });
                metric_latency.set_text(&format!(
                    "{:.1} ms",
                    v["estimated_latency_ms"].as_f64().unwrap_or(0.)
                ));
                metric_jitter.set_text(&format!("{:.1} ms", v["jitter_ms"].as_f64().unwrap_or(0.)));
                metric_loss.set_text(&format!("{:.2}%", v["loss_percent"].as_f64().unwrap_or(0.)));
                metric_buffer.set_text(&format!(
                    "{:.0} ms",
                    v["jitter_buffer_ms"].as_f64().unwrap_or(0.)
                ));
                metric_rms.set_text(&format!("{:.1} dB", v["rms_db"].as_f64().unwrap_or(-120.)));
                metric_peak.set_text(&format!("{:.1} dB", v["peak_db"].as_f64().unwrap_or(-120.)));
                metrics.set_text(&format!(
                    "RTT {:.1} ms · {} · Opus · 48 kHz · AEAD",
                    v["rtt_ms"].as_f64().unwrap_or(0.),
                    tr(
                        v["health"].as_str().unwrap_or(""),
                        v["health"].as_str().unwrap_or("")
                    )
                ));
                let no_pending_gain = pending_gain.borrow().is_none();
                if no_pending_gain {
                    *updating.borrow_mut() = true;
                    gain.set_value(v["gain_db"].as_f64().unwrap_or(0.));
                    *updating.borrow_mut() = false;
                }
            }
        }
        glib::ControlFlow::Continue
    });
    window.present();
}
fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.linmic.LinMic")
        .build();
    app.connect_activate(|app| {
        if let Some(window) = app.windows().first() {
            window.present();
        } else {
            build(app);
        }
    });
    app.run()
}
