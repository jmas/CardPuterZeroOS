//! The single screen: pattern on top, a live envelope strip, intensity
//! slider. Enter or Space starts and stops; chips on 5 to 7 step intensity
//! and pattern. Output goes to the Grove port's UART TX pin as PWM.

use crate::grove::{CHUNK_BYTES, CHUNK_MS, Grove, Port};
use crate::pattern::{MODES, mode_index};
use gh0st_app::prelude::*;
use gh0st_app::{Slider, Target, cycle};
use gh0st_ui::canvas::Backdrop;
use gh0st_ui::color::{rgb, to_rgb8};
use gh0st_ui::theme::{Palette, parse_palette};
use gh0st_ui::widgets;
use gh0st_ui::{Color, Rect, Theme};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;

const APP_ICON: &str = "vibrate";
const SET_PREFIX: &str = "cpz-vibra";

/// The app's own look: warm charcoal with the icon's device red and wave
/// orange, on every OS palette.
const VIBRA_PALETTE: &str = "\
base = Gruvbox Dark
bg = #140b09
surface = #26140f
fg = #f8ebe4
muted = #c49b90
accent = #ef4444
accent_fg = #140b09
info = #f59e0b
warning = #fbbf24
critical = #f87171
ok = #fb923c
border = #4a2a20
tint1 = #ef4444
tint2 = #f97316
tint3 = #fb923c
tint4 = #fbbf24
tint5 = #fda4af
tint6 = #c2410c
";

fn palette() -> Palette {
    static PALETTE: OnceLock<Palette> = OnceLock::new();
    *PALETTE.get_or_init(|| parse_palette(VIBRA_PALETTE, "Vibra").unwrap_or(gh0st_ui::theme::MINT))
}

fn wave_ink(t: &Theme) -> gh0st_ui::Color {
    t.c.tints[1]
}
const HIT_POWER: u32 = 1;
const HIT_LEVEL: u32 = 2;

const POWER: u32 = 10;
const PATTERN: u32 = 11;
const LEVEL: u32 = 12;
const LESS: u32 = 13;
const MORE: u32 = 14;
const PORT: u32 = 15;

const WAVE_H: i32 = 44;
const BARS: usize = 48;

pub struct Vibra {
    mode: usize,
    level: u8,
    port: Port,
    on: bool,
    phase: f32,
    grove: Grove,
    timer: Option<Timer>,
    bg: RefCell<Option<Lines>>,
}

struct Lines {
    w: i32,
    h: i32,
    back: Rc<Backdrop>,
}

impl Default for Vibra {
    fn default() -> Self {
        Vibra::new()
    }
}

impl Vibra {
    pub fn new() -> Vibra {
        Vibra::with_grove(Grove::new())
    }

    /// No hardware: the screen and timers run as on the device.
    pub fn silent() -> Vibra {
        Vibra::with_grove(Grove::mock())
    }

    fn with_grove(grove: Grove) -> Vibra {
        Vibra {
            mode: 0,
            level: 5,
            port: Port::Grove,
            on: false,
            phase: 0.0,
            grove,
            timer: None,
            bg: RefCell::new(None),
        }
    }

    pub fn mode(&self) -> usize {
        self.mode
    }

    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    fn load(&mut self, cx: &mut Cx) {
        let mode = cx
            .settings()
            .get_str(&format!("{SET_PREFIX}.mode"))
            .and_then(mode_index)
            .unwrap_or(self.mode);
        let level = cx
            .settings()
            .get_int(&format!("{SET_PREFIX}.level"))
            .map(|v| v.clamp(1, 10) as u8)
            .unwrap_or(self.level);
        let port = cx
            .settings()
            .get_str(&format!("{SET_PREFIX}.port"))
            .and_then(Port::from_name)
            .unwrap_or(self.port);
        self.mode = mode;
        self.level = level;
        self.port = port;
        self.grove.set_port(port);
        self.phase = 0.0;
    }

