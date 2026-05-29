use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Element {
    Fire,
    Water,
    Air,
    Earth,
    Light,
    Lightning,
    Ice,
    Shadow,
    Arcane,
}

impl Element {
    pub fn color(self) -> Color {
        match self {
            Element::Fire => Color::srgb(1.0, 0.22, 0.08),
            Element::Water => Color::srgb(0.18, 0.72, 1.0),
            Element::Air => Color::srgb(0.62, 1.0, 0.82),
            Element::Earth => Color::srgb(0.56, 0.82, 0.2),
            Element::Light => Color::srgb(1.0, 0.9, 0.38),
            Element::Lightning => Color::srgb(0.62, 0.84, 1.0),
            Element::Ice => Color::srgb(0.78, 0.95, 1.0),
            Element::Shadow => Color::srgb(0.36, 0.16, 0.82),
            Element::Arcane => Color::srgb(0.76, 0.42, 1.0),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Element::Fire => "fire",
            Element::Water => "water",
            Element::Air => "air",
            Element::Earth => "earth",
            Element::Light => "light",
            Element::Lightning => "lightning",
            Element::Ice => "ice",
            Element::Shadow => "shadow",
            Element::Arcane => "arcane",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Behavior {
    Amplify,
    Fortify,
    Pierce,
    Command,
    Direct,
    Ignite,
    Bind,
    Harmonize,
    Shatter,
    Constrain,
    Freeze,
    Cycle,
    Phase,
    Randomize,
    Ward,
    Radiate,
    Spear,
    Grow,
    Carry,
    Mirror,
    Flow,
    Seed,
    Transform,
    Anchor,
    Split,
    Converge,
    Invert,
}

impl Behavior {
    pub fn label(self) -> &'static str {
        match self {
            Behavior::Amplify => "amplify",
            Behavior::Fortify => "fortify",
            Behavior::Pierce => "pierce",
            Behavior::Command => "command",
            Behavior::Direct => "direct",
            Behavior::Ignite => "ignite",
            Behavior::Bind => "bind",
            Behavior::Harmonize => "harmonize",
            Behavior::Shatter => "shatter",
            Behavior::Constrain => "constrain",
            Behavior::Freeze => "freeze",
            Behavior::Cycle => "cycle",
            Behavior::Phase => "phase",
            Behavior::Randomize => "chance",
            Behavior::Ward => "ward",
            Behavior::Radiate => "radiate",
            Behavior::Spear => "spear",
            Behavior::Grow => "grow",
            Behavior::Carry => "carry",
            Behavior::Mirror => "mirror",
            Behavior::Flow => "flow",
            Behavior::Seed => "seed",
            Behavior::Transform => "transform",
            Behavior::Anchor => "anchor",
            Behavior::Split => "split",
            Behavior::Converge => "converge",
            Behavior::Invert => "invert",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentRole {
    Core,
    Modifier,
    Trigger,
}

#[derive(Debug, Clone)]
pub struct RuneComponent {
    pub id: &'static str,
    pub name: &'static str,
    pub role: ComponentRole,
    pub element: Element,
    pub behavior: Behavior,
    pub meaning: &'static str,
    pub template: Vec<Vec2>,
}

pub const FIRE_CORE: &[Vec2] = &[
    Vec2::new(0.0, 50.0),
    Vec2::new(25.0, 15.0),
    Vec2::new(40.0, 35.0),
    Vec2::new(50.0, 0.0),
    Vec2::new(62.0, 35.0),
    Vec2::new(85.0, 15.0),
    Vec2::new(100.0, 50.0),
    Vec2::new(70.0, 100.0),
    Vec2::new(50.0, 75.0),
    Vec2::new(30.0, 100.0),
    Vec2::new(0.0, 50.0),
];
pub const WATER_CORE: &[Vec2] = &[
    Vec2::new(50.0, 0.0),
    Vec2::new(22.0, 42.0),
    Vec2::new(18.0, 70.0),
    Vec2::new(50.0, 100.0),
    Vec2::new(82.0, 70.0),
    Vec2::new(78.0, 42.0),
    Vec2::new(50.0, 0.0),
];
pub const AIR_CORE: &[Vec2] = &[
    Vec2::new(5.0, 62.0),
    Vec2::new(42.0, 62.0),
    Vec2::new(72.0, 40.0),
    Vec2::new(48.0, 22.0),
    Vec2::new(28.0, 44.0),
    Vec2::new(92.0, 44.0),
    Vec2::new(100.0, 72.0),
    Vec2::new(68.0, 90.0),
    Vec2::new(52.0, 74.0),
    Vec2::new(8.0, 74.0),
];
pub const EARTH_CORE: &[Vec2] = &[
    Vec2::new(50.0, 0.0),
    Vec2::new(100.0, 50.0),
    Vec2::new(50.0, 100.0),
    Vec2::new(0.0, 50.0),
    Vec2::new(50.0, 0.0),
    Vec2::new(50.0, 100.0),
    Vec2::new(0.0, 50.0),
    Vec2::new(100.0, 50.0),
];
pub const LIGHT_CORE: &[Vec2] = &[
    Vec2::new(50.0, 0.0),
    Vec2::new(62.0, 35.0),
    Vec2::new(100.0, 35.0),
    Vec2::new(68.0, 56.0),
    Vec2::new(82.0, 100.0),
    Vec2::new(50.0, 72.0),
    Vec2::new(18.0, 100.0),
    Vec2::new(32.0, 56.0),
    Vec2::new(0.0, 35.0),
    Vec2::new(38.0, 35.0),
    Vec2::new(50.0, 0.0),
];

macro_rules! pts {
    ($(($x:expr, $y:expr)),+ $(,)?) => {
        vec![$(Vec2::new($x, $y)),+]
    };
}

pub fn builtins() -> Vec<RuneComponent> {
    vec![
        RuneComponent {
            id: "core-fire",
            name: "Fire Core",
            role: ComponentRole::Core,
            element: Element::Fire,
            behavior: Behavior::Ignite,
            meaning: "combustion, heat, transformation",
            template: FIRE_CORE.to_vec(),
        },
        RuneComponent {
            id: "core-water",
            name: "Water Core",
            role: ComponentRole::Core,
            element: Element::Water,
            behavior: Behavior::Flow,
            meaning: "flow, wave, pressure, healing",
            template: WATER_CORE.to_vec(),
        },
        RuneComponent {
            id: "core-air",
            name: "Air Core",
            role: ComponentRole::Core,
            element: Element::Air,
            behavior: Behavior::Carry,
            meaning: "motion, breath, current",
            template: AIR_CORE.to_vec(),
        },
        RuneComponent {
            id: "core-earth",
            name: "Earth Core",
            role: ComponentRole::Core,
            element: Element::Earth,
            behavior: Behavior::Anchor,
            meaning: "terrain, mass, growth",
            template: EARTH_CORE.to_vec(),
        },
        RuneComponent {
            id: "core-light",
            name: "Light Core",
            role: ComponentRole::Core,
            element: Element::Light,
            behavior: Behavior::Radiate,
            meaning: "radiance, focus, purification",
            template: LIGHT_CORE.to_vec(),
        },
        RuneComponent {
            id: "trigger-gate",
            name: "Gate Trigger",
            role: ComponentRole::Trigger,
            element: Element::Arcane,
            behavior: Behavior::Bind,
            meaning: "activation gate, delayed closure, spell latch",
            template: pts![
                (18.0, 50.0),
                (50.0, 18.0),
                (82.0, 50.0),
                (50.0, 82.0),
                (18.0, 50.0)
            ],
        },
        RuneComponent {
            id: "sub-arrow",
            name: "Arrow Vector",
            role: ComponentRole::Modifier,
            element: Element::Air,
            behavior: Behavior::Direct,
            meaning: "classic arrow mark; direction, projection, outward force",
            template: pts![
                (12.0, 50.0),
                (82.0, 50.0),
                (58.0, 28.0),
                (82.0, 50.0),
                (58.0, 72.0)
            ],
        },
        RuneComponent {
            id: "sub-amplifier",
            name: "Amplifier Chevron",
            role: ComponentRole::Modifier,
            element: Element::Light,
            behavior: Behavior::Amplify,
            meaning: "stacked chevrons; increases output, heat, speed, or scale",
            template: pts![
                (18.0, 78.0),
                (50.0, 28.0),
                (82.0, 78.0),
                (26.0, 88.0),
                (50.0, 50.0),
                (74.0, 88.0)
            ],
        },
        RuneComponent {
            id: "sub-bind-cross",
            name: "Bind Cross",
            role: ComponentRole::Modifier,
            element: Element::Arcane,
            behavior: Behavior::Bind,
            meaning: "crossed anchor; locks reactions together and improves cohesion",
            template: pts![
                (18.0, 18.0),
                (82.0, 82.0),
                (82.0, 18.0),
                (18.0, 82.0),
                (50.0, 12.0),
                (50.0, 88.0)
            ],
        },
        RuneComponent {
            id: "sub-spiral",
            name: "Cycle Spiral",
            role: ComponentRole::Modifier,
            element: Element::Water,
            behavior: Behavior::Cycle,
            meaning: "spiral current; repeats, recirculates, and feeds loops",
            template: pts![
                (50.0, 50.0),
                (62.0, 42.0),
                (70.0, 54.0),
                (58.0, 70.0),
                (34.0, 66.0),
                (26.0, 38.0),
                (52.0, 18.0),
                (84.0, 42.0),
                (72.0, 84.0),
                (24.0, 88.0)
            ],
        },
        RuneComponent {
            id: "sub-splitter",
            name: "Fork Splitter",
            role: ComponentRole::Modifier,
            element: Element::Lightning,
            behavior: Behavior::Split,
            meaning: "forked path; branches beams, arcs, currents, or projectiles",
            template: pts![
                (50.0, 88.0),
                (50.0, 42.0),
                (18.0, 14.0),
                (50.0, 42.0),
                (82.0, 14.0)
            ],
        },
        RuneComponent {
            id: "sub-converger",
            name: "Converger",
            role: ComponentRole::Modifier,
            element: Element::Arcane,
            behavior: Behavior::Converge,
            meaning: "inward triangle; pulls forces into the core reaction",
            template: pts![
                (16.0, 22.0),
                (50.0, 78.0),
                (84.0, 22.0),
                (16.0, 22.0),
                (50.0, 18.0),
                (50.0, 78.0)
            ],
        },
        RuneComponent {
            id: "sub-inverter",
            name: "Inverter Hook",
            role: ComponentRole::Modifier,
            element: Element::Shadow,
            behavior: Behavior::Invert,
            meaning: "reversal hook; flips polarity, phase, or elemental expression",
            template: pts![
                (74.0, 18.0),
                (32.0, 18.0),
                (26.0, 50.0),
                (62.0, 50.0),
                (74.0, 82.0),
                (28.0, 82.0)
            ],
        },
        RuneComponent {
            id: "sub-ward-pentacle",
            name: "Ward Pentacle",
            role: ComponentRole::Modifier,
            element: Element::Light,
            behavior: Behavior::Ward,
            meaning: "pentacle-like ward; containment, boundary, protection",
            template: pts![
                (50.0, 10.0),
                (62.0, 42.0),
                (96.0, 42.0),
                (68.0, 62.0),
                (80.0, 94.0),
                (50.0, 74.0),
                (20.0, 94.0),
                (32.0, 62.0),
                (4.0, 42.0),
                (38.0, 42.0),
                (50.0, 10.0)
            ],
        },
        RuneComponent {
            id: "fehu",
            name: "Fehu",
            role: ComponentRole::Modifier,
            element: Element::Earth,
            behavior: Behavior::Amplify,
            meaning: "wealth, fuel, movable resources",
            template: pts![
                (24.0, 12.0),
                (24.0, 88.0),
                (24.0, 18.0),
                (78.0, 38.0),
                (24.0, 42.0),
                (68.0, 60.0)
            ],
        },
        RuneComponent {
            id: "uruz",
            name: "Uruz",
            role: ComponentRole::Modifier,
            element: Element::Earth,
            behavior: Behavior::Fortify,
            meaning: "strength, endurance, wild force",
            template: pts![(24.0, 12.0), (24.0, 82.0), (72.0, 82.0), (72.0, 12.0)],
        },
        RuneComponent {
            id: "thurisaz",
            name: "Thurisaz",
            role: ComponentRole::Modifier,
            element: Element::Fire,
            behavior: Behavior::Pierce,
            meaning: "thorn, disruption, warding edge",
            template: pts![
                (28.0, 10.0),
                (28.0, 90.0),
                (28.0, 24.0),
                (74.0, 50.0),
                (28.0, 76.0)
            ],
        },
        RuneComponent {
            id: "ansuz",
            name: "Ansuz",
            role: ComponentRole::Modifier,
            element: Element::Air,
            behavior: Behavior::Command,
            meaning: "voice, signal, command",
            template: pts![
                (28.0, 88.0),
                (28.0, 12.0),
                (28.0, 26.0),
                (78.0, 44.0),
                (28.0, 52.0),
                (66.0, 68.0)
            ],
        },
        RuneComponent {
            id: "raido",
            name: "Raido",
            role: ComponentRole::Modifier,
            element: Element::Air,
            behavior: Behavior::Direct,
            meaning: "journey, path, motion",
            template: pts![
                (30.0, 12.0),
                (30.0, 88.0),
                (30.0, 12.0),
                (72.0, 32.0),
                (30.0, 54.0),
                (76.0, 88.0)
            ],
        },
        RuneComponent {
            id: "kenaz",
            name: "Kenaz",
            role: ComponentRole::Modifier,
            element: Element::Fire,
            behavior: Behavior::Ignite,
            meaning: "torch, revelation, craft",
            template: pts![(72.0, 14.0), (30.0, 50.0), (72.0, 86.0)],
        },
        RuneComponent {
            id: "gebo",
            name: "Gebo",
            role: ComponentRole::Modifier,
            element: Element::Light,
            behavior: Behavior::Bind,
            meaning: "gift, exchange, balanced bond",
            template: pts![(20.0, 20.0), (80.0, 80.0), (80.0, 20.0), (20.0, 80.0)],
        },
        RuneComponent {
            id: "wunjo",
            name: "Wunjo",
            role: ComponentRole::Modifier,
            element: Element::Light,
            behavior: Behavior::Harmonize,
            meaning: "joy, harmony, luck",
            template: pts![
                (28.0, 12.0),
                (28.0, 88.0),
                (28.0, 12.0),
                (74.0, 36.0),
                (28.0, 58.0)
            ],
        },
        RuneComponent {
            id: "hagalaz",
            name: "Hagalaz",
            role: ComponentRole::Modifier,
            element: Element::Ice,
            behavior: Behavior::Shatter,
            meaning: "hail, storm, fracture",
            template: pts![
                (24.0, 12.0),
                (24.0, 88.0),
                (76.0, 12.0),
                (76.0, 88.0),
                (24.0, 62.0),
                (76.0, 38.0)
            ],
        },
        RuneComponent {
            id: "nauthiz",
            name: "Nauthiz",
            role: ComponentRole::Modifier,
            element: Element::Shadow,
            behavior: Behavior::Constrain,
            meaning: "need, friction, binding",
            template: pts![(50.0, 10.0), (50.0, 90.0), (22.0, 68.0), (78.0, 32.0)],
        },
        RuneComponent {
            id: "isa",
            name: "Isa",
            role: ComponentRole::Modifier,
            element: Element::Ice,
            behavior: Behavior::Freeze,
            meaning: "ice, stillness, focus",
            template: pts![(50.0, 10.0), (50.0, 90.0)],
        },
        RuneComponent {
            id: "jera",
            name: "Jera",
            role: ComponentRole::Modifier,
            element: Element::Earth,
            behavior: Behavior::Cycle,
            meaning: "year, cycle, harvest",
            template: pts![
                (28.0, 22.0),
                (66.0, 22.0),
                (40.0, 50.0),
                (72.0, 50.0),
                (72.0, 78.0),
                (34.0, 78.0),
                (60.0, 50.0),
                (28.0, 50.0)
            ],
        },
        RuneComponent {
            id: "eihwaz",
            name: "Eihwaz",
            role: ComponentRole::Modifier,
            element: Element::Shadow,
            behavior: Behavior::Phase,
            meaning: "yew, axis, transition",
            template: pts![
                (62.0, 10.0),
                (38.0, 50.0),
                (62.0, 90.0),
                (38.0, 10.0),
                (62.0, 50.0),
                (38.0, 90.0)
            ],
        },
        RuneComponent {
            id: "perthro",
            name: "Perthro",
            role: ComponentRole::Modifier,
            element: Element::Arcane,
            behavior: Behavior::Randomize,
            meaning: "chance, hidden lot, summoning",
            template: pts![
                (30.0, 12.0),
                (30.0, 88.0),
                (30.0, 18.0),
                (76.0, 34.0),
                (30.0, 52.0),
                (76.0, 68.0),
                (30.0, 84.0)
            ],
        },
        RuneComponent {
            id: "algiz",
            name: "Algiz",
            role: ComponentRole::Modifier,
            element: Element::Light,
            behavior: Behavior::Ward,
            meaning: "elk, guardian, ward",
            template: pts![
                (50.0, 90.0),
                (50.0, 18.0),
                (50.0, 38.0),
                (20.0, 12.0),
                (50.0, 38.0),
                (80.0, 12.0)
            ],
        },
        RuneComponent {
            id: "sowilo",
            name: "Sowilo",
            role: ComponentRole::Modifier,
            element: Element::Light,
            behavior: Behavior::Radiate,
            meaning: "sun, victory, radiance",
            template: pts![(72.0, 10.0), (30.0, 42.0), (70.0, 58.0), (28.0, 90.0)],
        },
        RuneComponent {
            id: "tiwaz",
            name: "Tiwaz",
            role: ComponentRole::Modifier,
            element: Element::Fire,
            behavior: Behavior::Spear,
            meaning: "Tyr, spear, justice",
            template: pts![
                (50.0, 88.0),
                (50.0, 12.0),
                (50.0, 12.0),
                (24.0, 40.0),
                (50.0, 12.0),
                (76.0, 40.0)
            ],
        },
        RuneComponent {
            id: "berkano",
            name: "Berkano",
            role: ComponentRole::Modifier,
            element: Element::Earth,
            behavior: Behavior::Grow,
            meaning: "birch, birth, renewal",
            template: pts![
                (28.0, 10.0),
                (28.0, 90.0),
                (28.0, 12.0),
                (72.0, 32.0),
                (28.0, 50.0),
                (74.0, 70.0),
                (28.0, 88.0)
            ],
        },
        RuneComponent {
            id: "ehwaz",
            name: "Ehwaz",
            role: ComponentRole::Modifier,
            element: Element::Air,
            behavior: Behavior::Carry,
            meaning: "horse, pair, vehicle",
            template: pts![
                (24.0, 12.0),
                (24.0, 88.0),
                (76.0, 12.0),
                (76.0, 88.0),
                (24.0, 12.0),
                (50.0, 54.0),
                (76.0, 12.0)
            ],
        },
        RuneComponent {
            id: "mannaz",
            name: "Mannaz",
            role: ComponentRole::Modifier,
            element: Element::Air,
            behavior: Behavior::Mirror,
            meaning: "human, mind, mirror",
            template: pts![
                (22.0, 88.0),
                (22.0, 12.0),
                (50.0, 54.0),
                (78.0, 12.0),
                (78.0, 88.0),
                (22.0, 12.0),
                (78.0, 88.0)
            ],
        },
        RuneComponent {
            id: "laguz",
            name: "Laguz",
            role: ComponentRole::Modifier,
            element: Element::Water,
            behavior: Behavior::Flow,
            meaning: "lake, water, intuition",
            template: pts![(34.0, 12.0), (34.0, 88.0), (34.0, 18.0), (74.0, 42.0)],
        },
        RuneComponent {
            id: "ingwaz",
            name: "Ingwaz",
            role: ComponentRole::Modifier,
            element: Element::Earth,
            behavior: Behavior::Seed,
            meaning: "seed, stored power, release",
            template: pts![
                (50.0, 12.0),
                (84.0, 50.0),
                (50.0, 88.0),
                (16.0, 50.0),
                (50.0, 12.0)
            ],
        },
        RuneComponent {
            id: "dagaz",
            name: "Dagaz",
            role: ComponentRole::Modifier,
            element: Element::Light,
            behavior: Behavior::Transform,
            meaning: "day, dawn, breakthrough",
            template: pts![
                (16.0, 16.0),
                (50.0, 50.0),
                (16.0, 84.0),
                (84.0, 16.0),
                (50.0, 50.0),
                (84.0, 84.0),
                (16.0, 16.0),
                (84.0, 16.0),
                (16.0, 84.0),
                (84.0, 84.0)
            ],
        },
        RuneComponent {
            id: "othala",
            name: "Othala",
            role: ComponentRole::Modifier,
            element: Element::Earth,
            behavior: Behavior::Anchor,
            meaning: "heritage, estate, boundary",
            template: pts![
                (50.0, 12.0),
                (78.0, 42.0),
                (50.0, 72.0),
                (22.0, 42.0),
                (50.0, 12.0),
                (36.0, 62.0),
                (22.0, 90.0),
                (64.0, 62.0),
                (78.0, 90.0)
            ],
        },
    ]
}
