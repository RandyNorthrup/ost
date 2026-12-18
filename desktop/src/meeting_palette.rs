// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
//
// Portions ported from FAST (https://github.com/microsoft/fast), its colour
// library and adaptive colour recipes:
// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License (desktop/assets/LICENSE-fast).

//! A meeting theme's shades, as Teams 26304 makes them (TASK-0780).
//!
//! Teams doesn't paint a theme's accent as it is. Its meeting branding
//! provider (bundle chunk 730057, `meeting-branding-v9-provider`) builds
//! FAST's adaptive colours instead:
//! - the accent palette: about 55 swatches from white to black through
//!   the accent, a contrast step apart;
//! - the fill colour: the reference colour, ECS
//!   `meetingBrandingThemeReferenceColorLight` / `…Dark`, by default
//!   #F5F5F5 / #1F1F1F;
//! - FAST's accent fill and accent foreground recipes over the two, with
//!   their deltas and minimum contrasts, which ECS
//!   `meetingBrandingThemeConfiguration` can override.
//!
//! It maps the results onto Fluent's brand tokens:
//! - colorBrandBackground (Join now), Hover, Pressed and Selected:
//!   accentFill rest, hover, active and focus;
//! - colorBrandForeground1, the links and colorCompoundBrandBackground
//!   (the toggles, the chosen radio): accentForeground rest, and its hover
//!   for a hovered link;
//! - colorNeutralForegroundOnBrand: foregroundOnAccent.
//!
//! Checked live on 2026-12-17: #167878 on #F5F5F5 gave Join now #1C6463
//! (hovered #206D6C) and the toggle, radio and links #247A7A.

use serde::Serialize;

/// JavaScript's Math.round (halves go up), so the port rounds as FAST does.
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

fn round_to(v: f64, places: i32) -> f64 {
    let k = 10f64.powi(places);
    js_round(v * k) / k
}

