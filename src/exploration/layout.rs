//! Exploration-mode UI layout.
//!
//! The final image the player sees is composited by the layer-1 `Camera2d` (see `main.rs`) out of
//! several absolutely-positioned `bevy_ui` nodes:
//!
//! ```text
//! LayoutRoot            full window, black background        -> letterbox bars
//! |- Background         the 2636x1362 map painting
//! |- Content            the 3D world render target (main content, must stay fully visible)
//! |- Overlay            same-size "foreground" painting drawn on top of the player (future asset)
//! |- Handle::Left/Right/Top/Bottom   clickable edge handles that overlap the content by half a tile
//! ```
//!
//! Everything is derived from a handful of named constants plus the tile geometry in
//! [`crate::map::tile`]; the only hand-tuned numbers are the two fields of [`LayoutCalibration`],
//! which can be dialed in live with the debug overlay (F1).

use bevy::{camera::visibility::RenderLayers, prelude::*, window::PrimaryWindow};

use crate::map;
use crate::map::tile;

/// UI nodes must carry this so the layer-1 `Camera2d` compositor draws them.
const UI_RENDER_LAYER: RenderLayers = RenderLayers::layer(1);
/// Native pixel resolution of every background screenshot.
pub const BG_NATIVE: Vec2 = Vec2::new(2636.0, 1362.0);
/// Pitch of the 3D world camera
pub const CAMERA_PITCH_RAD: f32 = 30.0 * std::f32::consts::PI / 180.0;

/// World point the camera must look at, given the player's chunk centre, to frame the tile grid.
/// The staggered grid's true centre sits half a tile inside the chunk's nominal centre.
pub fn camera_focus(chunk_center: Vec3) -> Vec3 {
    let chunk_local_center = Vec2::new(
        map::chunk::SIZE_X as f32 * tile::DIAGONAL_WIDTH * 0.5,
        map::chunk::SIZE_Z as f32 * tile::DIAGONAL_DEPTH * 0.5,
    );
    let offset = map::chunk::world_center() - chunk_local_center;
    chunk_center + Vec3::new(offset.x, 0.0, offset.y)
}

pub fn vertical_foreshorten() -> f32 {
    CAMERA_PITCH_RAD.sin()
}

pub fn world_view_size() -> Vec2 {
    let grid = map::chunk::world_size();
    Vec2::new(grid.x, grid.y * vertical_foreshorten())
}

/// Aspect ratio (width / height) shared by the ortho camera, the render target and the content.
pub fn content_aspect() -> f32 {
    let chunk_size = map::chunk::world_size();
    let world_view_size = Vec2::new(chunk_size.x, chunk_size.y * vertical_foreshorten());
    world_view_size.x / world_view_size.y
}

/// Resolution of the render-to-texture image, matching [`content_aspect`] so tiles are not squished.
/// Height tracks the background's native height (a supersampling choice, not a layout value); the
/// width is derived from the aspect ratio.
pub fn render_target_size() -> UVec2 {
    let height = BG_NATIVE.y.round() as u32;
    let width = (height as f32 * content_aspect()).round() as u32;
    UVec2::new(width, height)
}

// ============================================================================================
// Calibration (the only hand-tuned numbers)
// ============================================================================================

/// Width, in native background pixels, of one tile column (`SPACING_X` in world space).
pub const DEFAULT_NATIVE_PX_PER_TILE: f32 = 120.0;
/// Vertical position of the play field's top edge, as a fraction of the background height.
pub const DEFAULT_CONTENT_TOP_FRAC: f32 = 0.0;

#[derive(Resource, Clone, Copy, Debug)]
pub struct LayoutCalibration {
    /// Width, in native background pixels, of a single tile column.
    pub native_px_per_tile: f32,
    /// Top edge of the play field, as a fraction of the background height.
    pub content_top_frac: f32,
}

impl Default for LayoutCalibration {
    fn default() -> Self {
        Self {
            native_px_per_tile: DEFAULT_NATIVE_PX_PER_TILE,
            content_top_frac: DEFAULT_CONTENT_TOP_FRAC,
        }
    }
}

// ============================================================================================
// Handle & z-order styling
// ============================================================================================

/// Handle opacity when idle (fully transparent) and when hovered.
pub const HANDLE_IDLE_ALPHA: f32 = 0.0;
pub const HANDLE_HOVER_ALPHA: f32 = 0.35;

const Z_BACKGROUND: ZIndex = ZIndex(0);
const Z_CONTENT: ZIndex = ZIndex(1);
const Z_OVERLAY: ZIndex = ZIndex(2);
const Z_HANDLES: ZIndex = ZIndex(3);
const Z_DEBUG_TEXT: ZIndex = ZIndex(4);

