use egui::{Color32, FontFamily, FontId};
use once_cell::sync::Lazy;
use parking_lot::RwLock;

#[derive(Clone, Copy, Debug)]
pub struct T {
    pub dark: bool,
    pub bg: Color32,
    pub side: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub raised: Color32,
    pub line: Color32,
    pub input: Color32,
    pub hi: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub ok: Color32,
    pub bad: Color32,
    pub warn: Color32,
    pub violet: Color32,
    pub info: Color32,
    pub accent: Color32,
}

const fn h(x: u32) -> Color32 {
    Color32::from_rgb((x >> 16) as u8, (x >> 8) as u8, x as u8)
}

#[allow(clippy::too_many_arguments)]
const fn mk(dark: bool, c: [u32; 17]) -> T {
    T {
        dark,
        bg: h(c[0]),
        side: h(c[1]),
        panel: h(c[2]),
        card: h(c[3]),
        raised: h(c[4]),
        line: h(c[5]),
        input: h(c[6]),
        hi: h(c[7]),
        text: h(c[8]),
        muted: h(c[9]),
        faint: h(c[10]),
        ok: h(c[11]),
        bad: h(c[12]),
        warn: h(c[13]),
        violet: h(c[14]),
        info: h(c[15]),
        accent: h(c[16]),
    }
}

pub struct ThemeDef {
    pub key: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub t: T,
}

pub const THEMES: &[ThemeDef] = &[
    ThemeDef { key: "original", name: "Studio", desc: "Graphite desk, amber tally accents. The default.", t: mk(true, [0x111418, 0x0D1014, 0x13171C, 0x181D23, 0x222930, 0x29313B, 0x0C0F12, 0xF2F4F7, 0xD3D8DF, 0x8C95A3, 0x5E6673, 0x3DBE7E, 0xE5484D, 0xE9A23B, 0xA08CF2, 0x5AA9E6, 0xF2A53A]) },
    ThemeDef { key: "light", name: "Studio light", desc: "The same desk in daylight.", t: mk(false, [0xF1F2F4, 0xE7E9ED, 0xFAFAFB, 0xFFFFFF, 0xE8EBEF, 0xD4D9E0, 0xFFFFFF, 0x0E1116, 0x2B313B, 0x5E6673, 0x8D95A1, 0x1E9A62, 0xD3343A, 0xB5730A, 0x6A55D8, 0x2F7FC1, 0xE59A2F]) },
    ThemeDef { key: "zinc", name: "Zinc", desc: "The previous neutral black look.", t: mk(true, [0x09090B, 0x0C0C11, 0x0F0F15, 0x18181B, 0x27272A, 0x27272A, 0x09090B, 0xFAFAFA, 0xD4D4D8, 0xA1A1AA, 0x71717A, 0x10B981, 0xEF4444, 0xF59E0B, 0x8B5CF6, 0x3B82F6, 0x00E5FF]) },
    ThemeDef { key: "better", name: "Midnight", desc: "Deep navy, softer contrast.", t: mk(true, [0x0B0D14, 0x0D1018, 0x11141D, 0x151823, 0x1F2433, 0x232838, 0x090B11, 0xF3F5FA, 0xE0E4EE, 0x8D93A6, 0x5C6275, 0x34C38F, 0xF0606A, 0xF2B33D, 0x9B8CFF, 0x5B9DFF, 0x7AA2FF]) },
    ThemeDef { key: "god", name: "Violet", desc: "Dark plum with a violet accent.", t: mk(true, [0x0C0914, 0x0B0818, 0x120E20, 0x171127, 0x231B38, 0x2B2145, 0x0A0712, 0xF6F2FF, 0xE4DDF7, 0x9A8FB8, 0x655B82, 0x3CC98E, 0xF0607A, 0xF0B04A, 0xB79CFF, 0x7FA8FF, 0xB79CFF]) },
    ThemeDef { key: "glass", name: "Glass", desc: "Cool blue steel.", t: mk(true, [0x0A0E16, 0x0A0F1A, 0x111827, 0x141A28, 0x1E2638, 0x2A3550, 0x080C14, 0xF2F6FF, 0xDCE4F5, 0x8FA0BF, 0x5A6884, 0x3CC79A, 0xF2646E, 0xF2B34A, 0xA38CFF, 0x38BDF8, 0x38BDF8]) },
    ThemeDef { key: "aurora", name: "Aurora", desc: "Ink with a green signal accent.", t: mk(true, [0x0A0D10, 0x080B0E, 0x0F1418, 0x131A1F, 0x1C252C, 0x26323A, 0x080B0D, 0xEEF6F3, 0xD2E0DB, 0x86A098, 0x566962, 0x3DD68C, 0xF0646C, 0xE8B04A, 0xA08CF2, 0x5AB8E6, 0x3DD6A4]) },
    ThemeDef { key: "daylight", name: "Daylight", desc: "Bright paper with a blue accent.", t: mk(false, [0xEDEFF5, 0xF7F8FC, 0xFFFFFF, 0xFBFCFE, 0xE6E9F0, 0xD5DAE5, 0xFFFFFF, 0x0A0D12, 0x20252E, 0x565C6B, 0x8A91A0, 0x17935B, 0xCF3036, 0xA86A08, 0x6B54D6, 0x1F6FC2, 0x2F7FD8]) },
];