/// FAST's `lerp`: `min` at or below 0, `max` at or above 1.
fn lerp(t: f64, min: f64, max: f64) -> f64 {
    if t.is_nan() || t <= 0.0 {
        min
    } else if t >= 1.0 {
        max
    } else {
        min + t * (max - min)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rgb {
    r: f64,
    g: f64,
    b: f64,
}

impl Rgb {
    const BLACK: Rgb = Rgb {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    };
    const WHITE: Rgb = Rgb {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    };

    fn parse(hex: &str) -> Option<Rgb> {
        let h = hex.strip_prefix('#').unwrap_or(hex);
        if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let c = |i: usize| {
            u8::from_str_radix(&h[i..i + 2], 16)
                .ok()
                .map(|v| f64::from(v) / 255.0)
        };
        Some(Rgb {
            r: c(0)?,
            g: c(2)?,
            b: c(4)?,
        })
    }

    fn map(self, f: impl Fn(f64) -> f64) -> Rgb {
        Rgb {
            r: f(self.r),
            g: f(self.g),
            b: f(self.b),
        }
    }

    fn clamp(self) -> Rgb {
        self.map(|v| v.clamp(0.0, 1.0))
    }

    fn round4(self) -> Rgb {
        self.map(|v| round_to(v, 4))
    }

    /// FAST's `interpolateRGB`.
    fn mix(t: f64, a: Rgb, b: Rgb) -> Rgb {
        if t.is_nan() || t <= 0.0 {
            a
        } else if t >= 1.0 {
            b
        } else {
            Rgb {
                r: lerp(t, a.r, b.r),
                g: lerp(t, a.g, b.g),
                b: lerp(t, a.b, b.b),
            }
        }
    }

    fn hex(self) -> String {
        let byte = |v: f64| js_round((v * 255.0).clamp(0.0, 255.0)) as u8;
        format!(
            "#{:02X}{:02X}{:02X}",
            byte(self.r),
            byte(self.g),
            byte(self.b)
        )
    }
}

const WHITE_POINT: (f64, f64, f64) = (0.95047, 1.0, 1.08883);
const LAB_EPSILON: f64 = 216.0 / 24389.0;
const LAB_KAPPA: f64 = 24389.0 / 27.0;

fn rgb_to_lab(c: Rgb) -> (f64, f64, f64) {
    let lin = |v: f64| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
    let x = 0.4124564 * r + 0.3575761 * g + 0.1804375 * b;
    let y = 0.2126729 * r + 0.7151522 * g + 0.072175 * b;
    let z = 0.0193339 * r + 0.119192 * g + 0.9503041 * b;
    let f = |v: f64| {
        if v > LAB_EPSILON {
            v.powf(1.0 / 3.0)
        } else {
            (LAB_KAPPA * v + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (
        f(x / WHITE_POINT.0),
        f(y / WHITE_POINT.1),
        f(z / WHITE_POINT.2),
    );
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

fn lab_to_rgb(l: f64, a: f64, b: f64) -> Rgb {
    let fy = (l + 16.0) / 116.0;
    let fx = fy + a / 500.0;
    let fz = fy - b / 200.0;
    let (x3, y3, z3) = (fx.powi(3), fy.powi(3), fz.powi(3));
    let x = WHITE_POINT.0
        * if x3 > LAB_EPSILON {
            x3
        } else {
            (116.0 * fx - 16.0) / LAB_KAPPA
        };
    let y = WHITE_POINT.1
        * if l > LAB_EPSILON * LAB_KAPPA {
            y3
        } else {
            l / LAB_KAPPA
        };
    let z = WHITE_POINT.2
        * if z3 > LAB_EPSILON {
            z3
        } else {
            (116.0 * fz - 16.0) / LAB_KAPPA
        };
    let gamma = |v: f64| {
        if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        }
    };
    Rgb {
        r: gamma(3.2404542 * x - 1.5371385 * y - 0.4985314 * z),
        g: gamma(-0.969266 * x + 1.8760108 * y + 0.041556 * z),
        b: gamma(0.0556434 * x - 0.2040259 * y + 1.0572252 * z),
    }
}

/// Hue (degrees), saturation and lightness.
fn rgb_to_hsl(c: Rgb) -> (f64, f64, f64) {
    let max = c.r.max(c.g).max(c.b);
    let min = c.r.min(c.g).min(c.b);
    let d = max - min;
    let mut h = 0.0;
    if d != 0.0 {
        // (JavaScript's % keeps the dividend's sign, as Rust's does.)
        h = if max == c.r {
            60.0 * (((c.g - c.b) / d) % 6.0)
        } else if max == c.g {
            60.0 * ((c.b - c.r) / d + 2.0)
        } else {
            60.0 * ((c.r - c.g) / d + 4.0)
        };
    }
    if h < 0.0 {
        h += 360.0;
    }
    let l = (max + min) / 2.0;
    let s = if d == 0.0 {
        0.0
    } else {
        d / (1.0 - (2.0 * l - 1.0).abs())
    };
    (h, s, l)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else if h < 360.0 {
        (c, 0.0, x)
    } else {
        (0.0, 0.0, 0.0)
    };
    Rgb {
        r: r + m,
        g: g + m,
        b: b + m,
    }
}

/// A colour with its WCAG relative luminance (FAST's SwatchRGB).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Swatch {
    rgb: Rgb,
    luminance: f64,
}

impl Swatch {
    fn new(rgb: Rgb) -> Swatch {
        let lin = |v: f64| {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let luminance = 0.2126 * lin(rgb.r) + 0.7152 * lin(rgb.g) + 0.0722 * lin(rgb.b);
        Swatch { rgb, luminance }
    }

    fn contrast(&self, other: &Swatch) -> f64 {
        let (hi, lo) = if self.luminance > other.luminance {
            (self.luminance, other.luminance)
        } else {
            (other.luminance, self.luminance)
        };
        (hi + 0.05) / (lo + 0.05)
    }
}

/// FAST's direction away from a colour: darker (+1) from a light one,
/// lighter (-1) from a dark one.
fn direction(s: &Swatch) -> isize {
    let middle = (-0.1 + 0.21f64.sqrt()) / 2.0;
    if s.luminance <= middle { -1 } else { 1 }
}

/// A palette: swatches from lightest (0) to darkest. FAST finds a swatch's
/// place by identity, else by the nearest luminance, and remembers a
/// luminance's place once found; places stand in for identity here.
struct Palette {
    swatches: Vec<Swatch>,
    places: std::cell::RefCell<Vec<(u64, usize)>>,
}

enum Of<'a> {
    /// One of this palette's own swatches, at this place.
    Own(usize),
    /// A colour from elsewhere (the reference colour).
    Other(&'a Swatch),
}

impl Palette {
    fn new(swatches: Vec<Swatch>) -> Palette {
        Palette {
            swatches,
            places: Default::default(),
        }
    }

    fn last(&self) -> usize {
        self.swatches.len() - 1
    }

    fn swatch(&self, of: &Of) -> Swatch {
        match of {
            Of::Own(i) => self.swatches[*i],
            Of::Other(s) => **s,
        }
    }

    fn closest_index_of(&self, of: &Of) -> usize {
        let key = self.swatch(of).luminance.to_bits();
        if let Some(&(_, i)) = self.places.borrow().iter().find(|(k, _)| *k == key) {
            return i;
        }
        let i = match of {
            Of::Own(i) => *i,
            Of::Other(s) => {
                let mut best = 0;
                for (i, c) in self.swatches.iter().enumerate() {
                    if (c.luminance - s.luminance).abs()
                        < (self.swatches[best].luminance - s.luminance).abs()
                    {
                        best = i;
                    }
                }
                best
            }
        };
        self.places.borrow_mut().push((key, i));
        i
    }

    fn get(&self, i: isize) -> usize {
        i.clamp(0, self.last() as isize) as usize
    }

    /// The first swatch from `of` on, going `dir` (its own direction by
    /// default), with at least `min` contrast to it; the farthest end when
    /// none has. FAST's `colorContrast` (a binary search: the contrast only
    /// grows that way).
    fn color_contrast(&self, of: &Of, min: f64, start: Option<usize>, dir: Option<isize>) -> usize {
        let reference = self.swatch(of);
        let dir = dir.unwrap_or_else(|| direction(&reference));
        let start = start.unwrap_or_else(|| self.closest_index_of(of));
        let last = self.last();
        // In the walking order (reversed when going lighter): place k is
        // swatch at(k).
        let at = |k: usize| if dir == -1 { last - k } else { k };
        let (mut lo, mut hi) = (if dir == -1 { last - start } else { start }, last);
        while lo < hi {
            let mid = (hi - lo) / 2 + lo;
            if reference.contrast(&self.swatches[at(mid)]) >= min {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        at(lo)
    }
}

/// FAST's base palette for a colour: white to black through its LAB hue,
/// half a step of lightness apart, its saturation kept up.
fn base_palette(source: Rgb) -> Palette {
    let (_, a, b) = rgb_to_lab(source.round4());
    let dark = lab_to_rgb(0.0, a, b).clamp().round4();
    let mid = lab_to_rgb(50.0, a, b).clamp().round4();
    let light = lab_to_rgb(100.0, a, b).clamp().round4();
    let over = if light == Rgb::WHITE { 0.0 } else { 14.0 };
    let under = if dark == Rgb::BLACK { 0.0 } else { 14.0 };
    let ramp = |e: f64| {
        let t = e / 100.0;
        if t > 0.5 { (t - 0.5) / 0.5 } else { 2.0 * t }
    };
    let mid_saturation = rgb_to_hsl(mid).1;
    let mut swatches = Vec::new();
    let mut e = 100.0 + over;
    while e >= -under {
        let c = if e < 0.0 {
            Rgb::mix(e / under + 1.0, Rgb::BLACK, dark)
        } else if e <= 50.0 {
            Rgb::mix(ramp(e), dark, mid)
        } else if e <= 100.0 {
            Rgb::mix(ramp(e), mid, light)
        } else {
            Rgb::mix((e - 100.0) / over, light, Rgb::WHITE)
        };
        // FAST's saturation bump: no swatch less saturated than the middle.
        let (h, s, l) = rgb_to_hsl(c);
        let c = if s < mid_saturation {
            hsl_to_rgb(h, mid_saturation, l)
        } else {
            c
        };
        swatches.push(Swatch::new(c.round4()));
        e -= 0.5;
    }
    Palette::new(swatches)
}

/// FAST's PaletteRGB.from: from the base palette's lightest swatch, each
/// next swatch the first darker one at least 1.05 apart, down to black;
/// the darkest end evened out (`adjustEnd`).
fn accent_palette(source: Rgb) -> Palette {
    const STEP: f64 = 1.05;
    let base = base_palette(source);
    let step = |_: &Swatch| round_to(STEP, 2);
    let mut picked = vec![0usize];
    loop {
        let from = *picked.last().unwrap();
        let next = base.color_contrast(&Of::Own(from), step(&base.swatches[from]), None, Some(1));
        picked.push(next);
        if base.swatches[next].luminance <= 0.0 {
            break;
        }
    }
    // adjustEnd (darker end).
    let n = picked.len();
    let wanted = step(&base.swatches[picked[n - 2]]);
    let end_gap = round_to(
        base.swatches[picked[n - 1]].contrast(&base.swatches[picked[n - 2]]),
        2,
    );
    if n >= 3 && end_gap < wanted {
        picked.pop();
        let from_black = base.color_contrast(&Of::Own(base.last()), wanted, None, Some(-1));
        let e = base.closest_index_of(&Of::Own(from_black));
        let len = picked.len();
        let before = base.closest_index_of(&Of::Own(picked[len - 2]));
        let mut o = 1;
        let first = (len as isize - (e as isize - before as isize) - 1).max(0) as usize;
        for (i, place) in picked.iter_mut().enumerate().skip(first) {
            let here = base.closest_index_of(&Of::Own(*place));
            *place = if i == len - 1 { base.last() } else { here + o };
            o += 1;
        }
    }
    Palette::new(picked.into_iter().map(|i| base.swatches[i]).collect())
}

/// The deltas and minimum contrasts of FAST's accent recipes (Teams'
/// defaults are FAST's), as `meetingBrandingThemeConfiguration` names them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    pub fill_min_contrast: f64,
    pub fill_rest: isize,
    pub fill_hover: isize,
    pub fill_active: isize,
    pub fill_focus: isize,
    pub foreground_min_contrast: f64,
    pub foreground_rest: isize,
    pub foreground_hover: isize,
    pub foreground_active: isize,
    pub foreground_focus: isize,
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe {
            fill_min_contrast: 5.5,
            fill_rest: 0,
            fill_hover: -2,
            fill_active: -5,
            fill_focus: 0,
            foreground_min_contrast: 4.5,
            foreground_rest: 0,
            foreground_hover: 3,
            foreground_active: -8,
            foreground_focus: 0,
        }
    }
}

impl Recipe {
    /// FAST's defaults with ECS `meetingBrandingThemeConfiguration`'s
    /// overrides (a JSON object, or a string holding one: Teams parses it).
    pub fn from_config(config: Option<&serde_json::Value>) -> Recipe {
        let parsed;
        let config = match config {
            Some(serde_json::Value::String(s)) => {
                parsed = serde_json::from_str::<serde_json::Value>(s).ok();
                parsed.as_ref()
            }
            other => other,
        };
        let mut r = Recipe::default();
        let Some(c) = config.and_then(|c| c.as_object()) else {
            return r;
        };
        let num = |k: &str| c.get(k).and_then(|v| v.as_f64());
        let step = |k: &str, d: isize| num(k).map(|v| v as isize).unwrap_or(d);
        r.fill_min_contrast = num("accentFillMinContrast").unwrap_or(r.fill_min_contrast);
        r.fill_rest = step("accentFillRestDelta", r.fill_rest);
        r.fill_hover = step("accentFillHoverDelta", r.fill_hover);
        r.fill_active = step("accentFillActiveDelta", r.fill_active);
        r.fill_focus = step("accentFillFocusDelta", r.fill_focus);
        r.foreground_min_contrast =
            num("accentForegroundMinContrast").unwrap_or(r.foreground_min_contrast);
        r.foreground_rest = step("accentForegroundRestDelta", r.foreground_rest);
        r.foreground_hover = step("accentForegroundHoverDelta", r.foreground_hover);
        r.foreground_active = step("accentForegroundActiveDelta", r.foreground_active);
        r.foreground_focus = step("accentForegroundFocusDelta", r.foreground_focus);
        r
    }
}

/// A theme's shades on one reference colour (light or dark), "#RRGGBB".
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shades {
    pub fill_rest: String,
    pub fill_hover: String,
    pub fill_active: String,
    pub fill_focus: String,
    pub foreground_rest: String,
    pub foreground_hover: String,
    pub foreground_active: String,
    pub foreground_focus: String,
    pub on_fill: String,
}

/// FAST's accent recipe: from the first swatch with `min` contrast to the
/// reference, rest and hover `|rest - hover|` apart (rest the farther one
/// when hover comes back toward the reference), active and focus from rest.
fn accent_recipe(p: &Palette, reference: &Swatch, min: f64, d: [isize; 4]) -> [Swatch; 4] {
    let [rest, hover, active, focus] = d;
    let dir = direction(reference);
    let first = p.color_contrast(&Of::Other(reference), min, None, None);
    let f = p.closest_index_of(&Of::Own(first)) as isize;
    let far = f + dir * (rest - hover).abs();
    let rest_first = if dir == 1 {
        rest < hover
    } else {
        dir * rest > dir * hover
    };
    let (o, u) = if rest_first { (f, far) } else { (far, f) };
    let at = |i: isize| p.swatches[p.get(i)];
    [at(o), at(u), at(o + dir * active), at(o + dir * focus)]
}

/// A theme's shades: `accent` and `reference` as "#RRGGBB" (None when
/// either isn't one).
pub fn shades(accent: &str, reference: &str, recipe: &Recipe) -> Option<Shades> {
    let p = accent_palette(Rgb::parse(accent)?);
    let reference = Swatch::new(Rgb::parse(reference)?);
    let r = recipe;
    let fill = accent_recipe(
        &p,
        &reference,
        r.fill_min_contrast,
        [r.fill_rest, r.fill_hover, r.fill_active, r.fill_focus],
    );
    let fg = accent_recipe(
        &p,
        &reference,
        r.foreground_min_contrast,
        [
            r.foreground_rest,
            r.foreground_hover,
            r.foreground_active,
            r.foreground_focus,
        ],
    );
    // FAST's foreground on accent: white when it reads (4.5:1), else black.
    let white = Swatch::new(Rgb::WHITE);
    let on = if fill[0].contrast(&white) >= 4.5 {
        Rgb::WHITE
    } else {
        Rgb::BLACK
    };
    let h = |s: &Swatch| s.rgb.hex();
    Some(Shades {
        fill_rest: h(&fill[0]),
        fill_hover: h(&fill[1]),
        fill_active: h(&fill[2]),
        fill_focus: h(&fill[3]),
        foreground_rest: h(&fg[0]),
        foreground_hover: h(&fg[1]),
        foreground_active: h(&fg[2]),
        foreground_focus: h(&fg[3]),
        on_fill: on.hex(),
    })
}

/// A theme's shades for the pre-join, with Teams' ECS settings: none when
/// `enableMeetingBrandingThemeColors` is off (Teams' own colours then),
/// none on the light reference when `enableMeetingBrandingThemeLight` is
/// off. Both default on: the tenant's Teams applied them, 2026-12-17.
pub fn theme_shades(accent: &str, dark: bool) -> Option<Shades> {
    let ecs = |k: &str| teams_cli::api::ecs::setting("calling", k);
    let on = |k: &str| ecs(k).and_then(|v| v.as_bool()).unwrap_or(true);
    if !on("enableMeetingBrandingThemeColors") || (!dark && !on("enableMeetingBrandingThemeLight"))
    {
        return None;
    }
    let reference = ecs(if dark {
        "meetingBrandingThemeReferenceColorDark"
    } else {
        "meetingBrandingThemeReferenceColorLight"
    })
    .and_then(|v| {
        v.as_str()
            .map(|s| format!("#{}", s.trim_start_matches('#')))
    })
    .unwrap_or_else(|| (if dark { "#1F1F1F" } else { "#F5F5F5" }).into());
    let recipe = Recipe::from_config(ecs("meetingBrandingThemeConfiguration").as_ref());
    shades(accent, &reference, &recipe)
        .or_else(|| shades(accent, if dark { "#1F1F1F" } else { "#F5F5F5" }, &recipe))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn check(accent: &str, reference: &str, want: [&str; 8]) {
        let s = shades(accent, reference, &Recipe::default()).unwrap();
        let got = [
            s.fill_rest.as_str(),
            s.fill_hover.as_str(),
            s.fill_active.as_str(),
            s.fill_focus.as_str(),
            s.foreground_rest.as_str(),
            s.foreground_hover.as_str(),
            s.foreground_active.as_str(),
            s.on_fill.as_str(),
        ];
        assert_eq!(got, want, "{accent} on {reference}");
    }

    #[test]
    fn the_live_theme_gets_the_shades_teams_drew() {
        // s31, 2026-12-17: Join now #1C6463 (hovered #206D6C), the toggle,
        // the chosen radio and the links #247A7A.
        let s = shades("#167878", "#F5F5F5", &Recipe::default()).unwrap();
        assert_eq!(
            (s.fill_rest.as_str(), s.fill_hover.as_str()),
            ("#1C6463", "#206D6C")
        );
        assert_eq!(s.foreground_rest, "#247A7A");
        assert_eq!(s.on_fill, "#FFFFFF");
    }

    #[test]
    fn other_accents_match_teams_own_recipe() {
        // Expected values: Teams 26304's own colour module (chunk 11474,
        // module 750185) run on the same inputs.
        check(
            "#167878",
            "#1F1F1F",
            [
                "#36B5B5", "#33A8A8", "#2E9898", "#36B5B5", "#2C9494", "#31A2A2", "#217171",
                "#000000",
            ],
        );
        check(
            "#5B5FC7",
            "#F5F5F5",
            [
                "#4244CA", "#4E4FCD", "#5E60D2", "#4244CA", "#5E60D2", "#4E4FCD", "#8786DE",
                "#FFFFFF",
            ],
        );
        check(
            "#E3008C",
            "#F5F5F5",
            [
                "#AF0264", "#BB026D", "#CD027B", "#AF0264", "#D30280", "#C10272", "#FD38BC",
                "#FFFFFF",
            ],
        );
        check(
            "#FFB900",
            "#1F1F1F",
            [
                "#CF9700", "#C58D00", "#B57D00", "#CF9700", "#B57D00", "#C58D00", "#905900",
                "#000000",
            ],
        );
        check(
            "#FFB900",
            "#F5F5F5",
            [
                "#834C00", "#8C5400", "#986100", "#834C00", "#986100", "#8C5400", "#BF8700",
                "#FFFFFF",
            ],
        );
        check(
            "#000000",
            "#F5F5F5",
            [
                "#5A5A5A", "#626262", "#6C6C6C", "#5A5A5A", "#707070", "#656565", "#8F8F8F",
                "#FFFFFF",
            ],
        );
        check(
            "#FFFFFF",
            "#1F1F1F",
            [
                "#A0A0A0", "#989898", "#8B8B8B", "#A0A0A0", "#878787", "#939393", "#696969",
                "#000000",
            ],
        );
        check(
            "#0F6CBD",
            "#FFFFFF",
            [
                "#225EAD", "#2667B8", "#2B75C7", "#225EAD", "#2B75C7", "#2667B8", "#589EDA",
                "#FFFFFF",
            ],
        );
    }

    #[test]
    fn the_ecs_configuration_overrides_the_recipe() {
        let config =
            serde_json::json!("{\"accentFillHoverDelta\":-4,\"accentForegroundMinContrast\":7}");
        let r = Recipe::from_config(Some(&config));
        assert_eq!(
            (r.fill_hover, r.foreground_min_contrast, r.fill_rest),
            (-4, 7.0, 0)
        );
        let s = shades("#167878", "#F5F5F5", &r).unwrap();
        // (Teams' module with the same overrides.)
        assert_eq!(
            [
                s.fill_rest.as_str(),
                s.fill_hover.as_str(),
                s.fill_active.as_str(),
                s.foreground_rest.as_str(),
                s.foreground_hover.as_str(),
                s.foreground_active.as_str()
            ],
            [
                "#195B5A", "#206D6C", "#217171", "#195B5A", "#154E4D", "#267F7F"
            ]
        );
        assert_eq!(
            Recipe::from_config(Some(&serde_json::json!("not json"))),
            Recipe::default()
        );
        assert_eq!(Recipe::from_config(None), Recipe::default());
    }

    #[test]
    fn no_shades_without_a_colour() {
        assert_eq!(shades("teal", "#F5F5F5", &Recipe::default()), None);
        assert_eq!(shades("#167878", "#F5F5", &Recipe::default()), None);
    }
}
