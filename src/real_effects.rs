use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy_hanabi::prelude::*;
use bevy_water::WaterQuality;
use bevy_water::water::material::{StandardWaterMaterial, WaterMaterial};

use crate::editor::RuneEditor;
use crate::runes::Element;
use crate::spell::AnomalyKind;

#[derive(Component)]
pub struct RealEffect;

#[derive(Component)]
pub struct RealEffectMotion {
    pub axis: Vec3,
    pub speed: f32,
}

pub fn sync_real_effect_scene(
    mut commands: Commands,
    editor: Res<RuneEditor>,
    existing: Query<Entity, With<RealEffect>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut water_materials: ResMut<Assets<StandardWaterMaterial>>,
    mut effects: ResMut<Assets<EffectAsset>>,
    mut current_signature: Local<Option<u64>>,
) {
    let has_effects = existing.iter().next().is_some();
    let target_signature = editor.spell.active.then(|| spell_signature(&editor));
    if target_signature.is_none() {
        for entity in &existing {
            commands.entity(entity).despawn();
        }
        *current_signature = None;
        return;
    }
    if has_effects && *current_signature == target_signature {
        return;
    }
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    *current_signature = target_signature;

    spawn_spell_base(&mut commands, &mut meshes, &mut materials, &editor);
    spawn_element(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut water_materials,
        &mut effects,
        editor.spell.manifestation.primary,
        1.0,
        editor.spell.manifestation.seed,
    );
    if let Some(secondary) = editor.spell.manifestation.secondary {
        spawn_element(
            &mut commands,
            &mut meshes,
            &mut materials,
            &mut water_materials,
            &mut effects,
            secondary,
            0.55,
            editor.spell.manifestation.seed ^ 0xA73C_59D1,
        );
    }
    spawn_reaction_network(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut effects,
        &editor,
    );
    spawn_anomaly(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut effects,
        &editor,
    );
}

