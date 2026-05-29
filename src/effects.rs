use bevy::prelude::*;

use crate::editor::{RuneEditor, ViewMode};
use crate::runes::Element;
use crate::spell::Manifestation;

pub fn draw_cast_effects(mut gizmos: Gizmos, editor: Res<RuneEditor>) {
    if editor.mode != ViewMode::Cast {
        return;
    }
    let spell = &editor.spell;
    let t = editor.cast_clock;
    draw_ambience(&mut gizmos, &spell.manifestation, t);
    draw_spell_circle(&mut gizmos, spell.ring_radius / 120.0, t, spell.manifestation.color);
    draw_element(&mut gizmos, &spell.manifestation, t, 1.0);
    if let Some(secondary) = spell.manifestation.secondary {
        let mut secondary_manifest = spell.manifestation.clone();
        secondary_manifest.primary = secondary;
        secondary_manifest.power *= 0.55;
        secondary_manifest.color = secondary.color();
        draw_element(&mut gizmos, &secondary_manifest, t + 1.7, 0.58);
    }
    draw_reaction_field(&mut gizmos, &spell.manifestation, t);
    draw_rune_orbits(&mut gizmos, editor, t);
}

fn draw_ambience(gizmos: &mut Gizmos, manifestation: &Manifestation, t: f32) {
    for i in 0..96 {
        let a = hash01(manifestation.seed ^ 900, i) * std::f32::consts::TAU + t * 0.018;
        let r = 3.4 + hash01(manifestation.seed ^ 901, i) * 4.8;
        let y = -0.25 + hash01(manifestation.seed ^ 902, i) * 4.2;
        let p = Vec3::new(a.cos() * r, y, a.sin() * r);
        let drift = Vec3::new(-a.sin(), 0.04, a.cos()) * (0.08 + hash01(manifestation.seed ^ 903, i) * 0.18);
        gizmos.line(p, p + drift, Color::srgba(0.28, 0.34, 0.36, 0.28));
    }
    for i in 0..12 {
        let radius = 3.0 + i as f32 * 0.38 + (t * 0.4 + i as f32).sin() * 0.05;
        draw_ring(gizmos, radius, -0.04 - i as f32 * 0.006, Color::srgba(0.18, 0.22, 0.22, 0.18));
    }
}

fn draw_element(gizmos: &mut Gizmos, manifestation: &Manifestation, t: f32, alpha: f32) {
    match manifestation.primary {
        Element::Fire => draw_fire(gizmos, manifestation, t, alpha),
        Element::Water => draw_water(gizmos, manifestation, t, alpha),
        Element::Air => draw_air(gizmos, manifestation, t, alpha),
        Element::Earth => draw_earth(gizmos, manifestation, t, alpha),
        Element::Light => draw_light(gizmos, manifestation, t, alpha),
        Element::Lightning => draw_lightning(gizmos, manifestation, t, alpha),
        Element::Ice => draw_ice(gizmos, manifestation, t, alpha),
        Element::Shadow => draw_shadow(gizmos, manifestation, t, alpha),
        Element::Arcane => draw_arcane(gizmos, manifestation, t, alpha),
    }
}

fn draw_spell_circle(gizmos: &mut Gizmos, radius: f32, t: f32, color: Color) {
    let radius = radius.clamp(1.4, 3.3);
    for layer in 0..4 {
        let r = radius + layer as f32 * 0.12 + (t * 2.0 + layer as f32).sin() * 0.025;
        draw_ring(gizmos, r, 0.02 + layer as f32 * 0.03, color);
    }
    for i in 0..24 {
        let a = i as f32 / 24.0 * std::f32::consts::TAU + t * 0.12;
        let p1 = Vec3::new(a.cos() * (radius - 0.08), 0.05, a.sin() * (radius - 0.08));
        let p2 = Vec3::new(a.cos() * (radius + 0.16), 0.05, a.sin() * (radius + 0.16));
        gizmos.line(p1, p2, color);
    }
}

