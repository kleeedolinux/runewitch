use bevy::prelude::*;

use crate::runes::{Behavior, ComponentRole, Element, RuneComponent};

#[derive(Debug, Clone)]
pub struct Stroke {
    pub points: Vec<Vec2>,
    pub color: Color,
    pub width: f32,
    pub stamped_component: Option<&'static str>,
}

#[derive(Debug, Clone)]
pub struct RecognizedRune {
    pub component: RuneComponent,
    pub center: Vec2,
    pub score: f32,
    pub zone: SpellZone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpellZone {
    Center,
    Ring,
    Outside,
}

#[derive(Debug, Clone)]
pub struct SpellGraph {
    pub active: bool,
    pub ring_center: Vec2,
    pub ring_radius: f32,
    pub core: Option<RecognizedRune>,
    pub runes: Vec<RecognizedRune>,
    pub manifestation: Manifestation,
}

#[derive(Debug, Clone)]
pub struct Manifestation {
    pub name: String,
    pub primary: Element,
    pub secondary: Option<Element>,
    pub color: Color,
    pub power: f32,
    pub stability: f32,
    pub tags: Vec<&'static str>,
    pub seed: u32,
    pub anomaly: Option<Anomaly>,
}

#[derive(Debug, Clone, Copy)]
pub struct Anomaly {
    pub kind: AnomalyKind,
    pub intensity: f32,
    pub phase: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnomalyKind {
    Paradox,
    Singularity,
    WildBloom,
    Echo,
    Fracture,
    Transmutation,
}

impl AnomalyKind {
    pub fn label(self) -> &'static str {
        match self {
            AnomalyKind::Paradox => "paradox",
            AnomalyKind::Singularity => "singularity",
            AnomalyKind::WildBloom => "wild bloom",
            AnomalyKind::Echo => "echo",
            AnomalyKind::Fracture => "fracture",
            AnomalyKind::Transmutation => "transmutation",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            AnomalyKind::Paradox => "anomaly-paradox",
            AnomalyKind::Singularity => "anomaly-singularity",
            AnomalyKind::WildBloom => "anomaly-wild-bloom",
            AnomalyKind::Echo => "anomaly-echo",
            AnomalyKind::Fracture => "anomaly-fracture",
            AnomalyKind::Transmutation => "anomaly-transmutation",
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct FusionRule {
    a: Element,
    b: Element,
    name: &'static str,
    primary: Element,
    secondary: Element,
    tags: &'static [&'static str],
}

const FUSIONS: &[FusionRule] = &[
    FusionRule {
        a: Element::Fire,
        b: Element::Water,
        name: "Steam Veil",
        primary: Element::Water,
        secondary: Element::Fire,
        tags: &["pressure", "mist", "obscure"],
    },
    FusionRule {
        a: Element::Fire,
        b: Element::Earth,
        name: "Lava Bloom",
        primary: Element::Fire,
        secondary: Element::Earth,
        tags: &["melt", "terrain", "slow"],
    },
    FusionRule {
        a: Element::Fire,
        b: Element::Air,
        name: "Firestorm",
        primary: Element::Fire,
        secondary: Element::Air,
        tags: &["whirl", "spread", "volatile"],
    },
    FusionRule {
        a: Element::Fire,
        b: Element::Light,
        name: "Solar Flare",
        primary: Element::Light,
        secondary: Element::Fire,
        tags: &["blind", "burn", "purify"],
    },
    FusionRule {
        a: Element::Water,
        b: Element::Earth,
        name: "Living Mud",
        primary: Element::Earth,
        secondary: Element::Water,
        tags: &["bind", "grow", "drag"],
    },
    FusionRule {
        a: Element::Water,
        b: Element::Air,
        name: "Mist Current",
        primary: Element::Air,
        secondary: Element::Water,
        tags: &["flow", "conceal", "drift"],
    },
    FusionRule {
        a: Element::Water,
        b: Element::Lightning,
        name: "Conductive Storm",
        primary: Element::Lightning,
        secondary: Element::Water,
        tags: &["chain", "conduct", "shock"],
    },
    FusionRule {
        a: Element::Water,
        b: Element::Ice,
        name: "Glacier Lock",
        primary: Element::Ice,
        secondary: Element::Water,
        tags: &["freeze", "encase", "pressure"],
    },
    FusionRule {
        a: Element::Earth,
        b: Element::Air,
        name: "Sandstorm",
        primary: Element::Air,
        secondary: Element::Earth,
        tags: &["erode", "obscure", "grind"],
    },
    FusionRule {
        a: Element::Earth,
        b: Element::Light,
        name: "Crystal Growth",
        primary: Element::Earth,
        secondary: Element::Light,
        tags: &["focus", "grow", "refract"],
    },
    FusionRule {
        a: Element::Air,
        b: Element::Lightning,
        name: "Thunderhead",
        primary: Element::Lightning,
        secondary: Element::Air,
        tags: &["arc", "pressure", "burst"],
    },
    FusionRule {
        a: Element::Air,
        b: Element::Light,
        name: "Radiant Wind",
        primary: Element::Air,
        secondary: Element::Light,
        tags: &["carry", "purify", "swiftness"],
    },
    FusionRule {
        a: Element::Fire,
        b: Element::Ice,
        name: "Frostfire",
        primary: Element::Fire,
        secondary: Element::Ice,
        tags: &["thermal-shock", "shatter", "burn"],
    },
    FusionRule {
        a: Element::Light,
        b: Element::Shadow,
        name: "Eclipse Field",
        primary: Element::Shadow,
        secondary: Element::Light,
        tags: &["invert", "phase", "veil"],
    },
    FusionRule {
        a: Element::Shadow,
        b: Element::Ice,
        name: "Black Frost",
        primary: Element::Shadow,
        secondary: Element::Ice,
        tags: &["drain", "freeze", "silence"],
    },
    FusionRule {
        a: Element::Shadow,
        b: Element::Fire,
        name: "Cinder Hex",
        primary: Element::Shadow,
        secondary: Element::Fire,
        tags: &["curse", "burn", "ash"],
    },
    FusionRule {
        a: Element::Lightning,
        b: Element::Air,
        name: "Forked Gale",
        primary: Element::Air,
        secondary: Element::Lightning,
        tags: &["branch", "shear", "arc"],
    },
    FusionRule {
        a: Element::Lightning,
        b: Element::Earth,
        name: "Magnetic Stone",
        primary: Element::Earth,
        secondary: Element::Lightning,
        tags: &["magnetize", "lift", "shard"],
    },
];

pub fn compile_spell(strokes: &[Stroke], components: &[RuneComponent]) -> SpellGraph {
    let (ring_center, ring_radius) = strongest_ring(strokes).unwrap_or((Vec2::ZERO, 240.0));
    let recognized = recognize_runes(strokes, components, ring_center, ring_radius);
    let core = recognized
        .iter()
        .filter(|r| r.zone == SpellZone::Center && r.component.role == ComponentRole::Core)
        .max_by(|a, b| a.score.total_cmp(&b.score))
        .cloned()
        .or_else(|| {
            recognized
                .iter()
                .filter(|r| r.zone == SpellZone::Center)
                .max_by(|a, b| a.score.total_cmp(&b.score))
                .cloned()
                .map(|mut r| {
                    r.component.role = ComponentRole::Core;
                    r
                })
        });
    let active = ring_radius > 80.0 && core.is_some();
    let manifestation =
        compile_manifestation(core.as_ref(), &recognized, ring_center, ring_radius, active);

    SpellGraph {
        active,
        ring_center,
        ring_radius,
        core,
        runes: recognized,
        manifestation,
    }
}

fn compile_manifestation(
    core: Option<&RecognizedRune>,
    recognized: &[RecognizedRune],
    ring_center: Vec2,
    ring_radius: f32,
    active: bool,
) -> Manifestation {
    let mut elements = Vec::new();
    let mut tags = Vec::new();
    let mut power = (ring_radius / 220.0).max(0.45);
    let mut stability = if active { 0.55 } else { 0.2 };

    if let Some(core) = core {
        elements.push(core.component.element);
        tags.push(core.component.behavior.label());
    }

    for rune in recognized {
        if !elements.contains(&rune.component.element) {
            elements.push(rune.component.element);
        }
        let (p, s) = behavior_weight(rune.component.behavior);
        power *= p;
        stability += s;
        tags.push(rune.component.behavior.label());
        let (quarter_power, quarter_stability, quarter_tag) = quarter_alignment(
            rune.component.element,
            rune.center - ring_center,
            ring_radius,
        );
        power *= quarter_power;
        stability += quarter_stability;
        if let Some(tag) = quarter_tag {
            tags.push(tag);
        }
    }

    apply_behavior_reactions(recognized, &mut power, &mut stability, &mut tags);

    let primary = core.map(|c| c.component.element).unwrap_or(Element::Arcane);
    let mut secondary = elements.iter().copied().find(|e| *e != primary);
    let mut name = core
        .map(|c| format!("{} Spell", c.component.name))
        .unwrap_or_else(|| "Unbound Spell".to_string());
    let seed = manifestation_seed(recognized, primary.label());
    let anomaly = derive_anomaly(recognized, &elements, power, stability, seed);

    if let Some(rule) = find_fusion(&elements) {
        name = rule.name.to_string();
        secondary = Some(rule.secondary);
        tags.extend_from_slice(rule.tags);
        let seed = manifestation_seed(recognized, rule.name);
        let anomaly = derive_anomaly(recognized, &elements, power, stability, seed);
        if let Some(anomaly) = anomaly {
            name = format!("{} {}", anomaly.kind.label(), name);
            tags.push(anomaly.kind.tag());
        }
        return Manifestation {
            name,
            primary: rule.primary,
            secondary,
            color: blend_colors(rule.primary.color(), rule.secondary.color(), 0.42),
            power: power.min(9.0),
            stability: stability.clamp(0.0, 1.0),
            tags: unique_tags(tags),
            seed,
            anomaly,
        };
    }
    if let Some(anomaly) = anomaly {
        name = format!("{} {}", anomaly.kind.label(), name);
        tags.push(anomaly.kind.tag());
    }

    Manifestation {
        name,
        primary,
        secondary,
        color: primary.color(),
        power: power.min(9.0),
        stability: stability.clamp(0.0, 1.0),
        tags: unique_tags(tags),
        seed,
        anomaly,
    }
}

fn behavior_weight(behavior: Behavior) -> (f32, f32) {
    match behavior {
        Behavior::Amplify => (1.22, -0.03),
        Behavior::Fortify => (1.08, 0.12),
        Behavior::Pierce => (1.12, -0.04),
        Behavior::Command => (1.04, 0.08),
        Behavior::Direct => (1.04, 0.06),
        Behavior::Ignite => (1.16, -0.04),
        Behavior::Bind => (1.0, 0.1),
        Behavior::Harmonize => (1.0, 0.18),
        Behavior::Shatter => (1.14, -0.08),
        Behavior::Constrain => (0.96, 0.08),
        Behavior::Freeze => (1.1, 0.04),
        Behavior::Cycle => (1.04, 0.14),
        Behavior::Phase => (1.08, -0.02),
        Behavior::Randomize => (1.25, -0.18),
        Behavior::Ward => (1.0, 0.22),
        Behavior::Radiate => (1.12, 0.02),
        Behavior::Spear => (1.14, -0.03),
        Behavior::Grow => (1.08, 0.1),
        Behavior::Carry => (1.04, 0.06),
        Behavior::Mirror => (1.06, 0.04),
        Behavior::Flow => (1.06, 0.06),
        Behavior::Seed => (1.12, 0.08),
        Behavior::Transform => (1.16, 0.02),
        Behavior::Anchor => (0.98, 0.2),
        Behavior::Split => (1.18, -0.1),
        Behavior::Converge => (1.08, 0.1),
        Behavior::Invert => (1.14, -0.12),
    }
}

fn apply_behavior_reactions(
    recognized: &[RecognizedRune],
    power: &mut f32,
    stability: &mut f32,
    tags: &mut Vec<&'static str>,
) {
    let has = |behavior| recognized.iter().any(|r| r.component.behavior == behavior);
    if has(Behavior::Amplify) && has(Behavior::Converge) {
        *power *= 1.24;
        *stability += 0.04;
        tags.push("focused-amplification");
    }
    if has(Behavior::Split) && has(Behavior::Direct) {
        *power *= 1.18;
        *stability -= 0.04;
        tags.push("branching-vector");
    }
    if has(Behavior::Cycle) && has(Behavior::Flow) {
        *power *= 1.1;
        *stability += 0.12;
        tags.push("recirculating-current");
    }
    if has(Behavior::Bind) && has(Behavior::Ward) {
        *power *= 0.96;
        *stability += 0.22;
        tags.push("sealed-boundary");
    }
    if has(Behavior::Invert) && has(Behavior::Radiate) {
        *power *= 1.16;
        *stability -= 0.08;
        tags.push("negative-radiance");
    }
    if has(Behavior::Shatter) && has(Behavior::Freeze) {
        *power *= 1.2;
        *stability -= 0.06;
        tags.push("brittle-fracture");
    }
}

fn quarter_alignment(
    element: Element,
    center: Vec2,
    ring_radius: f32,
) -> (f32, f32, Option<&'static str>) {
    if center.length() < ring_radius * 0.28 {
        return (1.0, 0.02, Some("centered"));
    }
    let east = center.x.abs() >= center.y.abs() && center.x > 0.0;
    let west = center.x.abs() >= center.y.abs() && center.x < 0.0;
    let north = center.y.abs() > center.x.abs() && center.y > 0.0;
    let south = center.y.abs() > center.x.abs() && center.y < 0.0;
    let aligned = matches!(
        (element, east, south, west, north),
        (Element::Air, true, _, _, _)
            | (Element::Fire, _, true, _, _)
            | (Element::Water, _, _, true, _)
            | (Element::Earth, _, _, _, true)
    );
    if aligned {
        (1.08, 0.08, Some("quartered"))
    } else {
        (1.0, 0.0, None)
    }
}

fn find_fusion(elements: &[Element]) -> Option<FusionRule> {
    FUSIONS
        .iter()
        .copied()
        .find(|rule| elements.contains(&rule.a) && elements.contains(&rule.b))
}

fn derive_anomaly(
    recognized: &[RecognizedRune],
    elements: &[Element],
    power: f32,
    stability: f32,
    seed: u32,
) -> Option<Anomaly> {
    if recognized.len() < 4 {
        return None;
    }
    let role_mix = recognized
        .iter()
        .map(|r| match r.component.role {
            ComponentRole::Core => 3,
            ComponentRole::Trigger => 5,
            ComponentRole::Modifier => 2,
        })
        .sum::<u32>();
    let zone_mix = recognized
        .iter()
        .map(|r| match r.zone {
            SpellZone::Center => 7,
            SpellZone::Ring => 3,
            SpellZone::Outside => 11,
        })
        .sum::<u32>();
    let behavior_mix = recognized
        .iter()
        .map(|r| r.component.behavior as u32 + 1)
        .fold(0u32, |acc, value| {
            acc.rotate_left(3) ^ value.wrapping_mul(97)
        });
    let entropy =
        seed ^ role_mix.wrapping_mul(0x45D9F3B) ^ zone_mix.wrapping_mul(0x119DE1F3) ^ behavior_mix;
    let chaos = hash01(entropy, recognized.len() as u32);
    let pressure = (power / 5.0).clamp(0.0, 1.4) + (1.0 - stability).max(0.0);
    let has_opposites = (elements.contains(&Element::Fire) && elements.contains(&Element::Water))
        || (elements.contains(&Element::Earth) && elements.contains(&Element::Air))
        || (elements.contains(&Element::Light) && elements.contains(&Element::Shadow));
    let has_outside = recognized.iter().any(|r| r.zone == SpellZone::Outside);
    let trigger_count = recognized
        .iter()
        .filter(|r| r.component.role == ComponentRole::Trigger)
        .count();
    let threshold = if has_opposites || has_outside || trigger_count > 0 {
        0.56
    } else {
        0.78
    };
    if chaos + pressure * 0.18 < threshold {
        return None;
    }
    let kind = match (entropy % 6) as u8 {
        0 => AnomalyKind::Paradox,
        1 => AnomalyKind::Singularity,
        2 => AnomalyKind::WildBloom,
        3 => AnomalyKind::Echo,
        4 => AnomalyKind::Fracture,
        _ => AnomalyKind::Transmutation,
    };
    Some(Anomaly {
        kind,
        intensity: (0.35 + chaos * 0.85 + pressure * 0.25).clamp(0.35, 1.7),
        phase: hash01(entropy ^ 0xA53A_9E1D, role_mix + zone_mix),
    })
}

fn strongest_ring(strokes: &[Stroke]) -> Option<(Vec2, f32)> {
    strokes
        .iter()
        .filter_map(|stroke| {
            let first = stroke.points.first()?;
            let last = stroke.points.last()?;
            if stroke.points.len() < 20 || first.distance(*last) > 24.0 {
                return None;
            }
            let center = bounds_center(&stroke.points);
            let radius = stroke
                .points
                .iter()
                .map(|p| p.distance(center))
                .sum::<f32>()
                / stroke.points.len() as f32;
            let deviation = stroke
                .points
                .iter()
                .map(|p| (p.distance(center) - radius).abs())
                .sum::<f32>()
                / stroke.points.len() as f32
                / radius.max(1.0);
            (deviation < 0.22 && radius > 60.0).then_some((center, radius, 1.0 - deviation))
        })
        .max_by(|a, b| (a.1 * a.2).total_cmp(&(b.1 * b.2)))
        .map(|(center, radius, _)| (center, radius))
}

fn recognize_runes(
    strokes: &[Stroke],
    components: &[RuneComponent],
    ring_center: Vec2,
    ring_radius: f32,
) -> Vec<RecognizedRune> {
    let mut recognized = Vec::new();

    for stroke in strokes {
        if stroke.points.len() < 2 {
            continue;
        }
        if let Some(id) = stroke.stamped_component {
            if let Some(component) = components.iter().find(|c| c.id == id) {
                let center = bounds_center(&stroke.points);
                recognized.push(RecognizedRune {
                    component: component.clone(),
                    center,
                    score: 1.0,
                    zone: zone(center, ring_center, ring_radius),
                });
                continue;
            }
        }
        if looks_like_ring(stroke) {
            continue;
        }
        if let Some((component, score)) = recognize_stroke(&stroke.points, components) {
            let center = bounds_center(&stroke.points);
            recognized.push(RecognizedRune {
                component: component.clone(),
                center,
                score,
                zone: zone(center, ring_center, ring_radius),
            });
        }
    }

    recognized
}

fn recognize_stroke<'a>(
    points: &[Vec2],
    components: &'a [RuneComponent],
) -> Option<(&'a RuneComponent, f32)> {
    let normalized = normalize_points(points, 64);
    components
        .iter()
        .map(|component| {
            let template = normalize_points(&component.template, 64);
            let distance = cloud_distance(&normalized, &template);
            let score = (1.0 - distance / 85.0).clamp(0.0, 1.0);
            (component, score)
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|(_, score)| *score >= 0.35)
}

fn normalize_points(points: &[Vec2], count: usize) -> Vec<Vec2> {
    if points.is_empty() {
        return Vec::new();
    }
    let sampled = resample(points, count);
    let min = sampled
        .iter()
        .fold(Vec2::splat(f32::INFINITY), |acc, p| acc.min(*p));
    let max = sampled
        .iter()
        .fold(Vec2::splat(f32::NEG_INFINITY), |acc, p| acc.max(*p));
    let center = (min + max) * 0.5;
    let scale = (max.x - min.x).max(max.y - min.y).max(1.0);
    sampled
        .iter()
        .map(|p| (*p - center) / scale * 100.0)
        .collect()
}

fn resample(points: &[Vec2], count: usize) -> Vec<Vec2> {
    if points.len() < 2 {
        return points.to_vec();
    }
    let total = path_len(points);
    if total <= 0.0 {
        return points.to_vec();
    }
    let step = total / (count - 1) as f32;
    let mut out = vec![points[0]];
    let mut carried = 0.0;
    let mut prev = points[0];
    let mut i = 1;
    while i < points.len() {
        let current = points[i];
        let segment = prev.distance(current);
        if carried + segment >= step {
            let t = (step - carried) / segment.max(0.0001);
            let next = prev.lerp(current, t);
            out.push(next);
            prev = next;
            carried = 0.0;
        } else {
            carried += segment;
            prev = current;
            i += 1;
        }
        if out.len() == count {
            break;
        }
    }
    while out.len() < count {
        out.push(*points.last().unwrap());
    }
    out
}

fn cloud_distance(a: &[Vec2], b: &[Vec2]) -> f32 {
    if a.is_empty() || b.is_empty() {
        return f32::INFINITY;
    }
    a.iter()
        .zip(b.iter())
        .map(|(pa, pb)| pa.distance(*pb))
        .sum::<f32>()
        / a.len().min(b.len()) as f32
}

fn path_len(points: &[Vec2]) -> f32 {
    points
        .windows(2)
        .map(|pair| pair[0].distance(pair[1]))
        .sum()
}

fn bounds_center(points: &[Vec2]) -> Vec2 {
    let min = points
        .iter()
        .fold(Vec2::splat(f32::INFINITY), |acc, p| acc.min(*p));
    let max = points
        .iter()
        .fold(Vec2::splat(f32::NEG_INFINITY), |acc, p| acc.max(*p));
    (min + max) * 0.5
}

fn looks_like_ring(stroke: &Stroke) -> bool {
    if stroke.points.len() < 20 {
        return false;
    }
    let first = stroke.points.first().unwrap();
    let last = stroke.points.last().unwrap();
    first.distance(*last) < 24.0 && path_len(&stroke.points) > 360.0
}

fn zone(point: Vec2, center: Vec2, radius: f32) -> SpellZone {
    if radius <= 0.0 {
        return SpellZone::Outside;
    }
    let ratio = point.distance(center) / radius;
    if ratio < 0.36 {
        SpellZone::Center
    } else if ratio < 1.12 {
        SpellZone::Ring
    } else {
        SpellZone::Outside
    }
}

fn unique_tags(tags: Vec<&'static str>) -> Vec<&'static str> {
    let mut out = Vec::new();
    for tag in tags {
        if !out.contains(&tag) {
            out.push(tag);
        }
    }
    out
}

fn manifestation_seed(recognized: &[RecognizedRune], salt: &str) -> u32 {
    let mut seed = 2_166_136_261_u32;
    for byte in salt.as_bytes() {
        seed = seed.wrapping_mul(16_777_619) ^ *byte as u32;
    }
    for rune in recognized {
        for byte in rune.component.id.as_bytes() {
            seed = seed.wrapping_mul(16_777_619) ^ *byte as u32;
        }
    }
    seed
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

fn blend_colors(a: Color, b: Color, t: f32) -> Color {
    let a = a.to_srgba();
    let b = b.to_srgba();
    Color::srgba(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        1.0,
    )
}