    fn save(&mut self, cx: &mut Cx) {
        let s = cx.settings();
        s.set_str(&format!("{SET_PREFIX}.mode"), MODES[self.mode].name);
        s.set_int(&format!("{SET_PREFIX}.level"), self.level as i64);
        s.set_str(&format!("{SET_PREFIX}.port"), self.port.name());
    }

    fn start_engine(&mut self, cx: &mut Cx) {
        self.phase = 0.0;
        let amp = MODES[self.mode].amp(0.0);
        if self.grove.begin(self.level, amp).is_err() {
            cx.toast_tone(
                Tone::Critical,
                "Couldn't start. Check the selected port and its 5 V switch.",
            );
            return;
        }
        self.on = true;
        self.timer = Some(cx.every(CHUNK_MS));
        cx.keep_awake(true);
    }

    fn stop_engine(&mut self, cx: &mut Cx) {
        if let Some(t) = self.timer.take() {
            cx.cancel(t);
        }
        self.grove.stop();
        let was = self.on;
        self.on = false;
        self.phase = 0.0;
        if was {
            cx.keep_awake(false);
        }
    }

    fn toggle(&mut self, cx: &mut Cx) {
        if self.on {
            self.stop_engine(cx);
        } else {
            self.start_engine(cx);
        }
    }

    fn change_mode(&mut self, delta: i32, cx: &mut Cx) {
        self.mode = cycle(self.mode, delta, MODES.len());
        self.phase = 0.0;
        self.grove.reset_dither();
        self.save(cx);
    }

    fn set_level(&mut self, level: u8, cx: &mut Cx) {
        let level = level.clamp(1, 10);
        if level != self.level {
            self.level = level;
            self.save(cx);
        }
    }

    fn step_level(&mut self, up: bool, cx: &mut Cx) {
        let level = if up {
            self.level.saturating_add(1).min(10)
        } else {
            self.level.saturating_sub(1).max(1)
        };
        self.set_level(level, cx);
    }

    fn change_port(&mut self, delta: i32, cx: &mut Cx) {
        let i = Port::ALL.iter().position(|&p| p == self.port).unwrap_or(0);
        let i = cycle(i, delta, Port::ALL.len());
        self.port = Port::ALL[i];
        self.grove.set_port(self.port);
        self.save(cx);
    }

    fn phase_u(&self) -> f32 {
        let period = MODES[self.mode].period;
        (self.phase / period).rem_euclid(1.0)
    }
}

impl Page for Vibra {
    fn title(&self) -> &str {
        "Vibra"
    }

    fn icon(&self) -> &str {
        APP_ICON
    }

    fn palette(&self) -> Option<Palette> {
        Some(palette())
    }

    fn about(&self) -> &str {
        "Patterns and intensity on the Grove port or the top header. The signal is G14 TXD: Grove yellow or top pin 12."
    }

    fn quiet(&self) -> bool {
        true
    }

    fn bars(&self) -> Bars {
        Bars::top()
            .chip(
                5,
                Chip::new("minus", "Less")
                    .runs(LESS)
                    .disabled(self.level <= 1),
            )
            .chip(6, Chip::new("repeat", "Mode").runs(PATTERN))
            .chip(
                7,
                Chip::new("plus", "More")
                    .runs(MORE)
                    .disabled(self.level >= 10),
            )
    }

    fn commands(&self, c: &mut Commands) {
        c.group("Vibra");
        c.add(Command::toggle(POWER, "Power", self.on).keys("Enter Space"));
        c.add(Command::choice(PATTERN, "Pattern", MODES[self.mode].name).keys("z c"));
        c.add(Command::choice(LEVEL, "Intensity", format!("{} / 10", self.level)).keys("x f"));
        c.add(Command::choice(PORT, "Port", self.port.name()));
        c.add(Command::action(LESS, "Lower intensity").keys_only());
        c.add(Command::action(MORE, "Higher intensity").keys_only());
    }

