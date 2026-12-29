use egui::epaint::{CubicBezierShape, PathShape, PathStroke, QuadraticBezierShape};
use egui::{pos2, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};
use std::f32::consts::PI;

struct Pen<'a> {
    p: &'a Painter,
    x0: f32,
    y0: f32,
    u: f32,
    col: Color32,
    w: f32,
    bg: Color32,
}

struct Path {
    pts: Vec<Pos2>,
}

impl Path {
    fn new() -> Path {
        Path { pts: Vec::new() }
    }
    fn at(x: Pos2) -> Path {
        Path { pts: vec![x] }
    }
    fn lt(&mut self, x: Pos2) -> &mut Self {
        self.pts.push(x);
        self
    }
    fn quad(&mut self, c: Pos2, e: Pos2) -> &mut Self {
        let s = *self.pts.last().unwrap_or(&c);
        let q = QuadraticBezierShape::from_points_stroke([s, c, e], false, Color32::TRANSPARENT, Stroke::NONE);
        let f = q.flatten(Some(0.15));
        self.pts.extend(f.into_iter().skip(1));
        self
    }
    fn cubic(&mut self, c1: Pos2, c2: Pos2, e: Pos2) -> &mut Self {
        let s = *self.pts.last().unwrap_or(&c1);
        let c = CubicBezierShape::from_points_stroke([s, c1, c2, e], false, Color32::TRANSPARENT, Stroke::NONE);
        let f = c.flatten(Some(0.15));
        self.pts.extend(f.into_iter().skip(1));
        self
    }
    fn arc_pts(r: Rect, start: f32, sweep: f32) -> Vec<Pos2> {
        let (cx, cy, rx, ry) = (r.center().x, r.center().y, r.width() / 2.0, r.height() / 2.0);
        let n = ((sweep.abs() / 8.0).ceil() as usize).max(4);
        (0..=n)
            .map(|i| {
                let a = (start + sweep * i as f32 / n as f32) * PI / 180.0;
                pos2(cx + rx * a.cos(), cy - ry * a.sin())
            })
            .collect()
    }
    fn arc_move(&mut self, r: Rect, ang: f32) -> &mut Self {
        let p = Self::arc_pts(r, ang, 0.0)[0];
        self.pts.clear();
        self.pts.push(p);
        self
    }
    fn arc_to(&mut self, r: Rect, start: f32, sweep: f32) -> &mut Self {
        self.pts.extend(Self::arc_pts(r, start, sweep));
        self
    }
}

impl<'a> Pen<'a> {
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.x0 + x * self.u, self.y0 + y * self.u)
    }
    fn stroke(&self) -> Stroke {
        Stroke::new(self.w, self.col)
    }
    fn line(&self, c: &[f32]) {
        let pts: Vec<Pos2> = c.chunks(2).map(|v| self.pt(v[0], v[1])).collect();
        self.open(pts);
    }
    fn open(&self, pts: Vec<Pos2>) {
        if pts.len() >= 2 {
            self.p.add(Shape::Path(PathShape { points: pts.clone(), closed: false, fill: Color32::TRANSPARENT, stroke: PathStroke::new(self.w, self.col) }));
            for q in [pts[0], *pts.last().unwrap()] {
                self.p.circle_filled(q, self.w * 0.5, self.col);
            }
        }
    }
    fn closed(&self, pts: Vec<Pos2>) {
        if pts.len() >= 2 {
            self.p.add(Shape::Path(PathShape { points: pts, closed: true, fill: Color32::TRANSPARENT, stroke: PathStroke::new(self.w, self.col) }));
        }
    }
    fn draw(&self, path: &Path, close: bool) {
        if close {
            self.closed(path.pts.clone());
        } else {
            self.open(path.pts.clone());
        }
    }
    fn dot(&self, x: f32, y: f32, r: f32) {
        self.p.circle_filled(self.pt(x, y), r * self.u, self.col);
    }
    fn bx(&self, x1: f32, y1: f32, x2: f32, y2: f32, r: f32) {
        let rect = Rect::from_two_pos(self.pt(x1, y1), self.pt(x2, y2));
        self.p.rect_stroke(rect, CornerRadius::same((r * self.u).round() as u8), self.stroke(), StrokeKind::Middle);
    }
    fn circle(&self, cx: f32, cy: f32, r: f32) {
        self.p.circle_stroke(self.pt(cx, cy), r * self.u, self.stroke());
    }
    fn circle_fill(&self, cx: f32, cy: f32, r: f32, fill: Color32) {
        self.p.circle_filled(self.pt(cx, cy), r * self.u, fill);
        self.p.circle_stroke(self.pt(cx, cy), r * self.u, self.stroke());
    }
    fn arc(&self, cx: f32, cy: f32, r: f32, start: f32, span: f32) {
        let rect = Rect::from_two_pos(self.pt(cx - r, cy - r), self.pt(cx + r, cy + r));
        self.open(Path::arc_pts(rect, start, span));
    }
    fn rect(&self, x1: f32, y1: f32, x2: f32, y2: f32) -> Rect {
        Rect::from_two_pos(self.pt(x1, y1), self.pt(x2, y2))
    }
}

