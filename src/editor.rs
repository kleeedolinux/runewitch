use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureDimension, TextureFormat, TextureUsages};
use bevy::render::view::Hdr;
use bevy::ui::widget::ViewportNode;
use bevy::window::PrimaryWindow;

use crate::runes::{ComponentRole, RuneComponent, builtins};
use crate::spell::{SpellGraph, Stroke, compile_spell};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorTool {
    Ink,
    Circle,
    RuneStamp,
    Eraser,
    Select,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Edit,
    Cast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastView {
    Side,
    ThreeQuarter,
    Top,
    Orbit,
}

#[derive(Resource)]
pub struct RuneEditor {
    pub strokes: Vec<Stroke>,
    pub current_stroke: Option<Stroke>,
    pub components: Vec<RuneComponent>,
    pub selected_component: usize,
    pub tool: EditorTool,
    pub mode: ViewMode,
    pub cursor_world: Vec2,
    pub brush_size: f32,
    pub stamp_size: f32,
    pub eraser_size: f32,
    pub grid_size: f32,
    pub show_grid: bool,
    pub show_guides: bool,
    pub snap: bool,
    pub cast_view: CastView,
    pub spell: SpellGraph,
    pub cast_clock: f32,
    pub random_seed: u32,
    pub io_status: String,
}

impl Default for RuneEditor {
    fn default() -> Self {
        let components = builtins();
        let spell = compile_spell(&[], &components);
        Self {
            strokes: Vec::new(),
            current_stroke: None,
            components,
            selected_component: 0,
            tool: EditorTool::Ink,
            mode: ViewMode::Edit,
            cursor_world: Vec2::ZERO,
            brush_size: 4.0,
            stamp_size: 96.0,
            eraser_size: 28.0,
            grid_size: 32.0,
            show_grid: true,
            show_guides: true,
            snap: false,
            cast_view: CastView::ThreeQuarter,
            spell,
            cast_clock: 0.0,
            random_seed: 0xC13C_A7E5,
            io_status: "Import/export ready".to_string(),
        }
    }
}

#[derive(Component)]
pub struct EditorCamera2d;

#[derive(Component)]
pub struct SpellCamera3d;

#[derive(Component)]
pub struct PreviewCamera3d;

#[derive(Component)]
pub struct HudText;

#[derive(Component, Clone)]
pub enum UiAction {
    Tool(EditorTool),
    SelectComponent(usize),
    Cast,
    Edit,
    Clear,
    Undo,
    ToggleGrid,
    ToggleGuides,
    ToggleSnap,
    GridDown,
    GridUp,
    BrushDown,
    BrushUp,
    StampDown,
    StampUp,
    EraserDown,
    EraserUp,
    PlaceOuterRing,
    PlaceInnerRing,
    CenterStamp,
    Compile,
    ExportSpell,
    ImportSpell,
    CastView(CastView),
    GenerateStable,
    GenerateUnstable,
}

#[derive(Component)]
pub struct InspectorText;

#[derive(Component)]
pub struct LeftScrollPanel;

#[derive(Component)]
pub struct RightScrollPanel;

pub fn setup_editor(
    mut commands: Commands,
    editor: Res<RuneEditor>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.spawn((Camera2d, EditorCamera2d));
    commands.spawn((
        Camera3d::default(),
        Camera {
            is_active: false,
            ..default()
        },
        Hdr,
        Tonemapping::None,
        Bloom {
            intensity: 0.34,
            ..default()
        },
        Transform::from_xyz(0.0, 4.2, 7.5).looking_at(Vec3::new(0.0, 0.7, 0.0), Vec3::Y),
        SpellCamera3d,
    ));
    let mut preview_image = Image::new_uninit(
        default(),
        TextureDimension::D2,
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::all(),
    );
    preview_image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let preview_image = images.add(preview_image);
    let preview_camera = commands
        .spawn((
            Camera3d::default(),
            Camera {
                order: -1,
                ..default()
            },
            RenderTarget::Image(preview_image.into()),
            Transform::from_xyz(4.9, 3.2, 5.8).looking_at(Vec3::new(0.0, 0.8, 0.0), Vec3::Y),
            PreviewCamera3d,
        ))
        .id();
    commands.spawn((
        Text::new("Runewitch"),
        TextFont {
            font_size: 15.0,
            ..default()
        },
        TextColor(Color::srgb(0.88, 0.94, 0.88)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(346.0),
            top: Val::Px(12.0),
            max_width: Val::Px(760.0),
            ..default()
        },
        HudText,
    ));
    commands
        .spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(346.0),
                bottom: Val::Px(18.0),
                min_width: Val::Px(152.0),
                height: Val::Px(44.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.12, 0.1, 0.9)),
            UiAction::Edit,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new("Back To Editor"),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 1.0, 0.82)),
            ));
        });
    spawn_editor_ui(&mut commands, &editor, preview_camera);
}