    fn command(&mut self, id: u32, step: Step, cx: &mut Cx) {
        let fwd = !matches!(step, Step::Prev);
        match id {
            POWER => self.toggle(cx),
            PATTERN => self.change_mode(if fwd { 1 } else { -1 }, cx),
            LEVEL => self.step_level(fwd, cx),
            LESS => self.step_level(false, cx),
            MORE => self.step_level(true, cx),
            PORT => self.change_port(if fwd { 1 } else { -1 }, cx),
            _ => {}
        }
    }

    fn start(&mut self, cx: &mut Cx) {
        self.load(cx);
    }

    fn stop(&mut self, cx: &mut Cx) {
        self.stop_engine(cx);
    }

    fn covered(&mut self, cx: &mut Cx) {
        self.stop_engine(cx);
    }

    fn front(&mut self, front: bool, cx: &mut Cx) {
        if !front {
            self.stop_engine(cx);
        }
    }

    fn locked(&mut self, locked: bool, cx: &mut Cx) {
        if locked {
            self.stop_engine(cx);
        }
    }

    fn timer(&mut self, timer: Timer, cx: &mut Cx) {
        if self.timer != Some(timer) || !self.on {
            return;
        }
        let mode = MODES[self.mode];
        self.phase += CHUNK_MS as f32 / 1000.0;
        while self.phase >= mode.period {
            self.phase -= mode.period;
        }
        let amp = mode.amp(self.phase / mode.period);
        if self.grove.write(self.level, amp, CHUNK_BYTES).is_err() {
            self.stop_engine(cx);
            cx.toast_tone(Tone::Critical, "Output stopped. Check the selected port.");
        }
    }

    fn pointer(&mut self, e: &Pointer, cx: &mut Cx) -> bool {
        let held = matches!(e.kind, PointerKind::Press | PointerKind::Move);
        match (e.kind, e.target) {
            (_, Some(Target::Raw(HIT_LEVEL))) if held => {
                let mut s = Slider::new(10, (self.level - 1) as usize);
                if s.point(e) {
                    self.set_level(s.at() as u8 + 1, cx);
                }
                true
            }
            (PointerKind::Press, Some(Target::Raw(HIT_POWER))) => {
                self.toggle(cx);
                true
            }
            _ => false,
        }
    }

    fn draw(&self, ui: &mut Ui) {
        let t = *ui.theme();
        let area = ui.area();
        let bounds = ui.canvas().bounds();
        if ui.covered() {
            // The menu or another cover fills the content area; drop the
            // backdrop so the status and action bars stay plain too.
            ui.canvas().set_backdrop(None);
        } else {
            let mut slot = self.bg.borrow_mut();
            if slot
                .as_ref()
                .is_none_or(|b| b.w != bounds.w || b.h != bounds.h)
            {
                let n = (bounds.w.max(0) * bounds.h.max(0)) as usize;
                *slot = Some(Lines {
                    w: bounds.w,
                    h: bounds.h,
                    back: Rc::new(Backdrop {
                        back: background(bounds.w, bounds.h, &t.c),
                        frost: Rc::new(vec![t.c.surface; n]),
                    }),
                });
            }
            if let Some(b) = slot.as_ref() {
                let c = ui.canvas();
                let old = c.set_clip(bounds);
                c.set_backdrop(Some(b.back.clone()));
                c.clear(bounds, t.c.bg);
                c.set_clip(old);
            }
        }
        let (x, w) = ui.column();
        let y = area.y + t.m.margin_v;

        let head = Rect::new(x, y, w, t.m.head_h);
        ui.hit(head, Target::Raw(HIT_POWER));
        {
            let c = ui.canvas();
            widgets::text_in(c, t.f.title, head, MODES[self.mode].name, t.c.fg);
            let (word, color) = if self.on {
                ("ON", wave_ink(&t))
            } else {
                ("OFF", t.c.muted)
            };
            widgets::text_right(c, t.f.small_bold, x + w, head, word, color);
        }

        let wave = Rect::new(x, head.bottom() + 2, w, WAVE_H);
        ui.hit(wave, Target::Raw(HIT_POWER));
        draw_wave(ui.canvas(), &t, wave, self.mode, self.on, self.phase_u());

        let row = Rect::new(x, wave.bottom() + 4, w, t.m.line_h);
        ui.hit(row, Target::Raw(HIT_POWER));
        {
            let c = ui.canvas();
            widgets::text_in(c, t.f.small, row, "Intensity", t.c.muted);
            let value = format!("{} / 10", self.level);
            widgets::text_right(c, t.f.small_bold, x + w, row, &value, t.c.fg);
        }

        let slider_rect = Rect::new(x, row.bottom(), w, t.m.slider_h);
        let slider = Slider::new(10, (self.level - 1) as usize).tick(4);
        ui.slider(slider_rect, &slider, t.c.accent, HIT_LEVEL);
    }
}