fn draw_fire(gizmos: &mut Gizmos, m: &Manifestation, t: f32, alpha: f32) {
    let count = (96.0 * m.power.clamp(0.8, 3.0)) as u32;
    for i in 0..count {
        let n = hash01(m.seed, i);
        let a = n * std::f32::consts::TAU + t * 0.65;
        let r = hash01(m.seed ^ 17, i) * 0.85;
        let h = 0.35 + hash01(m.seed ^ 37, i) * 2.35;
        let sway = (t * 5.0 + n * 12.0).sin() * 0.18;
        let base = Vec3::new(a.cos() * r, 0.05, a.sin() * r);
        let tip = Vec3::new((a + sway).cos() * r * 0.45, h, (a + sway).sin() * r * 0.45);
        let color = if i % 3 == 0 {
            Color::srgba(1.0, 0.95, 0.5, alpha)
        } else if i % 3 == 1 {
            Color::srgba(1.0, 0.42, 0.08, alpha)
        } else {
            Color::srgba(0.9, 0.08, 0.02, alpha)
        };
        gizmos.line(base, tip, color);
    }
    for i in 0..42 {
        let a = hash01(m.seed ^ 200, i) * std::f32::consts::TAU;
        let y = 1.5 + hash01(m.seed ^ 201, i) * 1.8 + t * 0.18 % 1.0;
        let r = 0.4 + hash01(m.seed ^ 202, i) * 1.4;
        let p = Vec3::new(a.cos() * r, y, a.sin() * r);
        gizmos.line(p, p + Vec3::Y * 0.16, Color::srgba(0.45, 0.48, 0.48, alpha * 0.45));
    }
    for shell in 0..18 {
        let radius = 0.35 + shell as f32 * 0.09 + (t * 5.0 + shell as f32).sin() * 0.035;
        let y = 0.2 + shell as f32 * 0.12;
        draw_ring(gizmos, radius, y, Color::srgba(1.0, 0.22, 0.04, alpha * (0.5 - shell as f32 * 0.018)));
    }
    for plume in 0..34 {
        let a = hash01(m.seed ^ 230, plume) * std::f32::consts::TAU + (t * 0.17);
        let r = 0.35 + hash01(m.seed ^ 231, plume) * 1.35;
        let base_y = 1.3 + hash01(m.seed ^ 232, plume) * 2.1;
        let p1 = Vec3::new(a.cos() * r, base_y, a.sin() * r);
        let p2 = Vec3::new((a + 0.25).cos() * (r + 0.25), base_y + 0.28, (a + 0.25).sin() * (r + 0.25));
        gizmos.line(p1, p2, Color::srgba(0.34, 0.36, 0.35, alpha * 0.34));
    }
}