fn spawn_editor_ui(commands: &mut Commands, editor: &RuneEditor, preview_camera: Entity) {
    let panel_bg = BackgroundColor(Color::srgba(0.055, 0.065, 0.07, 0.94));
    let section_text = TextFont {
        font_size: 13.0,
        ..default()
    };

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Px(330.0),
                flex_direction: FlexDirection::Row,
                ..default()
            },
            panel_bg,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Px(62.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(8.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.035, 0.042, 0.046, 0.98)),
                ))
                .with_children(|strip| {
                    for (label, action) in [
                        ("INK", UiAction::Tool(EditorTool::Ink)),
                        ("RING", UiAction::Tool(EditorTool::Circle)),
                        ("RUNE", UiAction::Tool(EditorTool::RuneStamp)),
                        ("ERASE", UiAction::Tool(EditorTool::Eraser)),
                        ("MOVE", UiAction::Tool(EditorTool::Select)),
                    ] {
                        spawn_square_button(strip, label, action);
                    }
                    strip.spawn(Node {
                        height: Val::Px(10.0),
                        ..default()
                    });
                    for (label, action) in [
                        ("OUT", UiAction::PlaceOuterRing),
                        ("IN", UiAction::PlaceInnerRing),
                        ("CTR", UiAction::CenterStamp),
                        ("GRID", UiAction::ToggleGrid),
                        ("SNAP", UiAction::ToggleSnap),
                    ] {
                        spawn_square_button(strip, label, action);
                    }
                });
            parent
                .spawn((
                    Node {
                        width: Val::Px(268.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::all(Val::Px(12.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(9.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollPosition::default(),
                    LeftScrollPanel,
                ))
                .with_children(|palette| {
                    palette.spawn((
                        Text::new("Glyph Library"),
                        TextFont {
                            font_size: 22.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.88, 1.0, 0.78)),
                    ));
                    palette.spawn((
                        Text::new("Core sigils, triggers, and Elder Futhark modifiers"),
                        section_text.clone(),
                        TextColor(Color::srgb(0.62, 0.68, 0.66)),
                    ));
                    for (index, component) in editor.components.iter().enumerate() {
                        let label = format!(
                            "{}\n{} | {} | {}",
                            component.name,
                            role_label(component.role),
                            component.element.label(),
                            component.behavior.label()
                        );
                        spawn_glyph_button(palette, &label, UiAction::SelectComponent(index));
                    }
                });
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Px(370.0),
                padding: UiRect::all(Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            panel_bg,
            ScrollPosition::default(),
            RightScrollPanel,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Preview"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.88, 1.0, 0.78)),
            ));
            parent.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(178.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BorderColor::all(Color::srgba(0.82, 1.0, 0.62, 0.35)),
                BackgroundColor(Color::srgb(0.02, 0.024, 0.028)),
                ViewportNode::new(preview_camera),
            ));
            parent.spawn((
                Text::new("Spell Inspector"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.88, 1.0, 0.78)),
            ));
            parent.spawn((
                Text::new("No spell compiled"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.86, 0.9, 0.88)),
                Node {
                    max_width: Val::Px(296.0),
                    ..default()
                },
                InspectorText,
            ));
            parent.spawn((
                Text::new("Actions"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.62, 0.68, 0.66)),
            ));
            for (label, action) in [
                ("Cast Spell", UiAction::Cast),
                ("Return To Edit", UiAction::Edit),
                ("Compile Recognition", UiAction::Compile),
                ("Export Spell", UiAction::ExportSpell),
                ("Import Spell", UiAction::ImportSpell),
                ("Generate Stable Spell", UiAction::GenerateStable),
                ("Generate Unstable Spell", UiAction::GenerateUnstable),
                ("Undo Stroke", UiAction::Undo),
                ("Clear Canvas", UiAction::Clear),
                ("Place Outer Ring", UiAction::PlaceOuterRing),
                ("Place Inner Ring", UiAction::PlaceInnerRing),
                ("Stamp At Center", UiAction::CenterStamp),
                ("Grid On / Off", UiAction::ToggleGrid),
                ("Guides On / Off", UiAction::ToggleGuides),
                ("Snap On / Off", UiAction::ToggleSnap),
                ("Brush -", UiAction::BrushDown),
                ("Brush +", UiAction::BrushUp),
                ("Stamp -", UiAction::StampDown),
                ("Stamp +", UiAction::StampUp),
                ("Eraser -", UiAction::EraserDown),
                ("Eraser +", UiAction::EraserUp),
                ("Grid -", UiAction::GridDown),
                ("Grid +", UiAction::GridUp),
                ("View Side", UiAction::CastView(CastView::Side)),
                ("View 3/4", UiAction::CastView(CastView::ThreeQuarter)),
                ("View Top", UiAction::CastView(CastView::Top)),
                ("View Orbit", UiAction::CastView(CastView::Orbit)),
            ] {
                spawn_ui_button(parent, label, action);
            }
        });
}

fn spawn_square_button(parent: &mut ChildSpawnerCommands, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(48.0),
                height: Val::Px(38.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.135, 0.145)),
            action,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label.to_string()),
                TextFont {
                    font_size: 10.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.94, 0.92)),
            ));
        });
}

fn spawn_ui_button(parent: &mut ChildSpawnerCommands, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(32.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.135, 0.145)),
            action,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label.to_string()),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.94, 0.92)),
            ));
        });
}

fn spawn_glyph_button(parent: &mut ChildSpawnerCommands, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(48.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.135, 0.145)),
            action,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label.to_string()),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.94, 0.92)),
                Node {
                    max_width: Val::Px(225.0),
                    ..default()
                },
            ));
        });
}