fn spawn_spell_base(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    editor: &RuneEditor,
) {
    let color = editor.spell.manifestation.color;
    let ring_radius = (editor.spell.ring_radius / 120.0).clamp(1.35, 3.3);
    let ring = meshes.add(Torus {
        major_radius: ring_radius,
        minor_radius: 0.018,
    });
    let mat = materials.add(StandardMaterial {
        base_color: color.with_alpha(0.62),
        emissive: LinearRgba::from(color) * 5.0,
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    for layer in 0..5 {
        let s = 1.0 + layer as f32 * 0.065;
        commands.spawn((
            Mesh3d(ring.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, layer as f32 * 0.035, 0.0).with_scale(Vec3::new(s, 1.0, s)),
            RealEffect,
            RealEffectMotion {
                axis: if layer % 2 == 0 { Vec3::Y } else { -Vec3::Y },
                speed: 0.18 + layer as f32 * 0.035,
            },
        ));
    }
    spawn_spell_aura(commands, meshes, materials, editor, ring_radius, color);
    spawn_core_sigil(commands, meshes, materials, editor, ring_radius);

    commands.spawn((
        PointLight {
            intensity: 9000.0,
            range: 18.0,
            color,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 2.8, 0.0),
        RealEffect,
    ));
}

fn spawn_spell_aura(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    editor: &RuneEditor,
    ring_radius: f32,
    color: Color,
) {
    let aura_mesh = meshes.add(Cylinder {
        radius: 1.0,
        half_height: 0.004,
    });
    let primary = color;
    let secondary = editor
        .spell
        .manifestation
        .secondary
        .map(|element| element.color())
        .unwrap_or(editor.spell.manifestation.primary.color());
    let colors = [
        (primary, 0.055, 4.5, 1.14),
        (secondary, 0.038, 3.2, 0.78),
        (blend_runtime(primary, secondary, 0.5), 0.032, 5.8, 1.52),
    ];
    for (index, (aura_color, alpha, emission, scale)) in colors.into_iter().enumerate() {
        let mat = materials.add(StandardMaterial {
            base_color: aura_color.with_alpha(alpha),
            emissive: LinearRgba::from(aura_color) * emission,
            alpha_mode: bevy::prelude::AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        commands.spawn((
            Name::new("Bloom Aura Disc"),
            Mesh3d(aura_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(0.0, 0.006 + index as f32 * 0.01, 0.0).with_scale(Vec3::new(
                ring_radius * scale,
                1.0,
                ring_radius * scale,
            )),
            NotShadowCaster,
            RealEffect,
            RealEffectMotion {
                axis: if index % 2 == 0 { Vec3::Y } else { -Vec3::Y },
                speed: 0.06 + index as f32 * 0.035,
            },
        ));
    }

    let ray_mesh = meshes.add(Capsule3d::new(0.01, ring_radius * 0.8));
    let ray_mat = materials.add(StandardMaterial {
        base_color: primary.with_alpha(0.28),
        emissive: LinearRgba::from(primary) * 7.5,
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let ray_count = if editor.spell.manifestation.stability < 0.5 {
        18
    } else {
        12
    };
    for index in 0..ray_count {
        let angle = index as f32 / ray_count as f32 * std::f32::consts::TAU;
        let offset = 0.52 + hash01(editor.spell.manifestation.seed ^ 0xB100, index) * 0.34;
        let direction = Vec3::new(angle.cos(), 0.0, angle.sin()).normalize();
        commands.spawn((
            Name::new("Bloom Radial Lens"),
            Mesh3d(ray_mesh.clone()),
            MeshMaterial3d(ray_mat.clone()),
            Transform::from_xyz(
                angle.cos() * ring_radius * offset,
                0.052,
                angle.sin() * ring_radius * offset,
            )
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, direction))
            .with_scale(Vec3::new(1.0, 0.62, 1.0)),
            NotShadowCaster,
            RealEffect,
            RealEffectMotion {
                axis: Vec3::Y,
                speed: 0.12 + index as f32 * 0.003,
            },
        ));
    }
}

fn spawn_element(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    water_materials: &mut Assets<StandardWaterMaterial>,
    effects: &mut Assets<EffectAsset>,
    element: Element,
    scale: f32,
    seed: u32,
) {
    match element {
        Element::Fire => spawn_fire(commands, effects, scale, seed),
        Element::Water => spawn_water(commands, meshes, water_materials, effects, scale, seed),
        Element::Air => spawn_air(commands, meshes, materials, effects, scale, seed),
        Element::Earth => spawn_earth(commands, meshes, materials, effects, scale, seed),
        Element::Light => spawn_star(commands, effects, scale, seed, Element::Light.color()),
        Element::Lightning => spawn_lightning(commands, effects, scale, seed),
        Element::Ice => spawn_ice(commands, meshes, materials, effects, scale, seed),
        Element::Shadow => spawn_shadow(commands, effects, scale, seed),
        Element::Arcane => spawn_arcane(commands, effects, scale, seed),
    }
}

fn spawn_reaction_network(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    effects: &mut Assets<EffectAsset>,
    editor: &RuneEditor,
) {
    let color = editor.spell.manifestation.color;
    let node_mesh = meshes.add(Sphere::new(0.055).mesh().ico(2).unwrap());
    let node_mat = materials.add(StandardMaterial {
        base_color: color.with_alpha(0.76),
        emissive: LinearRgba::from(color) * 6.0,
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let center = Vec3::new(0.0, 0.22, 0.0);
    for rune in &editor.spell.runes {
        let pos2 = (rune.center - editor.spell.ring_center) / 120.0;
        let radius_limit = (editor.spell.ring_radius / 120.0).clamp(1.1, 3.5);
        let pos2 = pos2.clamp_length_max(radius_limit * 1.08);
        let pos = Vec3::new(
            pos2.x,
            0.22 + behavior_height(rune.component.behavior),
            pos2.y,
        );
        commands.spawn((
            Name::new("Reaction Node"),
            Mesh3d(node_mesh.clone()),
            MeshMaterial3d(node_mat.clone()),
            Transform::from_translation(pos).with_scale(Vec3::splat(0.75 + rune.score * 0.8)),
            RealEffect,
            RealEffectMotion {
                axis: Vec3::Y,
                speed: 0.18 + rune.score * 0.2,
            },
        ));
        spawn_segment(
            commands,
            meshes,
            node_mat.clone(),
            center,
            pos,
            0.009 + rune.score * 0.012,
            "Reaction Link",
        );
    }

    let tags = &editor.spell.manifestation.tags;
    if tags.iter().any(|tag| *tag == "focused-amplification") {
        spawn_star(
            commands,
            effects,
            0.75,
            editor.spell.manifestation.seed ^ 0xA911,
            color,
        );
    }
    if tags.iter().any(|tag| *tag == "branching-vector") {
        spawn_lightning(
            commands,
            effects,
            0.72,
            editor.spell.manifestation.seed ^ 0xB121,
        );
    }
    if tags.iter().any(|tag| *tag == "recirculating-current") {
        let current = effects.add(gpu_orbit(
            "GPU Recirculating Current",
            32768,
            5200.0,
            1.2,
            1.45,
            16.0,
            Vec4::new(0.25, 1.4, 2.6, 0.0),
            Vec4::new(0.35, 1.8, 3.4, 0.52),
            Vec4::new(0.05, 0.45, 1.1, 0.0),
            Vec3::new(0.5, 0.026, 0.026),
            editor.spell.manifestation.seed ^ 0xC471,
        ));
        commands.spawn((
            Name::new("GPU Recirculating Current"),
            ParticleEffect::new(current),
            Transform::from_xyz(0.0, 0.45, 0.0),
            RealEffect,
        ));
    }
    if tags.iter().any(|tag| *tag == "sealed-boundary") {
        spawn_arcane(
            commands,
            effects,
            0.62,
            editor.spell.manifestation.seed ^ 0x5EA1,
        );
    }
    if tags.iter().any(|tag| *tag == "negative-radiance") {
        spawn_shadow(
            commands,
            effects,
            0.7,
            editor.spell.manifestation.seed ^ 0xD00D,
        );
    }
}

fn behavior_height(behavior: crate::runes::Behavior) -> f32 {
    match behavior {
        crate::runes::Behavior::Amplify => 0.34,
        crate::runes::Behavior::Split => 0.26,
        crate::runes::Behavior::Converge => 0.2,
        crate::runes::Behavior::Ward | crate::runes::Behavior::Bind => 0.12,
        crate::runes::Behavior::Anchor => -0.08,
        _ => 0.0,
    }
}

fn spawn_anomaly(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    effects: &mut Assets<EffectAsset>,
    editor: &RuneEditor,
) {
    let Some(anomaly) = editor.spell.manifestation.anomaly else {
        return;
    };
    let base = editor.spell.manifestation.color;
    let color = match anomaly.kind {
        AnomalyKind::Paradox => Color::srgb(1.0, 0.2, 0.95),
        AnomalyKind::Singularity => Color::srgb(0.25, 0.05, 1.0),
        AnomalyKind::WildBloom => Color::srgb(0.45, 1.0, 0.22),
        AnomalyKind::Echo => Color::srgb(0.4, 0.9, 1.0),
        AnomalyKind::Fracture => Color::srgb(1.0, 0.82, 0.35),
        AnomalyKind::Transmutation => blend_runtime(base, Element::Arcane.color(), 0.55),
    };
    let ring = meshes.add(Torus {
        major_radius: 0.72 + anomaly.intensity * 0.42,
        minor_radius: 0.012 + anomaly.intensity * 0.01,
    });
    let mat = materials.add(StandardMaterial {
        base_color: color.with_alpha(0.45),
        emissive: LinearRgba::from(color) * (6.0 + anomaly.intensity * 4.0),
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    for i in 0..6 {
        let angle = anomaly.phase * std::f32::consts::TAU + i as f32 * 0.31;
        commands.spawn((
            Name::new("Procedural Anomaly Ring"),
            Mesh3d(ring.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, 0.45 + i as f32 * 0.16, 0.0).with_rotation(Quat::from_euler(
                EulerRot::XYZ,
                angle,
                i as f32 * 0.6,
                angle * 0.5,
            )),
            RealEffect,
            RealEffectMotion {
                axis: Vec3::new(0.35 + i as f32 * 0.1, 1.0, 0.2).normalize(),
                speed: 0.35 + anomaly.intensity * 0.18 + i as f32 * 0.04,
            },
        ));
    }

    let effect = match anomaly.kind {
        AnomalyKind::Singularity => gpu_plume(
            "GPU Anomaly Singularity",
            65536,
            7200.0,
            1.45,
            2.1,
            Vec3::ZERO,
            -1.8,
            -0.4,
            Vec3::new(0.0, -0.25, 0.0),
            0.2,
            anomaly_colors(color),
            Vec3::new(0.16, 0.16, 0.16),
            Vec3::new(0.02, 0.02, 0.02),
            editor.spell.manifestation.seed ^ 0xA04A,
            true,
        ),
        AnomalyKind::WildBloom => gpu_plume(
            "GPU Anomaly Wild Bloom",
            65536,
            8400.0,
            1.25,
            0.55,
            Vec3::new(0.0, -0.6, 0.0),
            1.2,
            4.0,
            Vec3::Y * 1.8,
            0.65,
            anomaly_colors(color),
            Vec3::new(0.12, 0.32, 0.12),
            Vec3::new(0.85, 0.85, 0.85),
            editor.spell.manifestation.seed ^ 0xB100,
            true,
        ),
        _ => {
            let c = color.to_linear().to_vec4();
            gpu_orbit(
                "GPU Procedural Anomaly",
                65536,
                8600.0 * anomaly.intensity,
                0.9 + anomaly.intensity * 0.35,
                1.15 + anomaly.intensity * 0.5,
                24.0 + anomaly.intensity * 28.0,
                Vec4::new(c.x * 4.0, c.y * 4.0, c.z * 4.0, 0.0),
                Vec4::new(c.x * 8.0, c.y * 8.0, c.z * 8.0, 0.72),
                Vec4::new(c.x * 1.4, c.y * 1.4, c.z * 1.4, 0.0),
                Vec3::new(0.52, 0.03, 0.03),
                editor.spell.manifestation.seed ^ 0x99F0,
            )
        }
    };
    commands.spawn((
        Name::new("GPU Procedural Anomaly"),
        ParticleEffect::new(effects.add(effect)),
        Transform::from_xyz(0.0, 0.9, 0.0),
        RealEffect,
    ));
}

fn anomaly_colors(color: Color) -> [Vec4; 4] {
    let c = color.to_linear().to_vec4();
    [
        Vec4::new(c.x * 3.0, c.y * 3.0, c.z * 3.0, 0.0),
        Vec4::new(c.x * 8.0, c.y * 8.0, c.z * 8.0, 0.78),
        Vec4::new(c.x * 2.0, c.y * 2.0, c.z * 2.0, 0.32),
        Vec4::new(c.x * 0.2, c.y * 0.2, c.z * 0.2, 0.0),
    ]
}

fn blend_runtime(a: Color, b: Color, t: f32) -> Color {
    let a = a.to_srgba();
    let b = b.to_srgba();
    Color::srgba(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        1.0,
    )
}

fn spawn_core_sigil(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    editor: &RuneEditor,
    ring_radius: f32,
) {
    let color = editor
        .spell
        .core
        .as_ref()
        .map(|core| core.component.element.color())
        .unwrap_or(editor.spell.manifestation.primary.color());
    let core_mat = materials.add(StandardMaterial {
        base_color: color.with_alpha(0.88),
        emissive: LinearRgba::from(color) * 8.0,
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Name::new("Rendered Core Orb"),
        Mesh3d(meshes.add(Sphere::new(0.12).mesh().ico(3).unwrap())),
        MeshMaterial3d(core_mat.clone()),
        Transform::from_xyz(0.0, 0.2, 0.0),
        RealEffect,
        RealEffectMotion {
            axis: Vec3::Y,
            speed: 0.55,
        },
    ));

    let Some(core) = editor.spell.core.as_ref() else {
        return;
    };
    let (min, max) = core.component.template.iter().fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(min, max), p| (min.min(*p), max.max(*p)),
    );
    let source_center = (min + max) * 0.5;
    let scale = ring_radius * 0.42 / (max.x - min.x).max(max.y - min.y).max(1.0);
    let points = core
        .component
        .template
        .iter()
        .map(|p| {
            let p = (*p - source_center) * scale;
            Vec3::new(p.x, 0.18, p.y)
        })
        .collect::<Vec<_>>();
    for pair in points.windows(2) {
        spawn_segment(
            commands,
            meshes,
            core_mat.clone(),
            pair[0],
            pair[1],
            0.022,
            "Rendered Core Stroke",
        );
    }
}

fn spawn_fire(commands: &mut Commands, effects: &mut Assets<EffectAsset>, scale: f32, seed: u32) {
    let flame = effects.add(gpu_plume(
        "runewitch_gpu_fire",
        65536,
        9500.0 * scale,
        0.92,
        0.35 * scale,
        Vec3::new(0.0, -1.0, 0.0),
        2.3,
        7.5,
        Vec3::Y * 4.0,
        5.0,
        [
            Vec4::new(12.0, 9.0, 2.0, 0.0),
            Vec4::new(14.0, 4.5, 0.45, 0.95),
            Vec4::new(5.0, 0.22, 0.04, 0.38),
            Vec4::new(0.08, 0.02, 0.01, 0.0),
        ],
        Vec3::new(0.18, 0.42, 0.18),
        Vec3::new(0.75, 1.75, 0.75),
        seed,
        true,
    ));
    commands.spawn((
        Name::new("GPU Fire"),
        ParticleEffect::new(flame),
        Transform::from_xyz(0.0, 0.12, 0.0),
        RealEffect,
    ));

    let smoke = effects.add(gpu_plume(
        "runewitch_gpu_smoke",
        32768,
        1700.0 * scale,
        2.4,
        0.55 * scale,
        Vec3::new(0.0, -1.2, 0.0),
        0.6,
        2.6,
        Vec3::Y * 0.85,
        1.6,
        [
            Vec4::new(0.08, 0.08, 0.08, 0.0),
            Vec4::new(0.28, 0.28, 0.26, 0.32),
            Vec4::new(0.18, 0.18, 0.18, 0.18),
            Vec4::new(0.02, 0.02, 0.02, 0.0),
        ],
        Vec3::new(0.45, 0.45, 0.45),
        Vec3::new(1.35, 1.35, 1.35),
        seed ^ 0x55AA,
        false,
    ));
    commands.spawn((
        Name::new("GPU Smoke"),
        ParticleEffect::new(smoke),
        Transform::from_xyz(0.0, 1.0, 0.0),
        RealEffect,
    ));
}

fn spawn_water(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    water_materials: &mut Assets<StandardWaterMaterial>,
    effects: &mut Assets<EffectAsset>,
    scale: f32,
    seed: u32,
) {
    let water = water_materials.add(StandardWaterMaterial {
        base: StandardMaterial {
            base_color: Color::srgba(0.06, 0.42, 0.9, 0.58),
            alpha_mode: bevy::prelude::AlphaMode::Blend,
            perceptual_roughness: 0.04,
            reflectance: 0.82,
            ..default()
        },
        extension: WaterMaterial {
            amplitude: 0.42 * scale,
            clarity: 0.62,
            deep_color: Color::srgba(0.01, 0.08, 0.24, 1.0),
            shallow_color: Color::srgba(0.18, 0.9, 1.0, 1.0),
            edge_color: Color::srgba(0.85, 1.0, 1.0, 1.0),
            edge_scale: 0.16,
            coord_offset: Vec2::new(seed as f32 % 113.0, seed as f32 % 71.0),
            coord_scale: Vec2::splat(5.5 * scale),
            wave_dir_a: Vec2::new(1.0, 0.35).normalize(),
            wave_dir_b: Vec2::new(-0.2, 1.0).normalize(),
            wave_blend: 0.55,
            quality: WaterQuality::Ultra.into(),
        },
    });
    commands.spawn((
        Name::new("Shader Water"),
        Mesh3d(
            meshes.add(
                Plane3d::default()
                    .mesh()
                    .size(5.2 * scale, 5.2 * scale)
                    .subdivisions(64),
            ),
        ),
        MeshMaterial3d(water),
        Transform::from_xyz(0.0, 0.03, 0.0),
        NotShadowCaster,
        RealEffect,
    ));

    let spray = effects.add(gpu_plume(
        "runewitch_gpu_water_spray",
        32768,
        4200.0 * scale,
        1.15,
        1.3 * scale,
        Vec3::ZERO,
        1.4,
        4.5,
        Vec3::Y * -1.1,
        0.8,
        [
            Vec4::new(0.55, 1.4, 2.6, 0.0),
            Vec4::new(0.45, 1.5, 3.2, 0.72),
            Vec4::new(0.16, 0.68, 1.4, 0.38),
            Vec4::new(0.05, 0.2, 0.6, 0.0),
        ],
        Vec3::new(0.055, 0.09, 0.055),
        Vec3::new(0.18, 0.28, 0.18),
        seed ^ 0x90AB,
        true,
    ));
    commands.spawn((
        Name::new("GPU Water Spray"),
        ParticleEffect::new(spray),
        Transform::from_xyz(0.0, 0.35, 0.0),
        RealEffect,
    ));
}

fn spawn_air(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    effects: &mut Assets<EffectAsset>,
    scale: f32,
    seed: u32,
) {
    let ribbon_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.62, 1.0, 0.86, 0.18),
        emissive: LinearRgba::from(Color::srgb(0.62, 1.0, 0.86)) * 1.8,
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let streak = meshes.add(Capsule3d::new(0.018, 0.92));
    for ring in 0..4 {
        let radius = (0.9 + ring as f32 * 0.38) * scale;
        for i in 0..28 {
            let a = (i as f32 / 28.0) * std::f32::consts::TAU + ring as f32 * 0.42;
            let h = 0.35 + ring as f32 * 0.34 + (a * 2.0).sin() * 0.08;
            let pos = Vec3::new(a.cos() * radius, h, a.sin() * radius);
            let tangent = Vec3::new(-a.sin(), 0.26 + ring as f32 * 0.05, a.cos()).normalize();
            commands.spawn((
                Name::new("Air Ribbon"),
                Mesh3d(streak.clone()),
                MeshMaterial3d(ribbon_mat.clone()),
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, tangent))
                    .with_scale(Vec3::new(
                        1.0,
                        0.85 + hash01(seed ^ 8, i + ring * 64) * 0.75,
                        1.0,
                    )),
                RealEffect,
                RealEffectMotion {
                    axis: Vec3::Y,
                    speed: 0.7 + ring as f32 * 0.22,
                },
            ));
        }
    }

    for (name, radius, height, rate, spin, y) in [
        ("GPU Low Wind Shear", 2.25, 1.35, 5200.0, 12.0, 0.35),
        ("GPU Mid Wind Spiral", 1.65, 1.0, 6200.0, 20.0, 0.9),
        ("GPU High Wind Filaments", 1.05, 0.75, 4600.0, 32.0, 1.45),
    ] {
        let stream = effects.add(gpu_orbit(
            name,
            49152,
            rate * scale,
            height,
            radius * scale,
            spin,
            Vec4::new(0.4, 2.0, 1.35, 0.0),
            Vec4::new(0.52, 2.8, 1.9, 0.42),
            Vec4::new(0.16, 0.75, 0.55, 0.0),
            Vec3::new(0.7, 0.022, 0.022),
            seed ^ ((radius * 100.0) as u32),
        ));
        commands.spawn((
            Name::new(name),
            ParticleEffect::new(stream),
            Transform::from_xyz(0.0, y, 0.0).with_rotation(Quat::from_euler(
                EulerRot::XYZ,
                0.32,
                0.0,
                0.18,
            )),
            RealEffect,
        ));
    }
}

fn spawn_earth(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    effects: &mut Assets<EffectAsset>,
    scale: f32,
    seed: u32,
) {
    let ground_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.17, 0.1),
        perceptual_roughness: 0.96,
        ..default()
    });
    commands.spawn((
        Name::new("Raised Earth Plate"),
        Mesh3d(meshes.add(Cylinder {
            radius: 2.55 * scale,
            half_height: 0.08,
        })),
        MeshMaterial3d(ground_mat),
        Transform::from_xyz(0.0, -0.17, 0.0),
        RealEffect,
    ));

    let mesh = meshes.add(Cuboid::new(0.46, 0.3, 0.38));
    let mats = [
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.31, 0.17),
            perceptual_roughness: 0.92,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.23, 0.24, 0.17),
            perceptual_roughness: 0.95,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgb(0.48, 0.42, 0.29),
            perceptual_roughness: 0.9,
            ..default()
        }),
    ];
    let pillar = meshes.add(Cylinder {
        radius: 0.12,
        half_height: 0.42,
    });
    let pillar_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.31, 0.17),
        perceptual_roughness: 0.92,
        ..default()
    });
    for i in 0..72 {
        let a = hash01(seed, i) * std::f32::consts::TAU;
        let r = 0.35 + hash01(seed ^ 1, i) * 2.25 * scale;
        let y = -0.05 + hash01(seed ^ 2, i) * 0.9;
        commands.spawn((
            Name::new("Earth Chunk"),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mats[i as usize % mats.len()].clone()),
            Transform::from_xyz(a.cos() * r, y, a.sin() * r)
                .with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    hash01(seed ^ 3, i) * 3.1,
                    hash01(seed ^ 4, i) * 3.1,
                    hash01(seed ^ 5, i) * 3.1,
                ))
                .with_scale(Vec3::splat(0.55 + hash01(seed ^ 6, i) * 1.4)),
            RealEffect,
            RealEffectMotion {
                axis: Vec3::Y,
                speed: 0.08 + hash01(seed ^ 7, i) * 0.2,
            },
        ));
    }
    for i in 0..14 {
        let a = i as f32 / 14.0 * std::f32::consts::TAU;
        let r = (0.8 + hash01(seed ^ 22, i) * 1.35) * scale;
        commands.spawn((
            Name::new("Earth Pillar"),
            Mesh3d(pillar.clone()),
            MeshMaterial3d(pillar_mat.clone()),
            Transform::from_xyz(a.cos() * r, 0.05 + hash01(seed ^ 23, i) * 0.38, a.sin() * r)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.25, a, -0.18)),
            RealEffect,
            RealEffectMotion {
                axis: Vec3::Y,
                speed: 0.05,
            },
        ));
    }

    let dust = effects.add(gpu_plume(
        "runewitch_gpu_earth_dust",
        32768,
        2600.0 * scale,
        1.9,
        1.85 * scale,
        Vec3::new(0.0, -0.5, 0.0),
        0.35,
        1.6,
        Vec3::Y * 0.45,
        1.25,
        [
            Vec4::new(0.22, 0.17, 0.1, 0.0),
            Vec4::new(0.58, 0.45, 0.24, 0.28),
            Vec4::new(0.38, 0.3, 0.18, 0.16),
            Vec4::new(0.08, 0.06, 0.04, 0.0),
        ],
        Vec3::new(0.34, 0.26, 0.34),
        Vec3::new(1.25, 0.8, 1.25),
        seed ^ 0xD157,
        false,
    ));
    commands.spawn((
        Name::new("GPU Earth Dust"),
        ParticleEffect::new(dust),
        Transform::from_xyz(0.0, 0.1, 0.0),
        RealEffect,
    ));
}