const DEBUG_OUTLINE_PX: f32 = 2.0;

// ============================================================================================
// Components & resources
// ============================================================================================

/// Root node of the exploration UI; despawned (recursively) on state exit.
#[derive(Component)]
pub struct LayoutRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// Tags every node whose rectangle is driven by [`update_layout`].
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayoutElement {
    Background,
    Content,
    Overlay,
    Handle(Side),
}

#[derive(Component)]
pub struct DebugText;

/// Handles produced during loading and consumed when the exploration UI is spawned.
#[derive(Resource, Clone)]
pub struct ExplorationAssets {
    /// The transparent image the 3D world camera renders into.
    pub world_render: Handle<Image>,
    /// The full-bleed map painting behind the world.
    pub background: Handle<Image>,
    /// The "foreground" painting drawn on top of the player. Same size as `background`;
    /// `None` until the asset exists.
    pub overlay: Option<Handle<Image>>,
}

/// Runtime toggle for the debug overlay.
#[derive(Resource, Default)]
pub struct ShowDebug(pub bool);

/// Last computed layout, published for the debug overlay.
#[derive(Resource, Clone, Copy, Default)]
pub struct LayoutComputed {
    pub window: Vec2,
    pub scale: f32,
    pub bg_pos: Vec2,
    pub bg_size: Vec2,
    pub content_pos: Vec2,
    pub content_size: Vec2,
    /// (horizontal, vertical) half-tile size in window pixels.
    pub half_tile: Vec2,
}

// ============================================================================================
// Pure layout maths
// ============================================================================================

pub struct Layout {
    pub scale: f32,
    pub bg_pos: Vec2,
    pub bg_size: Vec2,
    pub content_pos: Vec2,
    pub content_size: Vec2,
    /// (horizontal, vertical) half-tile size in window pixels.
    pub half_tile: Vec2,
}

/// Solve the whole layout for the current window.
///
/// `scale = min(fill-height, clamp-so-content-fits-width)` guarantees the content is always fully
/// visible; the background is then centered on both axes (wide window -> side bars, narrow window
/// -> top/bottom bars).
pub fn compute_layout(window: Vec2, calib: &LayoutCalibration) -> Layout {
    // Content size expressed in native background pixels.
    let content_w_native = map::chunk::SIZE_X as f32 * calib.native_px_per_tile;
    let content_h_native = content_w_native / content_aspect();

    // Fill the window height, but never let the content overflow the window width.
    let scale = (window.y / BG_NATIVE.y).min(window.x / content_w_native);

    let bg_size = BG_NATIVE * scale;
    let bg_pos = (window - bg_size) * 0.5; // centered both axes

    // Content sits horizontally centered inside the background; vertical from calibration.
    let content_x_frac = (1.0 - content_w_native / BG_NATIVE.x) * 0.5;
    let content_pos = bg_pos
        + Vec2::new(
            content_x_frac * bg_size.x,
            calib.content_top_frac * bg_size.y,
        );
    let content_size = Vec2::new(content_w_native, content_h_native) * scale;

    // Half a tile in window pixels. Horizontally the content spans `content_columns` diamond widths;
    // vertically it spans `content_rows` staggered rows, each already half a diamond tall.
    let half_tile = Vec2::new(
        content_size.x / (2.0 * map::chunk::SIZE_X as f32),
        content_size.y / (map::chunk::SIZE_Z as f32 / 2.0),
    );

    Layout {
        scale,
        bg_pos,
        bg_size,
        content_pos,
        content_size,
        half_tile,
    }
}

fn handle_rect(side: Side, l: &Layout, window: Vec2) -> (Vec2, Vec2) {
    let content_left = l.content_pos.x;
    let content_right = l.content_pos.x + l.content_size.x;
    let content_top = l.content_pos.y;
    let content_bottom = l.content_pos.y + l.content_size.y;
    let (htx, htz) = (l.half_tile.x, l.half_tile.y);

    let inner_left = content_left + htx;
    let inner_right = content_right - htx;
    let inner_top = content_top + htz;
    let inner_bottom = content_bottom - htz;

    match side {
        Side::Left => (Vec2::ZERO, Vec2::new(inner_left.max(0.0), window.y)),
        Side::Right => (
            Vec2::new(inner_right, 0.0),
            Vec2::new((window.x - inner_right).max(0.0), window.y),
        ),
        Side::Top => (
            Vec2::new(inner_left, 0.0),
            Vec2::new((inner_right - inner_left).max(0.0), inner_top.max(0.0)),
        ),
        Side::Bottom => (
            Vec2::new(inner_left, inner_bottom),
            Vec2::new(
                (inner_right - inner_left).max(0.0),
                (window.y - inner_bottom).max(0.0),
            ),
        ),
    }
}