fn role_label(role: crate::runes::ComponentRole) -> &'static str {
    match role {
        crate::runes::ComponentRole::Core => "core",
        crate::runes::ComponentRole::Modifier => "subglyph",
        crate::runes::ComponentRole::Trigger => "trigger",
    }
}

pub fn update_cameras(
    editor: Res<RuneEditor>,
    mut camera2d: Query<&mut Camera, (With<EditorCamera2d>, Without<SpellCamera3d>)>,
    mut camera3d: Query<
        (&mut Camera, &mut Transform),
        (
            With<SpellCamera3d>,
            Without<EditorCamera2d>,
            Without<PreviewCamera3d>,
        ),
    >,
    mut preview3d: Query<
        (&mut Camera, &mut Transform),
        (
            With<PreviewCamera3d>,
            Without<SpellCamera3d>,
            Without<EditorCamera2d>,
        ),
    >,
) {
    if !editor.is_changed() {
        return;
    }
    let edit = editor.mode == ViewMode::Edit;
    if let Ok(mut camera) = camera2d.single_mut() {
        camera.is_active = edit;
    }
    if let Ok((mut camera, mut transform)) = camera3d.single_mut() {
        camera.is_active = !edit;
        let t = editor.cast_clock;
        let position = match editor.cast_view {
            CastView::Side => Vec3::new(7.6, 2.1, 0.0),
            CastView::ThreeQuarter => Vec3::new(4.8, 3.5, 6.6),
            CastView::Top => Vec3::new(0.0, 8.8, 0.04),
            CastView::Orbit => Vec3::new((t * 0.28).cos() * 7.4, 3.4, (t * 0.28).sin() * 7.4),
        };
        *transform =
            Transform::from_translation(position).looking_at(Vec3::new(0.0, 0.8, 0.0), Vec3::Y);
    }
    if let Ok((mut camera, mut transform)) = preview3d.single_mut() {
        camera.is_active = edit;
        let t = editor.cast_clock * 0.2;
        let position = Vec3::new(t.cos() * 5.7, 3.2, t.sin() * 5.7);
        *transform =
            Transform::from_translation(position).looking_at(Vec3::new(0.0, 0.8, 0.0), Vec3::Y);
    }
}

pub fn editor_input(
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut editor: ResMut<RuneEditor>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    if let Some(cursor) = window.cursor_position() {
        let mut world = Vec2::new(
            cursor.x - window.width() * 0.5,
            window.height() * 0.5 - cursor.y,
        );
        if editor.snap && editor.mode == ViewMode::Edit {
            world = (world / editor.grid_size).round() * editor.grid_size;
        }
        editor.cursor_world = world;
        if pointer_over_sidebar(window, cursor) {
            if buttons.just_released(MouseButton::Left) {
                finish_action(&mut editor);
            }
            return;
        }
    }

    if keys.just_pressed(KeyCode::Escape) {
        editor.mode = ViewMode::Edit;
        editor.cast_clock = 0.0;
    }
    if keys.just_pressed(KeyCode::Space) && editor.mode == ViewMode::Edit {
        editor.spell = compile_spell(&editor.strokes, &editor.components);
        editor.mode = ViewMode::Cast;
        editor.cast_clock = 0.0;
    }

    if editor.mode == ViewMode::Cast {
        editor.cast_clock += time.delta_secs();
        return;
    }

    update_hotkeys(&keys, &mut editor);

    if buttons.just_pressed(MouseButton::Left) {
        begin_action(&mut editor);
    }
    if buttons.pressed(MouseButton::Left) {
        continue_action(&mut editor);
    }
    if buttons.just_released(MouseButton::Left) {
        finish_action(&mut editor);
        editor.spell = compile_spell(&editor.strokes, &editor.components);
    }
}

fn pointer_over_sidebar(window: &Window, cursor: Vec2) -> bool {
    cursor.x <= 330.0 || cursor.x >= window.width() - 370.0
}