fn spawn_star(
    commands: &mut Commands,
    effects: &mut Assets<EffectAsset>,
    scale: f32,
    seed: u32,
    color: Color,
) {
    let c = color.to_linear().to_vec4();
    let rays = effects.add(gpu_orbit(
        "runewitch_gpu_star_rays",
        65536,
        8200.0 * scale,
        0.85,
        0.85 * scale,
        28.0,
        Vec4::new(c.x * 8.0, c.y * 8.0, c.z * 8.0, 0.0),
        Vec4::new(c.x * 12.0, c.y * 12.0, c.z * 12.0, 0.85),
        Vec4::new(c.x * 3.0, c.y * 3.0, c.z * 3.0, 0.0),
        Vec3::new(0.52, 0.035, 0.035),
        seed,
    ));
    commands.spawn((
        Name::new("GPU Star Rays"),
        ParticleEffect::new(rays),
        Transform::from_xyz(0.0, 1.0, 0.0),
        RealEffect,
    ));
}

fn spawn_lightning(
    commands: &mut Commands,
    effects: &mut Assets<EffectAsset>,
    scale: f32,
    seed: u32,
) {
    let bolts = effects.add(gpu_orbit(
        "runewitch_gpu_lightning",
        65536,
        12000.0 * scale,
        0.18,
        2.2 * scale,
        90.0,
        Vec4::new(3.0, 7.5, 14.0, 0.0),
        Vec4::new(5.0, 11.0, 18.0, 1.0),
        Vec4::new(0.4, 1.2, 3.0, 0.0),
        Vec3::new(0.75, 0.025, 0.025),
        seed,
    ));
    commands.spawn((
        Name::new("GPU Lightning"),
        ParticleEffect::new(bolts),
        Transform::from_xyz(0.0, 1.1, 0.0),
        RealEffect,
    ));
}

