use super::icons::draw_icon;
use super::theme::{self, alpha, mix, t};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Margin, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Neutral,
    Primary,
    Go,
    Danger,
    Warn,
    Violet,
    Info,
    Ghost,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Size {
    Sm,
    Md,
    Lg,
}

impl Size {
    fn h(self) -> f32 {
        match self {
            Size::Sm => 28.0,
            Size::Md => 34.0,
            Size::Lg => 40.0,
        }
    }
    fn font(self) -> f32 {
        match self {
            Size::Sm => 8.8,
            Size::Md => 9.6,
            Size::Lg => 10.4,
        }
    }
}

fn tone_cols(tone: Tone, hov: f32, press: bool) -> (Color32, Color32, Color32) {
    let t = t();
    let tint = |c: Color32| {
        let base = mix(t.card, c, if t.dark { 0.16 } else { 0.12 });
        let bg = mix(base, c, 0.10 * hov + if press { 0.08 } else { 0.0 });
        let fg = if t.dark { mix(c, Color32::WHITE, 0.18) } else { mix(c, Color32::BLACK, 0.15) };
        let br = mix(t.line, c, 0.45 + 0.25 * hov);
        (bg, fg, br)
    };
    match tone {
        Tone::Neutral => (mix(t.raised, t.hi, 0.05 * hov + if press { 0.05 } else { 0.0 }), t.hi, mix(t.line, t.hi, 0.06 + 0.1 * hov)),
        Tone::Primary => {
            let bg = mix(t.accent, Color32::WHITE, 0.08 * hov);
            let bg = if press { mix(bg, Color32::BLACK, 0.08) } else { bg };
            (bg, Color32::from_rgb(0x15, 0x1A, 0x20), bg)
        }
        Tone::Go => tint(t.ok),
        Tone::Danger => tint(t.bad),
        Tone::Warn => tint(t.warn),
        Tone::Violet => tint(t.violet),
        Tone::Info => tint(t.info),
        Tone::Ghost => (alpha(t.hi, 0.06 * hov), if hov > 0.5 { t.hi } else { t.text }, Color32::TRANSPARENT),
    }
}

pub fn button_sized(ui: &mut Ui, label: &str, tone: Tone, size: Size, icon: Option<&str>, width: Option<f32>) -> Response {
    let font = theme::semi(size.font());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::PLACEHOLDER);
    let ic = if icon.is_some() { size.h() * 0.42 + 6.0 } else { 0.0 };
    let pad = if size == Size::Sm { 12.0 } else { 16.0 };
    let w = width.unwrap_or(galley.size().x + ic + pad * 2.0).max(size.h());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, size.h()), Sense::click());
    if ui.is_rect_visible(rect) {
        let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
        let (bg, fg, br) = tone_cols(tone, hov, resp.is_pointer_button_down_on());
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(8), bg);
        if br != Color32::TRANSPARENT {
            p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, br), StrokeKind::Inside);
        }
        let total = galley.size().x + ic;
        let x0 = rect.center().x - total / 2.0;
        if let Some(i) = icon {
            let s = size.h() * 0.42;
            let ir = Rect::from_min_size(pos2(x0, rect.center().y - s / 2.0), vec2(s, s));
            draw_icon(p, i, ir, fg, 1.5, bg);
        }
        p.galley(pos2(x0 + ic, rect.center().y - galley.size().y / 2.0), galley, fg);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn button(ui: &mut Ui, label: &str, tone: Tone, size: Size, icon: Option<&str>) -> Response {
    button_sized(ui, label, tone, size, icon, None)
}

pub fn grid_buttons(ui: &mut Ui, items: &[(&str, Tone)], cols: usize) -> Option<usize> {
    let mut hit = None;
    let gap = 8.0;
    let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    for (row_i, row) in items.chunks(cols).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (j, (lbl, tone)) in row.iter().enumerate() {
                if button_sized(ui, lbl, *tone, Size::Md, None, Some(w)).clicked() {
                    hit = Some(row_i * cols + j);
                }
            }
        });
    }
    hit
}

pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let font = theme::semi(9.6);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, t().hi);
    let sw = vec2(40.0, 22.0);
    let gap = if label.is_empty() { 0.0 } else { 10.0 };
    let (rect, mut resp) = ui.allocate_exact_size(vec2(sw.x + gap + galley.size().x, sw.y.max(galley.size().y)), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let t = t();
        let k = ui.ctx().animate_bool_with_time(resp.id, *on, 0.14);
        let r = Rect::from_min_size(pos2(rect.min.x, rect.center().y - sw.y / 2.0), sw);
        let p = ui.painter();
        p.rect_filled(r, CornerRadius::same(11), mix(t.raised, t.accent, k));
        if k < 0.5 {
            p.rect_stroke(r, CornerRadius::same(11), Stroke::new(1.0_f32, t.line), StrokeKind::Inside);
        }
        let cx = r.min.x + 11.0 + (sw.x - 22.0) * k;
        p.circle_filled(pos2(cx, r.center().y), 8.0, if k > 0.5 { Color32::WHITE } else { mix(Color32::WHITE, t.faint, 0.3) });
        p.galley(pos2(r.max.x + gap, rect.center().y - galley.size().y / 2.0), galley, t.hi);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn segmented(ui: &mut Ui, opts: &[(&str, &str)], cur: &mut String) -> bool {
    let t = t();
    let font = theme::semi(9.4);
    let mut changed = false;
    let pads: Vec<f32> = opts.iter().map(|(_, l)| ui.painter().layout_no_wrap(l.to_string(), font.clone(), t.hi).size().x + 26.0).collect();
    let total: f32 = pads.iter().sum::<f32>() + 8.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 34.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(9), t.input);
    p.rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0_f32, t.line), StrokeKind::Inside);
    let mut x = rect.min.x + 4.0;
    for (i, (v, l)) in opts.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.min.y + 4.0), vec2(pads[i], 26.0));
        let resp = ui.interact(r, ui.id().with(("seg", i, *v, rect.min.x as i32, rect.min.y as i32)), Sense::click());
        let sel = cur.as_str() == *v;
        if sel {
            p.rect_filled(r, CornerRadius::same(7), t.raised);
            p.rect_stroke(r, CornerRadius::same(7), Stroke::new(1.0_f32, mix(t.line, t.hi, 0.08)), StrokeKind::Inside);
        } else if resp.hovered() {
            p.rect_filled(r, CornerRadius::same(7), alpha(t.hi, 0.04));
        }
        p.text(r.center(), Align2::CENTER_CENTER, *l, font.clone(), if sel { t.hi } else { t.muted });
        if resp.clicked() && !sel {
            *cur = v.to_string();
            changed = true;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        x += pads[i];
    }
    changed
}

pub fn input(ui: &mut Ui, text: &mut String, hint: &str, mono: bool, width: f32) -> Response {
    input_h(ui, text, hint, mono, width, false)
}

pub fn input_h(ui: &mut Ui, text: &mut String, hint: &str, mono: bool, width: f32, center: bool) -> Response {
    let t = t();
    let font = if mono { theme::mono(10.0) } else { theme::ui(10.0) };
    let (rect, _) = ui.allocate_exact_size(vec2(width, 34.0), Sense::hover());
    let bg_idx = ui.painter().add(egui::Shape::Noop);
    let ring_idx = ui.painter().add(egui::Shape::Noop);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(12.0, 7.0))));
    let te = egui::TextEdit::singleline(text)
        .frame(false)
        .font(font.clone())
        .text_color(t.hi)
        .hint_text(egui::RichText::new(hint).font(font).color(t.faint))
        .desired_width(rect.width() - 24.0)
        .horizontal_align(if center { egui::Align::Center } else { egui::Align::Min })
        .vertical_align(egui::Align::Center);
    let resp = child.add(te);
    let focus = resp.has_focus();
    let hov = ui.rect_contains_pointer(rect);
    let p = ui.painter();
    let border = if focus { t.accent } else if hov { mix(t.line, t.hi, 0.12) } else { t.line };
    p.set(bg_idx, egui::epaint::RectShape::new(rect, CornerRadius::same(8), t.input, Stroke::new(if focus { 1.5_f32 } else { 1.0 }, border), StrokeKind::Inside));
    if focus {
        p.set(ring_idx, egui::epaint::RectShape::stroke(rect.expand(2.0), CornerRadius::same(10), Stroke::new(2.0_f32, alpha(t.accent, 0.18)), StrokeKind::Outside));
    }
    resp
}

