mod editor;
mod real_effects;
mod runes;
mod spell;

use bevy::audio::AudioPlugin;
use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_hanabi::prelude::HanabiPlugin;
use bevy_water::{WaterPlugin, WaterQuality, WaterSettings};

use editor::{
    RuneEditor, draw_editor, editor_input, handle_ui_buttons, scroll_ui_panels, setup_editor,
    update_cameras, update_hud, update_ui_button_styles,
};
use real_effects::{animate_real_effects, sync_real_effect_scene};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.03, 0.035, 0.04)))
        .insert_resource(RuneEditor::default())
        .insert_resource(WaterSettings {
            spawn_tiles: None,
            height: 0.0,
            amplitude: 0.36,
            clarity: 0.52,
            water_quality: WaterQuality::Ultra,
            base_color: Color::srgba(0.06, 0.42, 0.82, 0.62),
            deep_color: Color::srgba(0.02, 0.14, 0.32, 1.0),
            shallow_color: Color::srgba(0.25, 0.86, 1.0, 1.0),
            wave_direction: Vec2::new(1.7, 0.8),
            ..default()
        })
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Runewitch Bevy Atelier".into(),
                        resolution: WindowResolution::new(1400, 900),
                        canvas: Some("#bevy".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                })
                .disable::<AudioPlugin>(),
        )
        .add_plugins((HanabiPlugin, WaterPlugin))
        .add_systems(Startup, setup_editor)
        .add_systems(Update, (editor_input, handle_ui_buttons, scroll_ui_panels))
        .add_systems(
            Update,
            (update_ui_button_styles, update_cameras, update_hud),
        )
        .add_systems(
            Update,
            (draw_editor, sync_real_effect_scene, animate_real_effects),
        )
        .run();
}