fn spawn_ice(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    effects: &mut Assets<EffectAsset>,
    scale: f32,
    seed: u32,
) {
    let crystal = meshes.add(Cone {
        radius: 0.14,
        height: 1.0,
    });
    let mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.65, 0.94, 1.0, 0.62),
        alpha_mode: bevy::prelude::AlphaMode::Blend,
        perceptual_roughness: 0.02,
        ..default()
    });
    for i in 0..28 {
        let a = hash01(seed, i) * std::f32::consts::TAU;
        let r = 0.35 + hash01(seed ^ 1, i) * 1.8 * scale;
        commands.spawn((
            Name::new("Ice Crystal"),
            Mesh3d(crystal.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(a.cos() * r, 0.35 + hash01(seed ^ 2, i) * 0.9, a.sin() * r)
                .with_scale(Vec3::splat(0.75 + hash01(seed ^ 3, i) * 0.95)),
            RealEffect,
            RealEffectMotion {
                axis: Vec3::Y,
                speed: 0.16,
            },
        ));
    }
    spawn_star(
        commands,
        effects,
        scale * 0.55,
        seed ^ 0x1CE,
        Element::Ice.color(),
    );
}

fn spawn_shadow(commands: &mut Commands, effects: &mut Assets<EffectAsset>, scale: f32, seed: u32) {
    let shadow = effects.add(gpu_plume(
        "runewitch_gpu_shadow_mist",
        65536,
        5200.0 * scale,
        1.9,
        1.5 * scale,
        Vec3::new(0.0, -0.75, 0.0),
        0.7,
        2.4,
        Vec3::Y * 0.25,
        0.55,
        [
            Vec4::new(0.22, 0.02, 0.55, 0.0),
            Vec4::new(0.5, 0.06, 1.1, 0.46),
            Vec4::new(0.16, 0.0, 0.34, 0.28),
            Vec4::new(0.0, 0.0, 0.0, 0.0),
        ],
        Vec3::new(0.62, 0.62, 0.62),
        Vec3::new(1.55, 1.55, 1.55),
        seed,
        false,
    ));
    commands.spawn((
        Name::new("GPU Shadow Mist"),
        ParticleEffect::new(shadow),
        Transform::from_xyz(0.0, 0.45, 0.0),
        RealEffect,
    ));
}