fn draw_water(gizmos: &mut Gizmos, m: &Manifestation, t: f32, alpha: f32) {
    for row in -12..=12 {
        let z = row as f32 * 0.12;
        let mut last = Vec3::new(-1.6, 0.05 + (t * 2.0 + z * 5.0).sin() * 0.04, z);
        for col in -31..=31 {
            let x = col as f32 * 0.052;
            let radius = (x * x + z * z).sqrt();
            if radius > 1.75 {
                continue;
            }
            let y = 0.05
                + (x * 8.0 + t * 2.7).sin() * 0.045
                + (z * 7.0 - t * 2.1).cos() * 0.035
                + (radius * 18.0 - t * 5.0).sin() * 0.025;
            let next = Vec3::new(x, y, z);
            gizmos.line(last, next, Color::srgba(0.25, 0.76, 1.0, alpha * 0.38));
            last = next;
        }
    }
    for ring in 0..18 {
        let r = 0.25 + ring as f32 * 0.13 + (t * 1.8 + ring as f32).sin() * 0.025;
        let color = Color::srgba(0.25, 0.76, 1.0, alpha * (0.9 - ring as f32 * 0.025));
        draw_ring(gizmos, r, 0.08 + (t * 2.0 + ring as f32).sin() * 0.06, color);
    }
    for stream in 0..10 {
        let offset = stream as f32 * 0.63;
        let mut last = Vec3::new(0.0, 0.2, 0.0);
        for step in 1..64 {
            let f = step as f32 / 63.0;
            let a = f * std::f32::consts::TAU * 2.4 + offset + t * 0.8;
            let r = 0.4 + f * 1.8;
            let next = Vec3::new(a.cos() * r, 0.18 + (f * std::f32::consts::PI).sin() * 1.1, a.sin() * r);
            gizmos.line(last, next, Color::srgba(0.62, 0.93, 1.0, alpha * 0.75));
            last = next;
        }
    }
    for i in 0..80 {
        let a = hash01(m.seed ^ 77, i) * std::f32::consts::TAU + t * 0.2;
        let r = 0.4 + hash01(m.seed ^ 78, i) * 2.1;
        let y = 0.2 + hash01(m.seed ^ 79, i) * 1.2 + (t * 2.0 + i as f32).sin() * 0.05;
        let p = Vec3::new(a.cos() * r, y, a.sin() * r);
        gizmos.line(p, p + Vec3::Y * 0.035, Color::srgba(0.85, 0.98, 1.0, alpha));
    }
    for vortex in 0..6 {
        let offset = vortex as f32 * 1.03 + t * 0.55;
        let mut last = Vec3::new(offset.cos() * 0.25, 0.2, offset.sin() * 0.25);
        for step in 1..72 {
            let f = step as f32 / 71.0;
            let a = offset + f * std::f32::consts::TAU * 2.0;
            let r = 0.15 + f * 1.35;
            let next = Vec3::new(a.cos() * r, 0.1 + f * 0.9, a.sin() * r);
            gizmos.line(last, next, Color::srgba(0.88, 0.98, 1.0, alpha * (0.6 - f * 0.25)));
            last = next;
        }
    }
}

fn draw_air(gizmos: &mut Gizmos, m: &Manifestation, t: f32, alpha: f32) {
    for strand in 0..18 {
        let phase = strand as f32 * 0.37;
        let mut last = Vec3::new(phase.sin() * 0.5, 0.15, phase.cos() * 0.5);
        for step in 1..84 {
            let f = step as f32 / 83.0;
            let a = f * std::f32::consts::TAU * 3.5 + phase + t;
            let r = 0.45 + f * 2.0 + (t + phase).sin() * 0.08;
            let next = Vec3::new(a.cos() * r, 0.12 + f * 2.3, a.sin() * r);
            gizmos.line(last, next, Color::srgba(0.68, 1.0, 0.86, alpha * (1.0 - f * 0.35)));
            last = next;
        }
    }
    for i in 0..70 {
        let a = hash01(m.seed ^ 31, i) * std::f32::consts::TAU + t;
        let r = hash01(m.seed ^ 32, i) * 2.4;
        let y = hash01(m.seed ^ 33, i) * 2.2;
        let p = Vec3::new(a.cos() * r, y, a.sin() * r);
        gizmos.line(p, p + Vec3::new(a.sin(), 0.12, -a.cos()) * 0.12, Color::srgba(0.88, 1.0, 0.92, alpha * 0.7));
    }
    for shell in 0..10 {
        let radius = 0.9 + shell as f32 * 0.28 + (t * 1.2 + shell as f32).sin() * 0.08;
        let y = 0.35 + shell as f32 * 0.15;
        draw_ring(gizmos, radius, y, Color::srgba(0.68, 1.0, 0.86, alpha * 0.22));
    }
}