fn abs_node(pos: Vec2, size: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(pos.x),
        top: Val::Px(pos.y),
        width: Val::Px(size.x),
        height: Val::Px(size.y),
        ..default()
    }
}

fn debug_outline() -> Outline {
    Outline {
        width: Val::Px(DEBUG_OUTLINE_PX),
        offset: Val::ZERO,
        color: Color::NONE,
    }
}

pub fn spawn_exploration_ui(
    mut commands: Commands,
    assets: Res<ExplorationAssets>,
    window: Single<&Window, With<PrimaryWindow>>,
    calib: Res<LayoutCalibration>,
) {
    let win = Vec2::new(window.width(), window.height());
    let l = compute_layout(win, &calib);

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::BLACK),
            UI_RENDER_LAYER,
            LayoutRoot,
        ))
        .with_children(|root| {
            // Background screenshot
            root.spawn((
                ImageNode::new(assets.background.clone()),
                abs_node(l.bg_pos, l.bg_size),
                Z_BACKGROUND,
                debug_outline(),
                UI_RENDER_LAYER,
                LayoutElement::Background,
            ));

            // Main content: the 3D world render target.
            root.spawn((
                ImageNode::new(assets.world_render.clone()),
                abs_node(l.content_pos, l.content_size),
                Z_CONTENT,
                debug_outline(),
                UI_RENDER_LAYER,
                LayoutElement::Content,
            ));

            // Foreground overlay (same rect as the background). Hidden until its asset exists.
            let has_overlay = assets.overlay.is_some();
            let overlay_handle = assets
                .overlay
                .clone()
                .unwrap_or_else(|| assets.background.clone());
            root.spawn((
                ImageNode::new(overlay_handle),
                abs_node(l.bg_pos, l.bg_size),
                Z_OVERLAY,
                if has_overlay {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                debug_outline(),
                UI_RENDER_LAYER,
                LayoutElement::Overlay,
            ));

            // Edge handles.
            for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
                let (pos, size) = handle_rect(side, &l, win);
                root.spawn((
                    abs_node(pos, size),
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, HANDLE_IDLE_ALPHA)),
                    Button, // pulls in Interaction + FocusPolicy::Block
                    Z_HANDLES,
                    debug_outline(),
                    UI_RENDER_LAYER,
                    LayoutElement::Handle(side),
                ));
            }

            // Debug read-out (toggled with F1).
            root.spawn((
                Text(String::new()),
                TextColor(Color::WHITE),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(8.0),
                    left: Val::Px(8.0),
                    ..default()
                },
                Z_DEBUG_TEXT,
                Visibility::Hidden,
                UI_RENDER_LAYER,
                DebugText,
            ));
        });
}

pub fn despawn_exploration_ui(mut commands: Commands, q_root: Query<Entity, With<LayoutRoot>>) {
    for entity in &q_root {
        commands.entity(entity).despawn();
    }
}

pub fn update_layout(
    window: Single<&Window, With<PrimaryWindow>>,
    calib: Res<LayoutCalibration>,
    mut computed: ResMut<LayoutComputed>,
    mut q: Query<(&LayoutElement, &mut Node)>,
) {
    let win = Vec2::new(window.width(), window.height());
    let l = compute_layout(win, &calib);

    for (element, mut node) in &mut q {
        let (pos, size) = match *element {
            LayoutElement::Background | LayoutElement::Overlay => (l.bg_pos, l.bg_size),
            LayoutElement::Content => (l.content_pos, l.content_size),
            LayoutElement::Handle(side) => handle_rect(side, &l, win),
        };
        node.left = Val::Px(pos.x);
        node.top = Val::Px(pos.y);
        node.width = Val::Px(size.x);
        node.height = Val::Px(size.y);
    }

    *computed = LayoutComputed {
        window: win,
        scale: l.scale,
        bg_pos: l.bg_pos,
        bg_size: l.bg_size,
        content_pos: l.content_pos,
        content_size: l.content_size,
        half_tile: l.half_tile,
    };
}

pub fn update_handle_opacity(
    mut q: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<LayoutElement>)>,
) {
    for (interaction, mut bg) in &mut q {
        let alpha = match *interaction {
            Interaction::Hovered | Interaction::Pressed => HANDLE_HOVER_ALPHA,
            Interaction::None => HANDLE_IDLE_ALPHA,
        };
        bg.0 = Color::srgba(0.0, 0.0, 0.0, alpha);
    }
}