pub const ACCENTS: &[(&str, Option<u32>)] = &[
    ("Theme default", None),
    ("Amber", Some(0xF2A53A)),
    ("Signal red", Some(0xE5484D)),
    ("Green", Some(0x3DBE7E)),
    ("Cyan", Some(0x22C3E6)),
    ("Blue", Some(0x5B8CFF)),
    ("Violet", Some(0x9D7BFF)),
    ("Pink", Some(0xEC5FA8)),
    ("Teal", Some(0x2CB9A6)),
];

pub struct Cur {
    pub t: T,
    pub key: String,
    pub delta: f32,
}

pub static CUR: Lazy<RwLock<Cur>> = Lazy::new(|| RwLock::new(Cur { t: THEMES[0].t, key: "original".into(), delta: 0.0 }));

pub fn t() -> T {
    CUR.read().t
}

pub fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    u32::from_str_radix(s, 16).ok().map(h)
}

pub fn apply(key: &str, accent: Option<&str>, delta: i64) {
    let def = THEMES.iter().find(|d| d.key == key).unwrap_or(&THEMES[0]);
    let mut t = def.t;
    if let Some(a) = accent.and_then(parse_hex) {
        t.accent = a;
    }
    let mut c = CUR.write();
    c.t = t;
    c.key = def.key.to_string();
    c.delta = (delta.clamp(-2, 4)) as f32;
}

pub fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    let k = k.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

fn pt(size: f32) -> f32 {
    (size + CUR.read().delta) * 1.333
}