fn draw_reaction_field(gizmos: &mut Gizmos, m: &Manifestation, t: f32) {
    let Some(secondary) = m.secondary else {
        return;
    };
    let color_a = m.primary.color();
    let color_b = secondary.color();
    for band in 0..14 {
        let radius = 1.0 + band as f32 * 0.18 + (t * 1.4 + band as f32).sin() * 0.04;
        let y = 0.18 + (band % 5) as f32 * 0.16;
        let color = if band % 2 == 0 { color_a } else { color_b };
        draw_ring(gizmos, radius, y, color.with_alpha(0.24));
    }
    for i in 0..80 {
        let f = i as f32 / 80.0;
        let a = f * std::f32::consts::TAU * 5.0 + t * 0.42;
        let r = 0.35 + f * 2.8;
        let y = 0.2 + (a * 1.7).sin().abs() * 1.4;
        let p = Vec3::new(a.cos() * r, y, a.sin() * r);
        let tangent = Vec3::new(-a.sin(), 0.08, a.cos()) * 0.18;
        gizmos.line(p, p + tangent, if i % 2 == 0 { color_a } else { color_b });
    }
}

fn draw_earth(gizmos: &mut Gizmos, m: &Manifestation, t: f32, alpha: f32) {
    for i in 0..54 {
        let a = i as f32 / 54.0 * std::f32::consts::TAU;
        let r = 0.35 + hash01(m.seed ^ 44, i) * 2.4;
        let h = hash01(m.seed ^ 45, i) * 0.9 + (t * 1.1 + i as f32).sin().abs() * 0.28;
        let p = Vec3::new(a.cos() * r, h, a.sin() * r);
        let s = 0.08 + hash01(m.seed ^ 46, i) * 0.22;
        let color = Color::srgba(0.58, 0.48, 0.25, alpha);
        gizmos.line(p + Vec3::new(-s, 0.0, -s), p + Vec3::new(s, s, -s), color);
        gizmos.line(p + Vec3::new(s, s, -s), p + Vec3::new(s, 0.0, s), color);
        gizmos.line(p + Vec3::new(s, 0.0, s), p + Vec3::new(-s, 0.0, -s), color);
    }
    for ray in 0..24 {
        let a = ray as f32 / 24.0 * std::f32::consts::TAU;
        gizmos.line(Vec3::ZERO, Vec3::new(a.cos() * 2.8, 0.01, a.sin() * 2.8), Color::srgba(0.95, 0.62, 0.18, alpha * 0.6));
    }
}

fn draw_light(gizmos: &mut Gizmos, _m: &Manifestation, t: f32, alpha: f32) {
    for ray in 0..72 {
        let a = ray as f32 / 72.0 * std::f32::consts::TAU + t * 0.08;
        let h = 0.65 + (ray % 9) as f32 * 0.11;
        let start = Vec3::new(a.cos() * 0.25, h, a.sin() * 0.25);
        let end = Vec3::new(a.cos() * 3.0, h + 0.3, a.sin() * 3.0);
        gizmos.line(start, end, Color::srgba(1.0, 0.92, 0.48, alpha * 0.82));
    }
    for i in 0..12 {
        draw_ring(gizmos, 0.55 + i as f32 * 0.16, 0.6 + i as f32 * 0.08, Color::srgba(1.0, 0.95, 0.68, alpha * 0.5));
    }
}

fn draw_lightning(gizmos: &mut Gizmos, m: &Manifestation, t: f32, alpha: f32) {
    for bolt in 0..18 {
        let a = bolt as f32 / 18.0 * std::f32::consts::TAU;
        let mut last = Vec3::new(0.0, 1.6, 0.0);
        for step in 1..12 {
            let f = step as f32 / 11.0;
            let jitter = (hash01(m.seed ^ (t * 20.0) as u32, bolt * 32 + step) - 0.5) * 0.42;
            let next = Vec3::new((a + jitter).cos() * f * 2.6, 1.6 - f * 1.35, (a + jitter).sin() * f * 2.6);
            gizmos.line(last, next, Color::srgba(0.75, 0.9, 1.0, alpha));
            last = next;
        }
    }
}