fn spawn_arcane(commands: &mut Commands, effects: &mut Assets<EffectAsset>, scale: f32, seed: u32) {
    let portal = effects.add(gpu_orbit(
        "runewitch_gpu_arcane_gate",
        65536,
        9000.0 * scale,
        1.2,
        1.35 * scale,
        36.0,
        Vec4::new(5.0, 1.4, 9.0, 0.0),
        Vec4::new(7.5, 2.6, 14.0, 0.72),
        Vec4::new(1.4, 0.25, 3.5, 0.0),
        Vec3::new(0.46, 0.04, 0.04),
        seed,
    ));
    commands.spawn((
        Name::new("GPU Arcane Gate"),
        ParticleEffect::new(portal),
        Transform::from_xyz(0.0, 0.95, 0.0),
        RealEffect,
    ));
}

#[allow(clippy::too_many_arguments)]
fn gpu_plume(
    name: &'static str,
    capacity: u32,
    rate: f32,
    lifetime: f32,
    radius: f32,
    velocity_center: Vec3,
    min_speed: f32,
    max_speed: f32,
    accel: Vec3,
    drag: f32,
    colors: [Vec4; 4],
    start_size: Vec3,
    end_size: Vec3,
    seed: u32,
    orient: bool,
) -> EffectAsset {
    let writer = ExprWriter::new();
    let init_pos = SetPositionCircleModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        axis: writer.lit(Vec3::Y).expr(),
        radius: writer.lit(radius).expr(),
        dimension: ShapeDimension::Volume,
    };
    let init_vel = SetVelocitySphereModifier {
        center: writer.lit(velocity_center).expr(),
        speed: writer.lit(min_speed).uniform(writer.lit(max_speed)).expr(),
    };
    let init_age = SetAttributeModifier::new(Attribute::AGE, writer.lit(0.0).expr());
    let init_lifetime = SetAttributeModifier::new(
        Attribute::LIFETIME,
        writer
            .lit(lifetime * 0.72)
            .uniform(writer.lit(lifetime * 1.28))
            .expr(),
    );
    let update_accel = AccelModifier::new(writer.lit(accel).expr());
    let update_drag = LinearDragModifier::new(writer.lit(drag).expr());

    let mut color = bevy_hanabi::Gradient::new();
    color.add_key(0.0, colors[0]);
    color.add_key(0.14, colors[1]);
    color.add_key(0.72, colors[2]);
    color.add_key(1.0, colors[3]);
    let mut size = bevy_hanabi::Gradient::new();
    size.add_key(0.0, start_size * 0.45);
    size.add_key(0.22, start_size);
    size.add_key(1.0, end_size);

    let mut module = writer.finish();
    let round = RoundModifier::ellipse(&mut module);
    let mut effect = EffectAsset::new(capacity, SpawnerSettings::rate(rate.into()), module)
        .with_name(name)
        .init(init_pos)
        .init(init_vel)
        .init(init_age)
        .init(init_lifetime)
        .update(update_accel)
        .update(update_drag)
        .render(ColorOverLifetimeModifier::new(color))
        .render(SizeOverLifetimeModifier {
            gradient: size,
            screen_space_size: false,
        })
        .render(round);
    if orient {
        effect = effect.render(OrientModifier::new(OrientMode::AlongVelocity));
    }
    effect.prng_seed = seed;
    effect
}