pub fn multiline(ui: &mut Ui, text: &mut String, hint: &str, rows: usize, mono: bool) -> Response {
    let t = t();
    let font = if mono { theme::mono(10.0) } else { theme::ui(10.0) };
    let w = ui.available_width();
    let h = rows as f32 * 18.0 + 20.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(8), t.input);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(vec2(12.0, 10.0))));
    let resp = egui::ScrollArea::vertical()
        .id_salt(("ml", rect.min.x as i32, rect.min.y as i32))
        .max_height(h - 20.0)
        .show(&mut child, |ui| {
            ui.add(egui::TextEdit::multiline(text).frame(false).font(font.clone()).text_color(t.hi).hint_text(egui::RichText::new(hint).font(font).color(t.faint)).desired_rows(rows).desired_width(f32::INFINITY))
        })
        .inner;
    let border = if resp.has_focus() { t.accent } else { t.line };
    p.rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0_f32, border), StrokeKind::Inside);
    resp
}

pub fn card<R>(ui: &mut Ui, title: Option<&str>, sub: Option<&str>, actions: Option<&mut dyn FnMut(&mut Ui)>, body: impl FnOnce(&mut Ui) -> R) -> R {
    let t = t();
    let frame = egui::Frame::default().fill(t.card).corner_radius(CornerRadius::same(12)).inner_margin(Margin { left: 18, right: 18, top: 16, bottom: 18 }).stroke(Stroke::new(1.0_f32, t.line));
    let mut prepared = frame.begin(ui);
    let r = {
        let cu = &mut prepared.content_ui;
        cu.set_width(cu.available_width());
        if title.is_some() || sub.is_some() || actions.is_some() {
            let has_actions = actions.is_some();
            cu.horizontal(|ui| {
                let tw = if has_actions { (ui.available_width() - 210.0).max(160.0) } else { ui.available_width() };
                ui.vertical(|ui| {
                    ui.set_max_width(tw);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    if let Some(ti) = title {
                        ui.label(egui::RichText::new(ti).font(theme::display(12.2)).color(t.hi));
                    }
                    if let Some(s) = sub {
                        ui.add(egui::Label::new(egui::RichText::new(s).font(theme::ui(9.2)).color(t.muted)).wrap());
                    }
                });
                if let Some(a) = actions {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| a(ui));
                }
            });
            cu.add_space(8.0);
        }
        body(cu)
    };
    let rect = prepared.content_ui.min_rect().expand2(vec2(18.0, 17.0));
    if ui.rect_contains_pointer(rect) {
        prepared.frame.stroke = Stroke::new(1.0_f32, mix(t.line, t.accent, 0.62));
    }
    prepared.end(ui);
    ui.add_space(14.0);
    r
}

pub fn pill(ui: &mut Ui, text: &str, dot: Option<Color32>) -> Response {
    let t = t();
    let font = theme::semi(9.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, t.hi);
    let dw = if dot.is_some() { 12.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 24.0 + dw, 30.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(15), t.panel);
    p.rect_stroke(rect, CornerRadius::same(15), Stroke::new(1.0_f32, t.line), StrokeKind::Inside);
    let mut x = rect.min.x + 12.0;
    if let Some(c) = dot {
        p.circle_filled(pos2(x + 3.0, rect.center().y), 3.0, c);
        x += dw;
    }
    p.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, t.hi);
    resp
}