pub fn handle_ui_buttons(
    mut interaction_query: Query<(&Interaction, &UiAction), (Changed<Interaction>, With<Button>)>,
    mut editor: ResMut<RuneEditor>,
) {
    for (interaction, action) in &mut interaction_query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match *action {
            UiAction::Tool(tool) => editor.tool = tool,
            UiAction::SelectComponent(index) => {
                if index < editor.components.len() {
                    editor.selected_component = index;
                    editor.tool = EditorTool::RuneStamp;
                }
            }
            UiAction::Cast => {
                editor.spell = compile_spell(&editor.strokes, &editor.components);
                editor.mode = ViewMode::Cast;
                editor.cast_clock = 0.0;
            }
            UiAction::Edit => {
                editor.mode = ViewMode::Edit;
                editor.cast_clock = 0.0;
            }
            UiAction::Clear => {
                editor.strokes.clear();
                editor.current_stroke = None;
                editor.spell = compile_spell(&editor.strokes, &editor.components);
            }
            UiAction::Undo => {
                editor.strokes.pop();
                editor.spell = compile_spell(&editor.strokes, &editor.components);
            }
            UiAction::ToggleGrid => editor.show_grid = !editor.show_grid,
            UiAction::ToggleGuides => editor.show_guides = !editor.show_guides,
            UiAction::ToggleSnap => editor.snap = !editor.snap,
            UiAction::GridDown => editor.grid_size = (editor.grid_size - 4.0).max(12.0),
            UiAction::GridUp => editor.grid_size = (editor.grid_size + 4.0).min(128.0),
            UiAction::BrushDown => editor.brush_size = (editor.brush_size - 1.0).max(1.0),
            UiAction::BrushUp => editor.brush_size = (editor.brush_size + 1.0).min(32.0),
            UiAction::StampDown => editor.stamp_size = (editor.stamp_size - 8.0).max(28.0),
            UiAction::StampUp => editor.stamp_size = (editor.stamp_size + 8.0).min(300.0),
            UiAction::EraserDown => editor.eraser_size = (editor.eraser_size - 4.0).max(8.0),
            UiAction::EraserUp => editor.eraser_size = (editor.eraser_size + 4.0).min(120.0),
            UiAction::PlaceOuterRing => {
                editor.strokes.push(circle_stroke(Vec2::ZERO, 280.0));
                editor.spell = compile_spell(&editor.strokes, &editor.components);
            }
            UiAction::PlaceInnerRing => {
                editor.strokes.push(circle_stroke(Vec2::ZERO, 112.0));
                editor.spell = compile_spell(&editor.strokes, &editor.components);
            }
            UiAction::CenterStamp => {
                let component = editor.components[editor.selected_component].clone();
                let stamp_size = editor.stamp_size;
                editor
                    .strokes
                    .push(stamp_stroke(&component, Vec2::ZERO, stamp_size));
                editor.spell = compile_spell(&editor.strokes, &editor.components);
            }
            UiAction::Compile => {
                editor.spell = compile_spell(&editor.strokes, &editor.components);
            }
            UiAction::ExportSpell => export_spell(&mut editor),
            UiAction::ImportSpell => import_spell(&mut editor),
            UiAction::CastView(view) => editor.cast_view = view,
            UiAction::GenerateStable => generate_random_spell(&mut editor, false),
            UiAction::GenerateUnstable => generate_random_spell(&mut editor, true),
        }
    }
}

pub fn update_ui_button_styles(
    editor: Res<RuneEditor>,
    mut buttons: Query<(&UiAction, &Interaction, &mut BackgroundColor), With<Button>>,
) {
    if !editor.is_changed() {
        return;
    }
    for (action, interaction, mut background) in &mut buttons {
        let selected = match *action {
            UiAction::Tool(tool) => editor.tool == tool,
            UiAction::SelectComponent(index) => editor.selected_component == index,
            UiAction::ToggleGrid => editor.show_grid,
            UiAction::ToggleGuides => editor.show_guides,
            UiAction::ToggleSnap => editor.snap,
            UiAction::Cast => editor.mode == ViewMode::Cast,
            UiAction::Edit => editor.mode == ViewMode::Edit,
            UiAction::CastView(view) => editor.cast_view == view,
            UiAction::ExportSpell | UiAction::ImportSpell => false,
            _ => false,
        };
        let color = if selected {
            Color::srgb(0.22, 0.34, 0.2)
        } else if *interaction == Interaction::Hovered {
            Color::srgb(0.18, 0.2, 0.21)
        } else {
            Color::srgb(0.12, 0.135, 0.145)
        };
        *background = BackgroundColor(color);
    }
}

pub fn scroll_ui_panels(
    mut mouse_wheel_events: MessageReader<MouseWheel>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut left: Query<&mut ScrollPosition, With<LeftScrollPanel>>,
    mut right: Query<&mut ScrollPosition, (With<RightScrollPanel>, Without<LeftScrollPanel>)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let mut delta = 0.0;
    for event in mouse_wheel_events.read() {
        let amount = match event.unit {
            MouseScrollUnit::Line => event.y * 36.0,
            MouseScrollUnit::Pixel => event.y,
        };
        delta += amount;
    }
    if delta == 0.0 {
        return;
    }
    if cursor.x <= 330.0 {
        for mut scroll in &mut left {
            scroll.y = (scroll.y - delta).max(0.0);
        }
    } else if cursor.x >= window.width() - 370.0 {
        for mut scroll in &mut right {
            scroll.y = (scroll.y - delta).max(0.0);
        }
    }
}

fn update_hotkeys(keys: &ButtonInput<KeyCode>, editor: &mut RuneEditor) {
    if keys.just_pressed(KeyCode::KeyD) {
        editor.tool = EditorTool::Ink;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        editor.tool = EditorTool::Circle;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        editor.tool = EditorTool::RuneStamp;
    }
    if keys.just_pressed(KeyCode::KeyE) {
        editor.tool = EditorTool::Eraser;
    }
    if keys.just_pressed(KeyCode::KeyS) {
        editor.tool = EditorTool::Select;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        editor.show_grid = !editor.show_grid;
    }
    if keys.just_pressed(KeyCode::KeyH) {
        editor.snap = !editor.snap;
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        editor.brush_size = (editor.brush_size - 1.0).max(1.0);
        editor.stamp_size = (editor.stamp_size - 8.0).max(28.0);
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        editor.brush_size = (editor.brush_size + 1.0).min(32.0);
        editor.stamp_size = (editor.stamp_size + 8.0).min(260.0);
    }

    let digit = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];
    for (index, key) in digit.iter().enumerate() {
        if keys.just_pressed(*key) && index < editor.components.len() {
            editor.selected_component = index;
            editor.tool = EditorTool::RuneStamp;
        }
    }
}