fn f3(c: Color) -> [f32; 3] {
    let [r, g, b] = to_rgb8(c);
    [r as f32, g as f32, b as f32]
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Water-ripple contour lines of a vibration field, red near the centre
/// and orange farther out, over a warm ground. Fills the whole screen and
/// is baked once for its size.
fn background(w: i32, h: i32, p: &Palette) -> Vec<Color> {
    let (wf, hf) = (w.max(1) as f32, h.max(1) as f32);
    let (cx, cy) = (wf / 2.0, hf / 2.0);
    let bg = f3(p.bg);
    let warm = lerp3(bg, f3(p.tints[1]), 0.45);
    let red = f3(p.accent);
    let orange = f3(p.tints[1]);
    let mut out = Vec::with_capacity((w.max(0) * h.max(0)) as usize);
    for y in 0..h {
        let py = y as f32;
        for x in 0..w {
            let px = x as f32;
            let dx = px - cx;
            let dy = py - cy;
            let r0 = (dx / (wf * 0.55)).hypot(dy / (hf * 0.55));
            let k = 0.42 * (-r0 * r0 * 1.6).exp();
            let mut c = lerp3(bg, warm, k.clamp(0.0, 1.0));
            let r = dx.hypot(dy);
            let wob =
                4.0 * (dx * 0.055 + dy * 0.032 + 0.5).sin() + 2.2 * (dy * 0.06 - dx * 0.025).cos();
            let z = r + wob;
            let t = (z * 0.072).rem_euclid(1.0);
            let dl = (t - 0.5).abs() * 2.0;
            let ink = (1.0 - smooth((1.0 - dl) / 0.15)) * 0.27;
            let col = lerp3(red, orange, smooth((r - 18.0) / 70.0));
            c = lerp3(c, col, ink);
            out.push(rgb(
                c[0].clamp(0.0, 255.0) as u8,
                c[1].clamp(0.0, 255.0) as u8,
                c[2].clamp(0.0, 255.0) as u8,
            ));
        }
    }
    out
}

fn draw_wave(c: &mut gh0st_ui::Canvas, t: &Theme, r: Rect, mode: usize, on: bool, phase: f32) {
    c.hline(r.x, r.right(), r.bottom() - 1, t.c.border);
    let gap = 2;
    let bar_w = ((r.w - (BARS as i32 - 1) * gap) / BARS as i32).max(1);
    let used = BARS as i32 * bar_w + (BARS as i32 - 1) * gap;
    let x0 = r.x + (r.w - used) / 2;
    let max_h = (r.h - 2).max(1);
    for i in 0..BARS {
        let u = (i as f32 + 0.5) / BARS as f32;
        let amp = MODES[mode].amp(u);
        let h = (amp * max_h as f32).round() as i32;
        if h <= 0 {
            continue;
        }
        let color = if !on {
            t.c.soft()
        } else if u <= phase {
            wave_ink(t)
        } else {
            t.c.border
        };
        let bx = x0 + i as i32 * (bar_w + gap);
        c.fill(Rect::new(bx, r.bottom() - 1 - h, bar_w, h), color);
    }
}