pub fn badge(ui: &mut Ui, text: &str, col: Color32) {
    let font = theme::bold(7.2);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, col);
    let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + 10.0, 16.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), alpha(col, 0.16));
    ui.painter().galley(pos2(rect.min.x + 5.0, rect.center().y - galley.size().y / 2.0), galley, col);
}

pub fn form_row(ui: &mut Ui, label: &str, label_w: f32, add: impl FnOnce(&mut Ui)) {
    let t = t();
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(label_w, 34.0), Sense::hover());
        ui.painter().text(pos2(r.min.x, r.center().y), Align2::LEFT_CENTER, label, theme::semi(9.6), t.muted);
        add(ui);
    });
}

pub fn hint(ui: &mut Ui, text: &str, indent: f32) {
    ui.horizontal(|ui| {
        ui.add_space(indent);
        ui.add(egui::Label::new(egui::RichText::new(text).font(theme::ui(8.6)).color(t().faint)).wrap());
    });
}

pub fn divider(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 13.0), Sense::hover());
    ui.painter().line_segment([pos2(r.min.x, r.center().y), pos2(r.max.x, r.center().y)], Stroke::new(1.0_f32, t().line));
}

pub fn empty_state(ui: &mut Ui, icon: &str, title: &str, sub: &str, height: f32) {
    let t = t();
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    let p = ui.painter();
    let c = rect.center() - vec2(0.0, 26.0);
    draw_icon(p, icon, Rect::from_center_size(c, Vec2::splat(30.0)), t.accent, 1.6, t.bg);
    p.text(c + vec2(0.0, 36.0), Align2::CENTER_CENTER, title, theme::semi(10.4), t.hi);
    let g = p.layout(sub.to_string(), theme::ui(9.0), t.muted, (w - 30.0).min(320.0));
    let gs = g.size();
    p.galley(pos2(c.x - gs.x / 2.0, c.y + 50.0), g, t.muted);
}

pub fn spark(p: &egui::Painter, rect: Rect, vals: &[f32], col: Color32) {
    if vals.len() < 2 {
        p.line_segment([pos2(rect.min.x, rect.max.y - 1.0), pos2(rect.max.x, rect.max.y - 1.0)], Stroke::new(2.0_f32, col));
        return;
    }
    let mx = vals.iter().cloned().fold(0.0f32, f32::max).max(1.0);
    let n = vals.len();
    let pts: Vec<egui::Pos2> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| pos2(rect.min.x + rect.width() * i as f32 / (n - 1) as f32, rect.max.y - 1.5 - (rect.height() - 4.0) * (v / mx)))
        .collect();
    let mut m = egui::Mesh::default();
    for (i, q) in pts.iter().enumerate() {
        m.colored_vertex(*q, alpha(col, 0.22));
        m.colored_vertex(pos2(q.x, rect.max.y), alpha(col, 0.0));
        if i > 0 {
            let b = (i * 2) as u32;
            m.add_triangle(b - 2, b - 1, b);
            m.add_triangle(b - 1, b + 1, b);
        }
    }
    p.add(egui::Shape::mesh(m));
    p.add(egui::Shape::line(pts.clone(), Stroke::new(2.0_f32, col)));
    if let Some(l) = pts.last() {
        p.circle_filled(*l, 3.0, col);
    }
}

pub fn mono_block(ui: &mut Ui, lines: &[(String, Color32)], height: f32, stick: bool, id: &str) {
    let t = t();
    let w = ui.available_width();
    egui::Frame::default().fill(t.input).corner_radius(CornerRadius::same(8)).stroke(Stroke::new(1.0_f32, t.line)).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(w - 26.0);
        egui::ScrollArea::vertical().id_salt(id).stick_to_bottom(stick).auto_shrink([false, false]).max_height(height).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (l, c) in lines {
                ui.add(egui::Label::new(egui::RichText::new(l).font(theme::mono(9.4)).color(*c)).wrap());
            }
        });
    });
}