pub fn draw_icon(p: &Painter, name: &str, rect: Rect, col: Color32, w: f32, bg: Color32) {
    let s = rect.width().min(rect.height());
    let u = s / 20.0;
    let pen = Pen { p, x0: rect.min.x + (rect.width() - s) / 2.0, y0: rect.min.y + (rect.height() - s) / 2.0, u, col, w, bg };
    let k = &pen;
    let pt = |x: f32, y: f32| k.pt(x, y);
    match name {
        "main" | "dashboard" => {
            k.bx(2.5, 2.5, 9.0, 9.0, 1.8);
            k.bx(11.0, 2.5, 17.5, 9.0, 1.8);
            k.bx(2.5, 11.0, 9.0, 17.5, 1.8);
            k.bx(11.0, 11.0, 17.5, 17.5, 1.8);
        }
        "control" | "keys" => {
            k.bx(1.5, 4.5, 18.5, 15.5, 2.2);
            for x in [5.5, 8.5, 11.5, 14.5] {
                k.dot(x, 8.4, 0.95);
            }
            k.line(&[6.5, 12.0, 13.5, 12.0]);
        }
        "machine" => {
            k.bx(2.0, 3.0, 18.0, 13.5, 1.8);
            k.line(&[10.0, 13.8, 10.0, 16.8]);
            k.line(&[6.5, 17.0, 13.5, 17.0]);
        }
        "stream" => {
            k.dot(10.0, 10.0, 1.9);
            for r in [4.6, 8.2] {
                k.arc(10.0, 10.0, r, -42.0, 84.0);
                k.arc(10.0, 10.0, r, 138.0, 84.0);
            }
        }
        "tools" => {
            for (y, kx) in [(5.0, 13.0), (10.0, 6.5), (15.0, 11.0)] {
                k.line(&[2.5, y, 17.5, y]);
                k.circle_fill(kx, y, 2.2, k.bg);
            }
        }
        "search" | "find" => {
            k.circle(8.0, 8.0, 5.5);
            k.line(&[12.0, 12.0, 17.5, 17.5]);
        }
        "sun" => {
            k.circle(10.0, 10.0, 3.6);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                k.line(&[10.0 + 5.6 * a.cos(), 10.0 + 5.6 * a.sin(), 10.0 + 7.8 * a.cos(), 10.0 + 7.8 * a.sin()]);
            }
        }
        "moon" => {
            p.circle_filled(pt(10.0, 10.0), 7.0 * u, col);
            p.circle_filled(pt(13.5, 7.3), 6.5 * u, bg);
        }
        "guide" | "help" => {
            k.circle(10.0, 10.0, 8.0);
            k.line(&[7.4, 7.6, 8.2, 5.9, 10.0, 5.3, 11.9, 5.9, 12.6, 7.6, 11.6, 9.4, 10.0, 10.6, 10.0, 12.0]);
            k.dot(10.0, 14.6, 1.0);
        }
        "chat" | "chattools" => {
            k.bx(2.0, 3.0, 18.0, 13.8, 2.4);
            k.line(&[6.0, 13.8, 4.8, 17.6, 10.0, 13.8]);
        }
        "note" | "music" => {
            k.line(&[8.0, 15.0, 8.0, 3.5, 16.0, 2.0, 16.0, 13.5]);
            k.line(&[8.0, 7.0, 16.0, 5.5]);
            p.circle_filled(pt(5.8, 15.0), 2.6 * u, col);
            p.circle_filled(pt(13.8, 13.5), 2.6 * u, col);
        }
        "bolt" | "macros" => k.line(&[11.5, 2.0, 5.5, 11.0, 10.0, 11.0, 8.5, 18.0, 14.5, 9.0, 10.0, 9.0, 11.5, 2.0]),
        "bridge" | "discord" => {
            k.bx(2.0, 2.5, 18.0, 14.0, 3.0);
            k.line(&[6.2, 14.0, 5.0, 17.6, 9.8, 14.0]);
            k.line(&[5.4, 8.3, 9.0, 8.3]);
            k.line(&[7.2, 6.5, 7.2, 10.1]);
            k.dot(12.6, 7.2, 1.05);
            k.dot(14.6, 9.4, 1.05);
        }
        "terminal" | "commands" => {
            k.bx(1.8, 3.0, 18.2, 17.0, 2.2);
            k.line(&[5.2, 7.5, 8.2, 10.0, 5.2, 12.5]);
            k.line(&[10.0, 13.0, 14.5, 13.0]);
        }
        "gear" | "settings" => {
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                k.line(&[10.0 + 6.0 * a.cos(), 10.0 + 6.0 * a.sin(), 10.0 + 8.2 * a.cos(), 10.0 + 8.2 * a.sin()]);
            }
            k.circle(10.0, 10.0, 5.6);
            k.circle(10.0, 10.0, 2.2);
        }
        "vmconfig" => {
            k.bx(2.0, 3.0, 18.0, 13.5, 1.8);
            k.line(&[10.0, 13.8, 10.0, 16.8]);
            k.line(&[6.5, 17.0, 13.5, 17.0]);
            k.circle(10.0, 8.2, 2.1);
        }
        "mouse" => {
            k.bx(5.5, 2.0, 14.5, 18.0, 4.5);
            k.line(&[10.0, 2.4, 10.0, 7.6]);
            k.line(&[5.8, 7.8, 14.2, 7.8]);
        }
        "quicktype" | "text" => {
            k.line(&[3.0, 4.0, 13.0, 4.0]);
            k.line(&[8.0, 4.0, 8.0, 16.0]);
            k.line(&[13.5, 9.0, 17.0, 9.0]);
            k.line(&[15.25, 9.0, 15.25, 16.0]);
            k.line(&[13.5, 16.0, 17.0, 16.0]);
        }
        "winapps" | "apps" => {
            k.bx(2.5, 2.5, 9.0, 9.0, 1.4);
            k.bx(11.0, 2.5, 17.5, 9.0, 1.4);
            k.bx(2.5, 11.0, 9.0, 17.5, 1.4);
            k.line(&[14.25, 11.5, 14.25, 17.0]);
            k.line(&[11.5, 14.25, 17.0, 14.25]);
        }
        "vms" | "server" => {
            k.bx(2.5, 2.5, 17.5, 8.5, 1.6);
            k.bx(2.5, 11.5, 17.5, 17.5, 1.6);
            k.dot(6.0, 5.5, 0.9);
            k.dot(6.0, 14.5, 0.9);
            k.line(&[10.0, 5.5, 14.5, 5.5]);
            k.line(&[10.0, 14.5, 14.5, 14.5]);
        }
        "snapshots" | "camera" => {
            k.bx(1.8, 5.2, 18.2, 16.5, 2.2);
            k.line(&[6.5, 5.2, 7.8, 2.8, 12.2, 2.8, 13.5, 5.2]);
            k.circle(10.0, 10.8, 3.4);
        }
        "osvoting" | "vote" => {
            k.bx(2.5, 7.0, 17.5, 17.5, 1.8);
            k.line(&[6.5, 7.0, 6.5, 2.5, 13.5, 2.5, 13.5, 7.0]);
            k.line(&[7.0, 12.0, 9.2, 14.2, 13.2, 10.0]);
        }
        "realpc" | "chip" => {
            k.bx(4.5, 4.5, 15.5, 15.5, 1.6);
            k.bx(7.6, 7.6, 12.4, 12.4, 0.8);
            for v in [7.5, 10.0, 12.5] {
                k.line(&[v, 1.8, v, 4.5]);
                k.line(&[v, 15.5, v, 18.2]);
                k.line(&[1.8, v, 4.5, v]);
                k.line(&[15.5, v, 18.2, v]);
            }
        }
        "system" | "pulse" => k.line(&[1.8, 10.5, 5.5, 10.5, 7.6, 4.5, 11.2, 16.0, 13.4, 8.4, 14.8, 10.5, 18.2, 10.5]),
        "obs" | "record" => {
            k.circle(10.0, 10.0, 8.0);
            p.circle_filled(pt(10.0, 10.0), 3.6 * u, col);
        }
        "overlays" | "layers" => {
            let mut path = Path::at(pt(10.0, 2.5));
            path.lt(pt(18.0, 6.8)).lt(pt(10.0, 11.1)).lt(pt(2.0, 6.8));
            k.draw(&path, true);
            k.line(&[2.0, 10.5, 10.0, 14.8, 18.0, 10.5]);
            k.line(&[2.0, 14.0, 10.0, 18.3, 18.0, 14.0]);
        }
        "media" | "play" => k.closed(vec![pt(6.0, 3.5), pt(16.0, 10.0), pt(6.0, 16.5)]),
        "pause" => {
            k.line(&[7.0, 4.0, 7.0, 16.0]);
            k.line(&[13.0, 4.0, 13.0, 16.0]);
        }
        "skip" | "step" => {
            k.closed(vec![pt(4.5, 4.0), pt(12.5, 10.0), pt(4.5, 16.0)]);
            k.line(&[15.5, 4.0, 15.5, 16.0]);
        }
        "moderation" | "shield" => {
            let mut path = Path::at(pt(10.0, 1.8));
            path.lt(pt(17.0, 4.6)).lt(pt(16.4, 10.4)).quad(pt(15.0, 15.4), pt(10.0, 18.2)).quad(pt(5.0, 15.4), pt(3.6, 10.4)).lt(pt(3.0, 4.6));
            k.draw(&path, true);
            k.line(&[7.0, 10.0, 9.2, 12.2, 13.2, 8.0]);
        }
        "plugins" | "puzzle" => {
            let mut path = Path::at(pt(3.0, 6.0));
            path.lt(pt(7.5, 6.0)).arc_to(k.rect(7.4, 3.2, 12.6, 8.4), 200.0, -220.0).lt(pt(17.0, 6.0)).lt(pt(17.0, 10.5)).arc_to(k.rect(14.6, 10.4, 19.8, 15.6), 110.0, -220.0).lt(pt(17.0, 17.0)).lt(pt(3.0, 17.0));
            k.draw(&path, true);
        }
        "market" | "bag" => {
            k.closed(vec![pt(3.5, 6.5), pt(16.5, 6.5), pt(15.5, 17.5), pt(4.5, 17.5)]);
            k.arc(10.0, 6.5, 3.4, 0.0, 180.0);
        }
        "docs" | "book" => {
            k.line(&[10.0, 4.5, 10.0, 17.0]);
            let mut path = Path::at(pt(10.0, 4.5));
            path.quad(pt(6.0, 2.4), pt(2.0, 3.6)).lt(pt(2.0, 15.6)).quad(pt(6.0, 14.6), pt(10.0, 17.0)).quad(pt(14.0, 14.6), pt(18.0, 15.6)).lt(pt(18.0, 3.6)).quad(pt(14.0, 2.4), pt(10.0, 4.5));
            k.draw(&path, false);
        }
        "automation" | "clock" => {
            k.circle(10.0, 10.0, 8.0);
            k.line(&[10.0, 5.5, 10.0, 10.0, 13.2, 12.0]);
        }
        "eventlog" | "list" => {
            for y in [5.0, 10.0, 15.0] {
                k.dot(4.0, y, 1.0);
                k.line(&[7.5, y, 17.0, y]);
            }
        }
        "replay" => {
            let r = k.rect(2.5, 2.5, 17.5, 17.5);
            let mut path = Path::new();
            path.arc_move(r, 140.0).arc_to(r, 140.0, -300.0);
            k.draw(&path, false);
            k.line(&[2.6, 3.8, 3.3, 7.6, 7.0, 6.6]);
            k.closed(vec![pt(8.5, 7.0), pt(13.0, 10.0), pt(8.5, 13.0)]);
        }
        "backup" | "archive" => {
            k.bx(2.0, 3.0, 18.0, 7.0, 1.2);
            k.bx(3.5, 7.0, 16.5, 17.0, 1.4);
            k.line(&[8.0, 10.5, 12.0, 10.5]);
        }
        "appearance" | "palette" => {
            let mut path = Path::at(pt(10.0, 2.2));
            path.cubic(pt(4.5, 2.2), pt(2.0, 6.2), pt(2.0, 10.2))
                .cubic(pt(2.0, 14.8), pt(5.6, 17.8), pt(9.6, 17.8))
                .cubic(pt(11.6, 17.8), pt(11.6, 15.4), pt(10.8, 14.4))
                .cubic(pt(10.0, 13.2), pt(11.0, 11.6), pt(12.6, 11.6))
                .lt(pt(14.8, 11.6))
                .cubic(pt(16.8, 11.6), pt(18.0, 10.2), pt(18.0, 8.4))
                .cubic(pt(18.0, 4.8), pt(14.4, 2.2), pt(10.0, 2.2));
            k.draw(&path, false);
            k.dot(6.0, 9.0, 1.1);
            k.dot(8.6, 5.6, 1.1);
            k.dot(13.0, 5.8, 1.1);
        }
        "extra" | "copies" => {
            k.bx(6.0, 2.5, 17.5, 14.0, 1.8);
            k.line(&[13.5, 17.5, 4.0, 17.5, 2.5, 16.0, 2.5, 6.5]);
        }
        "diagnostics" | "wrench" => {
            let mut path = Path::at(pt(12.5, 2.5));
            path.cubic(pt(10.0, 2.5), pt(8.4, 4.8), pt(9.2, 7.4))
                .lt(pt(2.8, 13.8))
                .cubic(pt(1.8, 14.8), pt(2.0, 16.6), pt(3.0, 17.2))
                .cubic(pt(3.6, 18.0), pt(5.2, 18.2), pt(6.2, 17.2))
                .lt(pt(12.6, 10.8))
                .cubic(pt(15.2, 11.6), pt(17.5, 10.0), pt(17.5, 7.5))
                .lt(pt(14.6, 8.6))
                .lt(pt(11.4, 5.4))
                .lt(pt(12.5, 2.5));
            k.draw(&path, false);
        }
        "plus" | "add" => {
            k.line(&[10.0, 4.0, 10.0, 16.0]);
            k.line(&[4.0, 10.0, 16.0, 10.0]);
        }
        "close" | "x" => {
            k.line(&[5.0, 5.0, 15.0, 15.0]);
            k.line(&[15.0, 5.0, 5.0, 15.0]);
        }
        "check" | "ok" => k.line(&[4.0, 10.5, 8.2, 14.5, 16.0, 5.8]),
        "refresh" | "reload" => {
            let r = k.rect(3.0, 3.0, 17.0, 17.0);
            let mut path = Path::new();
            path.arc_move(r, 30.0).arc_to(r, 30.0, 290.0);
            k.draw(&path, false);
            k.line(&[16.6, 2.8, 16.2, 7.0, 12.0, 6.6]);
        }
        "trash" | "delete" => {
            k.line(&[3.0, 5.0, 17.0, 5.0]);
            k.line(&[7.5, 5.0, 8.0, 2.8, 12.0, 2.8, 12.5, 5.0]);
            k.line(&[4.6, 5.0, 5.6, 17.2, 14.4, 17.2, 15.4, 5.0]);
        }
        "folder" => k.closed(vec![pt(2.0, 5.0), pt(2.0, 16.0), pt(18.0, 16.0), pt(18.0, 7.0), pt(9.5, 7.0), pt(8.0, 4.6), pt(3.0, 4.6)]),
        "link" | "copy" => {
            k.bx(6.5, 6.5, 17.5, 17.5, 2.0);
            k.line(&[13.5, 6.5, 13.5, 3.8, 12.0, 2.5, 4.0, 2.5, 2.5, 4.0, 2.5, 12.0, 4.0, 13.5, 6.5, 13.5]);
        }
        "power" => {
            let r = k.rect(3.0, 3.8, 17.0, 17.8);
            let mut path = Path::new();
            path.arc_move(r, 125.0).arc_to(r, 125.0, 290.0);
            k.draw(&path, false);
            k.line(&[10.0, 2.0, 10.0, 9.5]);
        }
        "revert" | "undo" => {
            k.line(&[3.0, 7.0, 6.5, 3.5]);
            k.line(&[3.0, 7.0, 6.5, 10.5]);
            let mut path = Path::at(pt(3.0, 7.0));
            path.lt(pt(12.0, 7.0)).cubic(pt(15.5, 7.0), pt(17.5, 9.5), pt(17.5, 12.0)).cubic(pt(17.5, 14.5), pt(15.5, 17.0), pt(12.0, 17.0)).lt(pt(7.0, 17.0));
            k.draw(&path, false);
        }
        "key" => {
            k.circle(6.0, 10.0, 3.6);
            k.line(&[9.6, 10.0, 18.0, 10.0, 18.0, 13.0]);
            k.line(&[15.0, 10.0, 15.0, 12.5]);
        }
        "cpu" => {
            k.bx(4.5, 4.5, 15.5, 15.5, 1.6);
            for v in [7.5, 12.5] {
                k.line(&[v, 1.8, v, 4.5]);
                k.line(&[v, 15.5, v, 18.2]);
                k.line(&[1.8, v, 4.5, v]);
                k.line(&[15.5, v, 18.2, v]);
            }
        }
        "send" | "arrow" => {
            k.line(&[3.0, 10.0, 16.0, 10.0]);
            k.line(&[11.0, 5.0, 16.0, 10.0, 11.0, 15.0]);
        }
        "eye" => {
            let mut path = Path::at(pt(1.8, 10.0));
            path.quad(pt(10.0, 1.6), pt(18.2, 10.0)).quad(pt(10.0, 18.4), pt(1.8, 10.0));
            k.draw(&path, true);
            k.circle(10.0, 10.0, 2.8);
        }
        "sparkle" | "star" | "spark" => {
            let mut path = Path::at(pt(10.0, 2.0));
            path.quad(pt(11.0, 9.0), pt(18.0, 10.0)).quad(pt(11.0, 11.0), pt(10.0, 18.0)).quad(pt(9.0, 11.0), pt(2.0, 10.0)).quad(pt(9.0, 9.0), pt(10.0, 2.0));
            k.draw(&path, true);
        }
        "leaf" | "eco" => {
            let mut path = Path::at(pt(4.0, 16.0));
            path.cubic(pt(3.0, 7.0), pt(9.0, 3.0), pt(17.0, 3.0)).cubic(pt(17.0, 11.0), pt(13.0, 17.0), pt(4.0, 16.0));
            k.draw(&path, true);
            k.line(&[4.0, 16.0, 11.5, 8.5]);
        }
        "download" | "export" => {
            k.line(&[10.0, 2.5, 10.0, 12.5]);
            k.line(&[5.8, 8.5, 10.0, 12.7, 14.2, 8.5]);
            k.line(&[3.0, 13.5, 3.0, 17.0, 17.0, 17.0, 17.0, 13.5]);
        }
        "minimize" => {
            k.line(&[4.0, 14.0, 16.0, 14.0]);
            k.bx(3.0, 3.0, 17.0, 17.0, 2.4);
        }
        "ai" | "robot" => {
            k.bx(4.0, 6.0, 16.0, 16.5, 3.2);
            k.line(&[10.0, 6.0, 10.0, 3.2]);
            k.dot(10.0, 2.6, 1.3);
            k.dot(7.4, 10.6, 1.25);
            k.dot(12.6, 10.6, 1.25);
            k.line(&[7.6, 13.6, 12.4, 13.6]);
            k.line(&[4.0, 10.0, 2.0, 10.0, 2.0, 12.6]);
            k.line(&[16.0, 10.0, 18.0, 10.0, 18.0, 12.6]);
        }
        "globe" | "web" => {
            k.circle(10.0, 10.0, 7.5);
            k.line(&[2.5, 10.0, 17.5, 10.0]);
            let mut path = Path::at(pt(10.0, 2.5));
            path.cubic(pt(6.0, 6.0), pt(6.0, 14.0), pt(10.0, 17.5)).cubic(pt(14.0, 14.0), pt(14.0, 6.0), pt(10.0, 2.5));
            k.draw(&path, true);
        }
        "lock" => {
            k.bx(4.0, 9.0, 16.0, 17.5, 2.0);
            k.arc(10.0, 9.0, 3.6, 0.0, 180.0);
        }
        _ => k.circle(10.0, 10.0, 7.0),
    }
}