#[allow(clippy::too_many_arguments)]
fn gpu_orbit(
    name: &'static str,
    capacity: u32,
    rate: f32,
    lifetime: f32,
    radius: f32,
    tangent_accel: f32,
    color0: Vec4,
    color1: Vec4,
    color2: Vec4,
    size_value: Vec3,
    seed: u32,
) -> EffectAsset {
    let writer = ExprWriter::new();
    let init_pos = SetPositionCircleModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        axis: writer.lit(Vec3::Y).expr(),
        radius: writer.lit(radius).expr(),
        dimension: ShapeDimension::Surface,
    };
    let init_vel = SetVelocityCircleModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        axis: writer.lit(Vec3::Y).expr(),
        speed: writer.lit(1.5).uniform(writer.lit(5.5)).expr(),
    };
    let init_age = SetAttributeModifier::new(Attribute::AGE, writer.lit(0.0).expr());
    let init_lifetime = SetAttributeModifier::new(
        Attribute::LIFETIME,
        writer
            .lit(lifetime * 0.6)
            .uniform(writer.lit(lifetime * 1.35))
            .expr(),
    );
    let update_drag = LinearDragModifier::new(writer.lit(1.6).expr());

    let mut color = bevy_hanabi::Gradient::new();
    color.add_key(0.0, color0);
    color.add_key(0.22, color1);
    color.add_key(1.0, color2);
    let mut size = bevy_hanabi::Gradient::new();
    size.add_key(0.0, size_value);
    size.add_key(0.8, size_value * 0.55);
    size.add_key(1.0, Vec3::ZERO);

    let mut module = writer.finish();
    let tangent = TangentAccelModifier::constant(&mut module, Vec3::ZERO, Vec3::Y, tangent_accel);
    let round = RoundModifier::constant(&mut module, 0.35);
    let mut effect = EffectAsset::new(capacity, SpawnerSettings::rate(rate.into()), module)
        .with_name(name)
        .init(init_pos)
        .init(init_vel)
        .init(init_age)
        .init(init_lifetime)
        .update(update_drag)
        .update(tangent)
        .render(ColorOverLifetimeModifier::new(color))
        .render(SizeOverLifetimeModifier {
            gradient: size,
            screen_space_size: false,
        })
        .render(OrientModifier::new(OrientMode::AlongVelocity))
        .render(round);
    effect.prng_seed = seed;
    effect
}