fn begin_action(editor: &mut RuneEditor) {
    match editor.tool {
        EditorTool::Ink => {
            editor.current_stroke = Some(Stroke {
                points: vec![editor.cursor_world],
                color: Color::srgb(0.82, 1.0, 0.62),
                width: editor.brush_size,
                stamped_component: None,
            });
        }
        EditorTool::Circle => {
            let radius = editor.stamp_size.max(80.0);
            editor
                .strokes
                .push(circle_stroke(editor.cursor_world, radius));
        }
        EditorTool::RuneStamp => {
            let component = &editor.components[editor.selected_component];
            editor.strokes.push(stamp_stroke(
                component,
                editor.cursor_world,
                editor.stamp_size,
            ));
        }
        EditorTool::Eraser => erase_at(editor),
        EditorTool::Select => {}
    }
}

fn continue_action(editor: &mut RuneEditor) {
    match editor.tool {
        EditorTool::Ink => {
            let cursor = editor.cursor_world;
            if let Some(stroke) = &mut editor.current_stroke {
                if stroke
                    .points
                    .last()
                    .is_none_or(|p| p.distance(cursor) > 2.0)
                {
                    stroke.points.push(cursor);
                }
            }
        }
        EditorTool::Eraser => erase_at(editor),
        _ => {}
    }
}

fn finish_action(editor: &mut RuneEditor) {
    if let Some(stroke) = editor.current_stroke.take() {
        if stroke.points.len() > 1 {
            editor.strokes.push(stroke);
        }
    }
}

fn erase_at(editor: &mut RuneEditor) {
    let cursor = editor.cursor_world;
    let radius = editor.eraser_size;
    let mut next = Vec::new();
    for stroke in editor.strokes.drain(..) {
        let mut segment = Vec::new();
        for point in stroke.points {
            if point.distance(cursor) <= radius {
                if segment.len() > 1 {
                    next.push(Stroke {
                        points: std::mem::take(&mut segment),
                        color: stroke.color,
                        width: stroke.width,
                        stamped_component: stroke.stamped_component,
                    });
                }
            } else {
                segment.push(point);
            }
        }
        if segment.len() > 1 {
            next.push(Stroke {
                points: segment,
                color: stroke.color,
                width: stroke.width,
                stamped_component: stroke.stamped_component,
            });
        }
    }
    editor.strokes = next;
}

fn export_spell(editor: &mut RuneEditor) {
    let payload = serialize_spell(editor);
    match persist_export_payload(&payload) {
        Ok(message) => editor.io_status = message,
        Err(message) => editor.io_status = message,
    }
}

fn import_spell(editor: &mut RuneEditor) {
    match load_import_payload() {
        Ok(payload) => match deserialize_spell(&payload, &editor.components) {
            Ok(strokes) => {
                editor.strokes = strokes;
                editor.current_stroke = None;
                editor.spell = compile_spell(&editor.strokes, &editor.components);
                editor.mode = ViewMode::Edit;
                editor.cast_clock = 0.0;
                editor.io_status = format!("Imported {} strokes", editor.strokes.len());
            }
            Err(message) => editor.io_status = message,
        },
        Err(message) => editor.io_status = message,
    }
}

fn serialize_spell(editor: &RuneEditor) -> String {
    let mut payload = format!("RUNEWITCH:1\nstrokes|{}\n", editor.strokes.len());
    for stroke in &editor.strokes {
        let color = stroke.color.to_srgba();
        let component = stroke.stamped_component.unwrap_or("-");
        let points = stroke
            .points
            .iter()
            .map(|point| format!("{:.3},{:.3}", point.x, point.y))
            .collect::<Vec<_>>()
            .join(";");
        payload.push_str(&format!(
            "stroke|{}|{:.3}|{:.4}|{:.4}|{:.4}|{:.4}|{}\n",
            component, stroke.width, color.red, color.green, color.blue, color.alpha, points
        ));
    }
    payload
}

fn deserialize_spell(payload: &str, components: &[RuneComponent]) -> Result<Vec<Stroke>, String> {
    let mut lines = payload.lines();
    if lines.next() != Some("RUNEWITCH:1") {
        return Err("Import failed: not a Runewitch spell payload".to_string());
    }
    let mut strokes = Vec::new();
    for line in lines {
        if line.starts_with("strokes|") || line.trim().is_empty() {
            continue;
        }
        let parts = line.split('|').collect::<Vec<_>>();
        if parts.len() != 8 || parts[0] != "stroke" {
            return Err("Import failed: malformed stroke record".to_string());
        }
        let component_id = (parts[1] != "-").then_some(parts[1]);
        let width = parts[2]
            .parse::<f32>()
            .map_err(|_| "Import failed: invalid stroke width".to_string())?;
        let r = parts[3]
            .parse::<f32>()
            .map_err(|_| "Import failed: invalid color".to_string())?;
        let g = parts[4]
            .parse::<f32>()
            .map_err(|_| "Import failed: invalid color".to_string())?;
        let b = parts[5]
            .parse::<f32>()
            .map_err(|_| "Import failed: invalid color".to_string())?;
        let a = parts[6]
            .parse::<f32>()
            .map_err(|_| "Import failed: invalid color".to_string())?;
        let stamped_component = component_id.and_then(|id| {
            components
                .iter()
                .find(|component| component.id == id)
                .map(|component| component.id)
        });
        let mut points = Vec::new();
        for encoded in parts[7].split(';') {
            let Some((x, y)) = encoded.split_once(',') else {
                return Err("Import failed: malformed point".to_string());
            };
            let x = x
                .parse::<f32>()
                .map_err(|_| "Import failed: invalid point".to_string())?;
            let y = y
                .parse::<f32>()
                .map_err(|_| "Import failed: invalid point".to_string())?;
            points.push(Vec2::new(x, y));
        }
        if points.len() > 1 {
            strokes.push(Stroke {
                points,
                color: Color::srgba(r, g, b, a),
                width,
                stamped_component,
            });
        }
    }
    Ok(strokes)
}