pub fn page_icon(label: &str) -> &'static str {
    match label {
        "Dashboard" => "dashboard",
        "VM Config" => "vmconfig",
        "Commands" => "commands",
        "AI" => "ai",
        "Settings" => "settings",
        "Updates" => "download",
        "Keys" => "keys",
        "Mouse" => "mouse",
        "Macros" => "macros",
        "Quick Type" => "quicktype",
        "Win Apps" => "winapps",
        "VMS" => "vms",
        "Snapshots" => "snapshots",
        "ChangeVM" => "vms",
        "Command Power" => "bolt",
        "OS Voting" => "osvoting",
        "Real PC" => "realpc",
        "System" => "system",
        "OBS" => "obs",
        "Discord" => "bridge",
        "Overlays" => "overlays",
        "Media" => "media",
        "Music Queue" => "music",
        "Chat Tools" => "chattools",
        "Moderation" => "moderation",
        "Plugins" => "plugins",
        "Plugin Market" => "market",
        "Plugin Docs" => "docs",
        "Automation" => "automation",
        "Event Log" => "eventlog",
        "Replay" => "replay",
        "Backup" => "backup",
        "Appearance" => "appearance",
        "Extra Things" => "extra",
        "Help" => "help",
        "Diagnostics" => "diagnostics",
        _ => "sparkle",
    }
}