pub fn ui(size: f32) -> FontId {
    FontId::new(pt(size), FontFamily::Proportional)
}
pub fn semi(size: f32) -> FontId {
    FontId::new(pt(size), FontFamily::Name("semi".into()))
}
pub fn bold(size: f32) -> FontId {
    FontId::new(pt(size), FontFamily::Name("bold".into()))
}
pub fn display(size: f32) -> FontId {
    FontId::new(pt(size), FontFamily::Name("display".into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::new(pt(size), FontFamily::Monospace)
}
pub fn mono_bold(size: f32) -> FontId {
    FontId::new(pt(size), FontFamily::Name("monob".into()))
}

pub fn name_color(name: &str) -> Color32 {
    let mut hsh: u32 = 2166136261;
    for b in name.to_lowercase().bytes() {
        hsh = (hsh ^ b as u32).wrapping_mul(16777619);
    }
    let palette = [0xF2A53A, 0x5AA9E6, 0x3DBE7E, 0xA08CF2, 0xE5707A, 0x2CB9A6, 0xEC5FA8, 0xE9C46A, 0x7FB3FF, 0x9AD86F, 0xF08C4B, 0xB79CFF];
    h(palette[(hsh % palette.len() as u32) as usize])
}

fn load_sys(paths: &[&str]) -> Option<Vec<u8>> {
    for p in paths {
        if let Ok(b) = std::fs::read(p) {
            if b.len() > 1000 {
                return Some(b);
            }
        }
    }
    None
}

pub fn install_fonts(ctx: &egui::Context) {
    use egui::{FontData, FontDefinitions};
    use std::sync::Arc;
    let mut fd = FontDefinitions::default();
    let win = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let wf = |f: &str| format!(r"{}\Fonts\{}", win, f);
    let seg = if cfg!(windows) && std::env::var("YT2VM_FONT").map(|v| v != "inter").unwrap_or(true) {
        load_sys(&[&wf("segoeui.ttf")]).map(|r| (r, load_sys(&[&wf("seguisb.ttf")]), load_sys(&[&wf("segoeuib.ttf")])))
    } else {
        None
    };
    let (reg, sb, bd): (Vec<u8>, Vec<u8>, Vec<u8>) = match seg {
        Some((r, s, b)) => {
            let s = s.unwrap_or_else(|| r.clone());
            let b = b.unwrap_or_else(|| s.clone());
            (r, s, b)
        }
        None => (
            include_bytes!("../../assets/fonts/Inter-Regular.otf").to_vec(),
            include_bytes!("../../assets/fonts/Inter-SemiBold.otf").to_vec(),
            include_bytes!("../../assets/fonts/Inter-Bold.otf").to_vec(),
        ),
    };
    let disp = if cfg!(windows) { load_sys(&[&wf("seguisb.ttf")]) } else { None }.unwrap_or_else(|| include_bytes!("../../assets/fonts/InterDisplay-SemiBold.otf").to_vec());
    let mono = if cfg!(windows) { load_sys(&[&wf("CascadiaMono.ttf"), &wf("CascadiaCode.ttf"), &wf("consola.ttf")]) } else { None }
        .unwrap_or_else(|| include_bytes!("../../assets/fonts/DejaVuSansMono.ttf").to_vec());
    let monob = if cfg!(windows) { load_sys(&[&wf("consolab.ttf")]) } else { None }.unwrap_or_else(|| include_bytes!("../../assets/fonts/DejaVuSansMono-Bold.ttf").to_vec());
    fd.font_data.insert("ui".into(), Arc::new(FontData::from_owned(reg)));
    fd.font_data.insert("semi".into(), Arc::new(FontData::from_owned(sb)));
    fd.font_data.insert("bold".into(), Arc::new(FontData::from_owned(bd)));
    fd.font_data.insert("display".into(), Arc::new(FontData::from_owned(disp)));
    fd.font_data.insert("mono".into(), Arc::new(FontData::from_owned(mono)));
    fd.font_data.insert("monob".into(), Arc::new(FontData::from_owned(monob)));
    let fallback: Vec<String> = fd.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mono_fb: Vec<String> = fd.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let with = |first: &str, fb: &Vec<String>| {
        let mut v = vec![first.to_string()];
        v.extend(fb.iter().cloned());
        v
    };
    fd.families.insert(FontFamily::Proportional, with("ui", &fallback));
    fd.families.insert(FontFamily::Monospace, with("mono", &mono_fb));
    fd.families.insert(FontFamily::Name("semi".into()), with("semi", &fallback));
    fd.families.insert(FontFamily::Name("bold".into()), with("bold", &fallback));
    fd.families.insert(FontFamily::Name("display".into()), with("display", &fallback));
    fd.families.insert(FontFamily::Name("monob".into()), with("monob", &mono_fb));
    ctx.set_fonts(fd);
}

pub fn visuals(ctx: &egui::Context) {
    let t = t();
    let mut v = if t.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = t.bg;
    v.window_fill = t.panel;
    v.extreme_bg_color = t.input;
    v.faint_bg_color = t.card;
    v.code_bg_color = t.input;
    v.selection.bg_fill = alpha(t.accent, 0.35);
    v.selection.stroke = egui::Stroke::new(1.0_f32, t.accent);
    v.hyperlink_color = t.accent;
    v.text_cursor.stroke = egui::Stroke::new(2.0_f32, t.accent);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = t.card;
    w.noninteractive.weak_bg_fill = t.card;
    w.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, t.line);
    w.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, t.text);
    for (st, bg, line, fg) in [
        (&mut w.inactive, t.raised, t.line, t.hi),
        (&mut w.hovered, mix(t.raised, t.hi, 0.06), mix(t.line, t.accent, 0.5), t.hi),
        (&mut w.active, mix(t.raised, t.hi, 0.1), t.accent, t.hi),
        (&mut w.open, t.raised, t.accent, t.hi),
    ] {
        st.bg_fill = bg;
        st.weak_bg_fill = bg;
        st.bg_stroke = egui::Stroke::new(1.0_f32, line);
        st.fg_stroke = egui::Stroke::new(1.4_f32, fg);
        st.corner_radius = egui::CornerRadius::same(8);
    }
    v.window_corner_radius = egui::CornerRadius::same(12);
    v.menu_corner_radius = egui::CornerRadius::same(10);
    v.window_stroke = egui::Stroke::new(1.0_f32, t.line);
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: alpha(Color32::BLACK, if t.dark { 0.45 } else { 0.15 }) };
    ctx.set_visuals(v);
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = egui::vec2(8.0, 8.0);
    s.spacing.button_padding = egui::vec2(12.0, 6.0);
    s.spacing.interact_size.y = 30.0;
    s.spacing.scroll = egui::style::ScrollStyle::thin();
    s.text_styles.insert(egui::TextStyle::Body, ui(10.0));
    s.text_styles.insert(egui::TextStyle::Button, semi(9.5));
    s.text_styles.insert(egui::TextStyle::Monospace, mono(9.5));
    s.text_styles.insert(egui::TextStyle::Small, ui(8.5));
    s.text_styles.insert(egui::TextStyle::Heading, display(16.0));
    ctx.set_style(s);
}