#[cfg(target_arch = "wasm32")]
fn persist_export_payload(payload: &str) -> Result<String, String> {
    let Some(window) = web_sys::window() else {
        return Err("Export failed: browser window unavailable".to_string());
    };
    let storage = window
        .local_storage()
        .ok()
        .flatten()
        .ok_or_else(|| "Export failed: local storage unavailable".to_string())?;
    storage
        .set_item("runewitch.spell.export", payload)
        .map_err(|_| "Export failed: local storage rejected the spell".to_string())?;
    let hex = hex_encode(payload);
    if window
        .location()
        .set_hash(&format!("spellhex={hex}"))
        .is_err()
    {
        return Ok("Exported to browser storage; URL hash could not be updated".to_string());
    }
    Ok("Exported spell to browser storage and URL hash".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn persist_export_payload(_payload: &str) -> Result<String, String> {
    Err("Export is available in the browser build".to_string())
}

#[cfg(target_arch = "wasm32")]
fn load_import_payload() -> Result<String, String> {
    let Some(window) = web_sys::window() else {
        return Err("Import failed: browser window unavailable".to_string());
    };
    let hash = window.location().hash().unwrap_or_default();
    if let Some(hex) = hash.strip_prefix("#spellhex=") {
        return hex_decode(hex).ok_or_else(|| "Import failed: URL hash is damaged".to_string());
    }
    let storage = window
        .local_storage()
        .ok()
        .flatten()
        .ok_or_else(|| "Import failed: local storage unavailable".to_string())?;
    storage
        .get_item("runewitch.spell.export")
        .ok()
        .flatten()
        .ok_or_else(|| "Import failed: no exported spell found".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn load_import_payload() -> Result<String, String> {
    Err("Import is available in the browser build".to_string())
}

#[cfg(target_arch = "wasm32")]
fn hex_encode(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(input.len() * 2);
    for byte in input.as_bytes() {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(target_arch = "wasm32")]
fn hex_decode(input: &str) -> Option<String> {
    if input.len() % 2 != 0 {
        return None;
    }
    let mut bytes = Vec::with_capacity(input.len() / 2);
    let mut chars = input.as_bytes().chunks_exact(2);
    for pair in &mut chars {
        let high = hex_nibble(pair[0])?;
        let low = hex_nibble(pair[1])?;
        bytes.push((high << 4) | low);
    }
    String::from_utf8(bytes).ok()
}

#[cfg(target_arch = "wasm32")]
fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn generate_random_spell(editor: &mut RuneEditor, unstable: bool) {
    editor.random_seed =
        editor.random_seed.wrapping_add(0x9E37_79B9).rotate_left(7) ^ editor.strokes.len() as u32;
    editor.strokes.clear();
    editor.current_stroke = None;

    let ring_radius = if unstable {
        random_range(editor, 250.0, 340.0)
    } else {
        random_range(editor, 230.0, 292.0)
    };
    editor.strokes.push(circle_stroke(Vec2::ZERO, ring_radius));
    if random_bool(editor, if unstable { 0.72 } else { 0.44 }) {
        let inner_radius = ring_radius * random_range(editor, 0.38, 0.58);
        editor.strokes.push(circle_stroke(Vec2::ZERO, inner_radius));
    }

    let core_indices = editor
        .components
        .iter()
        .enumerate()
        .filter_map(|(index, component)| (component.role == ComponentRole::Core).then_some(index))
        .collect::<Vec<_>>();
    let Some(core_index) = random_index(editor, &core_indices) else {
        return;
    };
    let core_component = editor.components[core_index].clone();
    editor.selected_component = core_index;
    let core_size = random_range(editor, 104.0, 132.0);
    editor
        .strokes
        .push(stamp_stroke(&core_component, Vec2::ZERO, core_size));

    let modifier_indices = editor
        .components
        .iter()
        .enumerate()
        .filter_map(|(index, component)| {
            let accepted = if unstable {
                component.role != ComponentRole::Core
            } else {
                component.role == ComponentRole::Modifier
                    && !matches!(
                        component.behavior.label(),
                        "chance" | "invert" | "split" | "shatter"
                    )
            };
            accepted.then_some(index)
        })
        .collect::<Vec<_>>();

    let count = if unstable {
        6 + (random_u32(editor) % 6) as usize
    } else {
        3 + (random_u32(editor) % 4) as usize
    };
    for slot in 0..count.max(2) {
        let Some(index) = random_index(editor, &modifier_indices) else {
            break;
        };
        let component = editor.components[index].clone();
        let angle = if unstable {
            random_range(editor, 0.0, std::f32::consts::TAU)
        } else {
            aligned_angle(&component) + random_range(editor, -0.34, 0.34) + slot as f32 * 0.03
        };
        let radius = if unstable && slot % 4 == 3 {
            ring_radius * random_range(editor, 1.04, 1.26)
        } else if unstable {
            ring_radius * random_range(editor, 0.36, 1.02)
        } else {
            ring_radius * random_range(editor, 0.52, 0.9)
        };
        let center = Vec2::new(angle.cos(), angle.sin()) * radius;
        let size = if unstable {
            random_range(editor, 58.0, 126.0)
        } else {
            random_range(editor, 70.0, 104.0)
        };
        editor.strokes.push(stamp_stroke(&component, center, size));
    }

    if unstable {
        let outside = Vec2::from_angle(random_range(editor, 0.0, std::f32::consts::TAU))
            * ring_radius
            * random_range(editor, 1.12, 1.36);
        if let Some(trigger_index) = editor
            .components
            .iter()
            .position(|component| component.role == ComponentRole::Trigger)
        {
            let trigger = editor.components[trigger_index].clone();
            let trigger_size = random_range(editor, 82.0, 118.0);
            editor
                .strokes
                .push(stamp_stroke(&trigger, outside, trigger_size));
        }
    }

    editor.spell = compile_spell(&editor.strokes, &editor.components);
    editor.mode = ViewMode::Edit;
    editor.cast_clock = 0.0;
}

fn aligned_angle(component: &RuneComponent) -> f32 {
    match component.element.label() {
        "air" => 0.0,
        "fire" => -std::f32::consts::FRAC_PI_2,
        "water" => std::f32::consts::PI,
        "earth" => std::f32::consts::FRAC_PI_2,
        "light" => std::f32::consts::FRAC_PI_4,
        _ => -std::f32::consts::FRAC_PI_4,
    }
}

fn random_index(editor: &mut RuneEditor, values: &[usize]) -> Option<usize> {
    if values.is_empty() {
        return None;
    }
    let index = (random_u32(editor) as usize) % values.len();
    Some(values[index])
}

fn random_bool(editor: &mut RuneEditor, probability: f32) -> bool {
    random_f32(editor) < probability
}

fn random_range(editor: &mut RuneEditor, min: f32, max: f32) -> f32 {
    min + (max - min) * random_f32(editor)
}

fn random_f32(editor: &mut RuneEditor) -> f32 {
    random_u32(editor) as f32 / u32::MAX as f32
}

fn random_u32(editor: &mut RuneEditor) -> u32 {
    let mut x = editor.random_seed;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    editor.random_seed = x;
    x
}

fn circle_stroke(center: Vec2, radius: f32) -> Stroke {
    let mut points = Vec::with_capacity(145);
    for i in 0..=144 {
        let angle = i as f32 / 144.0 * std::f32::consts::TAU;
        points.push(center + Vec2::new(angle.cos(), angle.sin()) * radius);
    }
    Stroke {
        points,
        color: Color::srgb(0.82, 1.0, 0.62),
        width: 3.0,
        stamped_component: None,
    }
}

fn stamp_stroke(component: &RuneComponent, center: Vec2, size: f32) -> Stroke {
    let (min, max) = component.template.iter().fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(min, max), p| (min.min(*p), max.max(*p)),
    );
    let source_center = (min + max) * 0.5;
    let scale = size / (max.x - min.x).max(max.y - min.y).max(1.0);
    let points = component
        .template
        .iter()
        .map(|p| center + (*p - source_center) * scale)
        .collect();
    Stroke {
        points,
        color: component.element.color(),
        width: 4.0,
        stamped_component: Some(component.id),
    }
}

pub fn draw_editor(mut gizmos: Gizmos, editor: Res<RuneEditor>) {
    if editor.mode != ViewMode::Edit {
        return;
    }
    if editor.show_grid {
        draw_grid(&mut gizmos, &editor);
    }
    draw_canvas_guides(&mut gizmos, &editor);
    for stroke in &editor.strokes {
        draw_stroke(&mut gizmos, stroke);
    }
    if let Some(stroke) = &editor.current_stroke {
        draw_stroke(&mut gizmos, stroke);
    }
    draw_tool_preview(&mut gizmos, &editor);
}

fn draw_grid(gizmos: &mut Gizmos, editor: &RuneEditor) {
    let extent = 1600.0;
    let mut x = -extent;
    while x <= extent {
        gizmos.line_2d(
            Vec2::new(x, -extent),
            Vec2::new(x, extent),
            Color::srgba(1.0, 1.0, 1.0, 0.07),
        );
        x += editor.grid_size;
    }
    let mut y = -extent;
    while y <= extent {
        gizmos.line_2d(
            Vec2::new(-extent, y),
            Vec2::new(extent, y),
            Color::srgba(1.0, 1.0, 1.0, 0.07),
        );
        y += editor.grid_size;
    }
}

fn draw_canvas_guides(gizmos: &mut Gizmos, editor: &RuneEditor) {
    if !editor.show_guides {
        return;
    }
    let guide = Color::srgba(0.82, 1.0, 0.62, 0.32);
    gizmos.line_2d(Vec2::new(-1600.0, 0.0), Vec2::new(1600.0, 0.0), guide);
    gizmos.line_2d(Vec2::new(0.0, -1600.0), Vec2::new(0.0, 1600.0), guide);
    draw_circle_2d(gizmos, Vec2::ZERO, editor.stamp_size.max(80.0), guide);
}

fn draw_tool_preview(gizmos: &mut Gizmos, editor: &RuneEditor) {
    match editor.tool {
        EditorTool::Circle => draw_circle_2d(
            gizmos,
            editor.cursor_world,
            editor.stamp_size.max(80.0),
            Color::srgba(0.82, 1.0, 0.62, 0.55),
        ),
        EditorTool::RuneStamp => {
            let component = &editor.components[editor.selected_component];
            let preview = stamp_stroke(component, editor.cursor_world, editor.stamp_size);
            for pair in preview.points.windows(2) {
                gizmos.line_2d(pair[0], pair[1], Color::srgba(0.8, 1.0, 0.8, 0.5));
            }
        }
        EditorTool::Eraser => draw_circle_2d(
            gizmos,
            editor.cursor_world,
            editor.eraser_size,
            Color::srgba(1.0, 0.2, 0.32, 0.8),
        ),
        _ => {}
    }
}

fn draw_stroke(gizmos: &mut Gizmos, stroke: &Stroke) {
    for pair in stroke.points.windows(2) {
        gizmos.line_2d(pair[0], pair[1], stroke.color);
    }
}

fn draw_circle_2d(gizmos: &mut Gizmos, center: Vec2, radius: f32, color: Color) {
    let mut last = center + Vec2::X * radius;
    for i in 1..=96 {
        let angle = i as f32 / 96.0 * std::f32::consts::TAU;
        let next = center + Vec2::new(angle.cos(), angle.sin()) * radius;
        gizmos.line_2d(last, next, color);
        last = next;
    }
}

pub fn update_hud(
    editor: Res<RuneEditor>,
    mut hud: Query<&mut Text, (With<HudText>, Without<InspectorText>)>,
    mut inspector: Query<&mut Text, (With<InspectorText>, Without<HudText>)>,
) {
    if !editor.is_changed() {
        return;
    }
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    let component = &editor.components[editor.selected_component];
    let spell = &editor.spell;
    let mode = match editor.mode {
        ViewMode::Edit => "EDIT",
        ViewMode::Cast => "CAST",
    };
    let tool = match editor.tool {
        EditorTool::Ink => "Ink",
        EditorTool::Circle => "Circle",
        EditorTool::RuneStamp => "Rune Stamp",
        EditorTool::Eraser => "Eraser",
        EditorTool::Select => "Select",
    };
    let tags = spell.manifestation.tags.join(", ");
    text.0 = format!(
        "{mode}  |  Tool: {tool}  |  Component: {} ({})\nSpell: {}  |  active={}  |  element={}{}  |  power {:.2}  stability {:.2}\nTags: {tags}\nIO: {}",
        component.name,
        component.meaning,
        spell.manifestation.name,
        spell.active,
        spell.manifestation.primary.label(),
        spell
            .manifestation
            .secondary
            .map(|e| format!(" + {}", e.label()))
            .unwrap_or_default(),
        spell.manifestation.power,
        spell.manifestation.stability,
        editor.io_status,
    );
    if let Ok(mut inspector) = inspector.single_mut() {
        let core = spell
            .core
            .as_ref()
            .map(|core| core.component.name.to_string())
            .unwrap_or_else(|| "none".to_string());
        let runes = spell
            .runes
            .iter()
            .take(12)
            .map(|rune| {
                format!(
                    "{} / {:.0}% / ({:.0},{:.0})",
                    rune.component.name,
                    rune.score * 100.0,
                    rune.center.x - spell.ring_center.x,
                    rune.center.y - spell.ring_center.y
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        inspector.0 = format!(
            "Mode: {mode}\nTool: {tool}\nSelected: {}\nBrush {:.0}  Stamp {:.0}  Eraser {:.0}\nGrid: {}  Guides: {}  Snap: {}\n\nSpell: {}\nCore: {core}\nRing center: {:.0},{:.0}\nRing radius: {:.0}\nPrimary: {}{}\nPower {:.2}  Stability {:.2}\nAnomaly: {}\nTags: {tags}\n\nRecognized:\n{}",
            component.name,
            editor.brush_size,
            editor.stamp_size,
            editor.eraser_size,
            if editor.show_grid { "on" } else { "off" },
            if editor.show_guides { "on" } else { "off" },
            if editor.snap { "on" } else { "off" },
            spell.manifestation.name,
            spell.ring_center.x,
            spell.ring_center.y,
            spell.ring_radius,
            spell.manifestation.primary.label(),
            spell
                .manifestation
                .secondary
                .map(|e| format!(" + {}", e.label()))
                .unwrap_or_default(),
            spell.manifestation.power,
            spell.manifestation.stability,
            spell
                .manifestation
                .anomaly
                .map(|a| format!("{} {:.2}", a.kind.label(), a.intensity))
                .unwrap_or_else(|| "none".to_string()),
            if runes.is_empty() {
                "none".to_string()
            } else {
                runes
            },
        );
    }
}