fn rounded_poly(r: Rect, rad: f32) -> Vec<Pos2> {
    let rad = rad.min(r.width() / 2.0).min(r.height() / 2.0);
    let mut v = Vec::new();
    let corners = [(r.max.x - rad, r.min.y + rad, -90.0f32), (r.max.x - rad, r.max.y - rad, 0.0), (r.min.x + rad, r.max.y - rad, 90.0), (r.min.x + rad, r.min.y + rad, 180.0)];
    for (cx, cy, a0) in corners {
        for i in 0..=8 {
            let a = (a0 + 90.0 * i as f32 / 8.0) * PI / 180.0;
            v.push(pos2(cx + rad * a.cos(), cy + rad * a.sin()));
        }
    }
    v
}

pub fn gradient_fill(p: &Painter, poly: &[Pos2], top: f32, bottom: f32, c0: Color32, c1: Color32) {
    if poly.len() < 3 {
        return;
    }
    let mut m = Mesh::default();
    let cx = poly.iter().map(|q| q.x).sum::<f32>() / poly.len() as f32;
    let cy = poly.iter().map(|q| q.y).sum::<f32>() / poly.len() as f32;
    let col = |y: f32| super::theme::mix(c0, c1, (y - top) / (bottom - top).max(1.0));
    m.colored_vertex(pos2(cx, cy), col(cy));
    for q in poly {
        m.colored_vertex(*q, col(q.y));
    }
    let n = poly.len() as u32;
    for i in 0..n {
        m.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(m));
}