pub fn animate_real_effects(
    time: Res<Time>,
    editor: Res<RuneEditor>,
    mut query: Query<(&mut Transform, &RealEffectMotion)>,
) {
    if !editor.spell.active {
        return;
    }
    let dt = time.delta_secs();
    for (mut transform, motion) in &mut query {
        transform.rotate(Quat::from_axis_angle(
            motion.axis.normalize_or_zero(),
            motion.speed * dt,
        ));
    }
}

fn spawn_segment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    a: Vec3,
    b: Vec3,
    radius: f32,
    name: &'static str,
) {
    let midpoint = (a + b) * 0.5;
    let delta = b - a;
    let length = delta.length();
    if length <= 0.001 {
        return;
    }
    commands.spawn((
        Name::new(name),
        Mesh3d(meshes.add(Cylinder {
            radius,
            half_height: length * 0.5,
        })),
        MeshMaterial3d(material),
        Transform::from_translation(midpoint)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, delta.normalize())),
        RealEffect,
    ));
}

fn spell_signature(editor: &RuneEditor) -> u64 {
    let spell = &editor.spell;
    let mut value = spell.manifestation.seed as u64;
    value ^= (element_index(spell.manifestation.primary) as u64) << 32;
    if let Some(secondary) = spell.manifestation.secondary {
        value ^= (element_index(secondary) as u64) << 40;
    }
    value ^= (spell.ring_radius.to_bits() as u64) << 8;
    value ^= (spell.runes.len() as u64) << 48;
    value
}

fn element_index(element: Element) -> u8 {
    match element {
        Element::Fire => 1,
        Element::Water => 2,
        Element::Air => 3,
        Element::Earth => 4,
        Element::Light => 5,
        Element::Lightning => 6,
        Element::Ice => 7,
        Element::Shadow => 8,
        Element::Arcane => 9,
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