fn draw_ice(gizmos: &mut Gizmos, m: &Manifestation, _t: f32, alpha: f32) {
    for i in 0..48 {
        let a = i as f32 / 48.0 * std::f32::consts::TAU;
        let r = 0.3 + hash01(m.seed ^ 88, i) * 2.4;
        let h = 0.25 + hash01(m.seed ^ 89, i) * 1.5;
        let p = Vec3::new(a.cos() * r, h, a.sin() * r);
        let top = p + Vec3::Y * (0.35 + hash01(m.seed ^ 90, i) * 0.85);
        let s = 0.08 + hash01(m.seed ^ 91, i) * 0.12;
        gizmos.line(p + Vec3::new(-s, 0.0, 0.0), top, Color::srgba(0.82, 0.97, 1.0, alpha));
        gizmos.line(p + Vec3::new(s, 0.0, 0.0), top, Color::srgba(0.82, 0.97, 1.0, alpha));
        gizmos.line(p + Vec3::new(0.0, 0.0, -s), top, Color::srgba(0.82, 0.97, 1.0, alpha));
        gizmos.line(p + Vec3::new(0.0, 0.0, s), top, Color::srgba(0.82, 0.97, 1.0, alpha));
    }
}

fn draw_shadow(gizmos: &mut Gizmos, m: &Manifestation, t: f32, alpha: f32) {
    for i in 0..14 {
        let r = 0.35 + i as f32 * 0.18 + (t + i as f32).sin() * 0.03;
        draw_ring(gizmos, r, 0.04 + i as f32 * 0.035, Color::srgba(0.32, 0.12, 0.7, alpha * 0.72));
    }
    for mist in 0..64 {
        let a = hash01(m.seed ^ 501, mist) * std::f32::consts::TAU - t * 0.16;
        let r = hash01(m.seed ^ 502, mist) * 2.2;
        let y = 0.25 + hash01(m.seed ^ 503, mist) * 1.6;
        let p = Vec3::new(a.cos() * r, y, a.sin() * r);
        gizmos.line(p, p + Vec3::Y * 0.12, Color::srgba(0.42, 0.2, 0.82, alpha * 0.42));
    }
}

fn draw_arcane(gizmos: &mut Gizmos, m: &Manifestation, t: f32, alpha: f32) {
    for knot in 0..16 {
        let phase = knot as f32 * 0.4;
        let mut last = Vec3::new(0.0, 0.8, 0.0);
        for step in 1..90 {
            let f = step as f32 / 89.0;
            let a = f * std::f32::consts::TAU * 3.0 + t * 0.55 + phase;
            let r = 0.6 + (f * std::f32::consts::TAU * 2.0).sin() * 0.28 + knot as f32 * 0.035;
            let next = Vec3::new(a.cos() * r, 0.45 + f * 1.4, a.sin() * r);
            gizmos.line(last, next, Color::srgba(0.76, 0.42, 1.0, alpha));
            last = next;
        }
    }
    let _ = m;
}

fn draw_rune_orbits(gizmos: &mut Gizmos, editor: Res<RuneEditor>, t: f32) {
    let runes = &editor.spell.runes;
    if runes.is_empty() {
        return;
    }
    let count = runes.len().min(32);
    for i in 0..count {
        let rune = &runes[i];
        let a = i as f32 / count as f32 * std::f32::consts::TAU + t * 0.35;
        let p = Vec3::new(a.cos() * 3.0, 0.8 + (i % 4) as f32 * 0.24, a.sin() * 3.0);
        let s = 0.08;
        let color = rune.component.element.color();
        gizmos.line(p + Vec3::new(-s, -s, 0.0), p + Vec3::new(s, s, 0.0), color);
        gizmos.line(p + Vec3::new(s, -s, 0.0), p + Vec3::new(-s, s, 0.0), color);
    }
}

fn draw_ring(gizmos: &mut Gizmos, radius: f32, y: f32, color: Color) {
    let mut last = Vec3::new(radius, y, 0.0);
    for i in 1..=128 {
        let a = i as f32 / 128.0 * std::f32::consts::TAU;
        let next = Vec3::new(a.cos() * radius, y, a.sin() * radius);
        gizmos.line(last, next, color);
        last = next;
    }
}

fn hash01(seed: u32, index: u32) -> f32 {
    let mut x = seed ^ index.wrapping_mul(0x9E37_79B9);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x as f32 / u32::MAX as f32
}