pub fn paint_logo(p: &Painter, rect: Rect, caret: f32) {
    let s = rect.width() / 256.0;
    let (ox, oy) = (rect.min.x, rect.min.y);
    let pp = |x: f32, y: f32| pos2(ox + x * s, oy + y * s);
    let small = rect.width() <= 24.0;
    let tile = rounded_poly(rect, 58.0 * s);
    gradient_fill(p, &tile, rect.min.y, rect.max.y, Color32::from_rgb(0x2A, 0x32, 0x3D), Color32::from_rgb(0x0E, 0x12, 0x17));
    p.circle_filled(pp(128.0, 96.0), 110.0 * s, Color32::from_rgba_unmultiplied(242, 165, 58, 16));
    if !small {
        p.add(Shape::closed_line(rounded_poly(rect.shrink(1.5 * s), 57.0 * s), Stroke::new((3.0 * s).max(1.0), Color32::from_rgba_unmultiplied(255, 255, 255, 22))));
    }
    let kz = if rect.width() <= 32.0 { 1.16 } else { 1.0 };
    let sc = |q: Pos2| -> Pos2 {
        let c = pp(128.0, 124.0);
        pos2(c.x + (q.x - c.x) * kz, c.y + (q.y - c.y) * kz)
    };
    let bub = Rect::from_min_max(sc(pp(46.0, 58.0)), sc(pp(210.0, 170.0)));
    let (c0, c1) = (Color32::from_rgb(0xFF, 0xC6, 0x6B), Color32::from_rgb(0xEE, 0x84, 0x20));
    gradient_fill(p, &rounded_poly(bub, 26.0 * s * kz), bub.min.y, bub.max.y + 36.0 * s * kz, c0, c1);
    let tail = [sc(pp(76.0, 150.0)), sc(pp(64.0, 206.0)), sc(pp(118.0, 152.0))];
    gradient_fill(p, &tail, bub.min.y, bub.max.y + 36.0 * s * kz, c0, c1);
    let ink = Color32::from_rgb(0x15, 0x1A, 0x20);
    let w = if small { 19.0 } else { 16.0 } * s * kz;
    let chev = vec![sc(pp(84.0, 90.0)), sc(pp(112.0, 114.0)), sc(pp(84.0, 138.0))];
    p.add(Shape::Path(PathShape { points: chev.clone(), closed: false, fill: Color32::TRANSPARENT, stroke: PathStroke::new(w, ink) }));
    for q in [chev[0], chev[2]] {
        p.circle_filled(q, w / 2.0, ink);
    }
    if caret > 0.02 {
        let c = Color32::from_rgba_unmultiplied(0x15, 0x1A, 0x20, (caret.clamp(0.0, 1.0) * 255.0) as u8);
        let (a, b) = (sc(pp(130.0, 138.0)), sc(pp(170.0, 138.0)));
        p.line_segment([a, b], Stroke::new(w, c));
        p.circle_filled(a, w / 2.0, c);
        p.circle_filled(b, w / 2.0, c);
    }
}
