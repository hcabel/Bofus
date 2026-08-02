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
use crate::map::tile::{SPACING_X, SPACING_Z};

/// UI nodes must carry this so the layer-1 `Camera2d` compositor draws them.
const UI_RENDER_LAYER: RenderLayers = RenderLayers::layer(1);

// ============================================================================================
// Geometry constants (all calculated, no magic numbers)
// ============================================================================================

/// Native pixel resolution of every background screenshot.
pub const BG_NATIVE: Vec2 = Vec2::new(2636.0, 1362.0);

/// Pitch of the 3D world camera. Must stay in sync with the camera in `loading.rs`
/// (`Quat::from_rotation_x(-CAMERA_PITCH_RAD)`).
pub const CAMERA_PITCH_RAD: f32 = 30.0 * std::f32::consts::PI / 180.0;

// The play field frames one chunk's staggered tile grid. Each diamond extends half a tile past its
// centre, and odd rows are staggered half a tile in X, so the grid's true bounds are a little larger
// than `chunk_size * spacing`. Framing those exact bounds keeps every tile (the top row and left
// column included) fully inside the render target.

/// How much a world-Z unit is foreshortened onto screen-Y by the camera pitch.
/// (sin of pitch: 90 deg top-down -> 1.0 no foreshortening, 0 deg flat -> 0.0.)
#[inline]
pub fn vertical_foreshorten() -> f32 {
    CAMERA_PITCH_RAD.sin()
}

/// Chunk-local axis-aligned world bounds `(min, max)` of the whole staggered tile grid, including
/// the half-tile the diamonds extend past their centres. Tiles are spawned at chunk-local
/// coordinates (see `loading::process_spawning`).
pub fn grid_world_bounds() -> (Vec2, Vec2) {
    let cols = map::chunk::SIZE_X as f32;
    let rows = map::chunk::SIZE_Z as f32;
    // Furthest tile centres: the last column on an odd row reaches furthest in X (staggered by half
    // a tile), and the last row reaches furthest in Z.
    let min_center = Vec2::ZERO;
    let max_center = Vec2::new(
        (cols - 1.0) * SPACING_X + SPACING_X / 2.0,
        (rows - 1.0) * SPACING_Z,
    );
    // A diamond extends half a tile past its centre in both axes.
    let half_tile = Vec2::splat(SPACING_X / 2.0);
    (min_center - half_tile, max_center + half_tile)
}

/// Size of the tile grid in world units.
#[inline]
pub fn grid_world_size() -> Vec2 {
    let (min, max) = grid_world_bounds();
    max - min
}

/// Centre of the tile grid in chunk-local world space.
#[inline]
pub fn grid_world_center() -> Vec2 {
    let (min, max) = grid_world_bounds();
    (min + max) * 0.5
}

/// Tile columns (diamond widths) the content spans horizontally (fractional because of the stagger).
#[inline]
pub fn content_columns() -> f32 {
    grid_world_size().x / SPACING_X
}

/// Staggered rows (each half a diamond tall) the content spans vertically.
#[inline]
pub fn content_rows() -> f32 {
    grid_world_size().y / SPACING_Z
}

/// Orthographic view rectangle (world units) the 3D camera must use to frame the whole tile grid.
/// Height is the grid's world depth foreshortened onto the screen; the render target and the content
/// rectangle both inherit this exact aspect ratio.
#[inline]
pub fn world_view_size() -> Vec2 {
    let grid = grid_world_size();
    Vec2::new(grid.x, grid.y * vertical_foreshorten())
}

/// World point the camera must look at, given the player's chunk centre, to frame the tile grid.
/// The staggered grid's true centre sits half a tile inside the chunk's nominal centre.
pub fn camera_focus(chunk_center: Vec3) -> Vec3 {
    let chunk_local_center = Vec2::new(
        map::chunk::SIZE_X as f32 * SPACING_X * 0.5,
        map::chunk::SIZE_Z as f32 * SPACING_Z * 0.5,
    );
    let offset = grid_world_center() - chunk_local_center;
    chunk_center + Vec3::new(offset.x, 0.0, offset.y)
}

/// Aspect ratio (width / height) shared by the ortho camera, the render target and the content.
#[inline]
pub fn content_aspect() -> f32 {
    let v = world_view_size();
    v.x / v.y
}

/// Resolution of the render-to-texture image, matching [`content_aspect`] so tiles are not squished.
/// Height tracks the background's native height (a supersampling choice, not a layout value); the
/// width is derived from the aspect ratio.
#[inline]
pub fn render_target_size() -> UVec2 {
    let height = BG_NATIVE.y.round() as u32;
    let width = (height as f32 * content_aspect()).round() as u32;
    UVec2::new(width, height)
}

// ============================================================================================
// Calibration (the only hand-tuned numbers)
// ============================================================================================

/// Width, in native background pixels, of one tile column (`SPACING_X` in world space).
pub const DEFAULT_NATIVE_PX_PER_TILE: f32 = 109.0;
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
    let content_w_native = content_columns() * calib.native_px_per_tile;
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
        content_size.x / (2.0 * content_columns()),
        content_size.y / content_rows(),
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

/// Window-space rectangle (position, size) of one edge handle.
///
/// Left/right handles run the full window height; top/bottom fill the gap between them. Every handle
/// overlaps the content by exactly half a tile on its inner edge.
fn handle_rect(side: Side, l: &Layout, window: Vec2) -> (Vec2, Vec2) {
    let content_left = l.content_pos.x;
    let content_right = l.content_pos.x + l.content_size.x;
    let content_top = l.content_pos.y;
    let content_bottom = l.content_pos.y + l.content_size.y;
    let (htx, htz) = (l.half_tile.x, l.half_tile.y);

    let inner_left = content_left + htx; // half-tile overlap into the content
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

// ============================================================================================
// Spawning
// ============================================================================================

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
            BackgroundColor(Color::BLACK), // letterbox bars show through where nothing covers them
            UI_RENDER_LAYER,
            LayoutRoot,
        ))
        .with_children(|root| {
            // Background painting.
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

// ============================================================================================
// Per-frame systems
// ============================================================================================

/// Resize-driven: recompute every rectangle from the current window size and constants.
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

/// Raise a handle's opacity while hovered/pressed. Only handles carry `Interaction`.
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

// ============================================================================================
// Debug overlay
// ============================================================================================

/// F1 toggles the overlay; arrow keys nudge the two calibration values while it is open.
pub fn debug_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut show: ResMut<ShowDebug>,
    mut calib: ResMut<LayoutCalibration>,
) {
    if keys.just_pressed(KeyCode::F1) {
        show.0 = !show.0;
        info!(
            "Layout debug overlay: {}",
            if show.0 { "ON" } else { "OFF" }
        );
    }
    if !show.0 {
        return;
    }

    let dt = time.delta_secs();
    const PX_RATE: f32 = 40.0; // native px / second while held
    const FRAC_RATE: f32 = 0.15; // fraction / second while held
    if keys.pressed(KeyCode::ArrowRight) {
        calib.native_px_per_tile += PX_RATE * dt;
    }
    if keys.pressed(KeyCode::ArrowLeft) {
        calib.native_px_per_tile -= PX_RATE * dt;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        calib.content_top_frac -= FRAC_RATE * dt;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        calib.content_top_frac += FRAC_RATE * dt;
    }
    calib.native_px_per_tile = calib.native_px_per_tile.max(1.0);
    calib.content_top_frac = calib.content_top_frac.clamp(-1.0, 1.0);
}

/// Reflect the debug state into outlines + the text read-out.
pub fn update_debug(
    show: Res<ShowDebug>,
    computed: Res<LayoutComputed>,
    calib: Res<LayoutCalibration>,
    mut q_outline: Query<(&LayoutElement, &mut Outline)>,
    mut q_text: Query<(&mut Text, &mut Visibility), With<DebugText>>,
) {
    let on = show.0;
    for (element, mut outline) in &mut q_outline {
        outline.color = if !on {
            Color::NONE
        } else {
            match *element {
                LayoutElement::Background => Color::srgb(0.2, 0.4, 1.0),
                LayoutElement::Content => Color::srgb(1.0, 0.2, 0.2),
                LayoutElement::Overlay => Color::srgb(1.0, 0.0, 1.0),
                LayoutElement::Handle(Side::Left) => Color::srgb(1.0, 0.5, 0.0),
                LayoutElement::Handle(Side::Right) => Color::srgb(0.0, 1.0, 0.5),
                LayoutElement::Handle(Side::Top) => Color::srgb(1.0, 1.0, 0.0),
                LayoutElement::Handle(Side::Bottom) => Color::srgb(0.0, 0.8, 1.0),
            }
        };
    }

    if let Ok((mut text, mut visibility)) = q_text.single_mut() {
        *visibility = if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if on {
            let c = &*computed;
            text.0 = format!(
                "LAYOUT DEBUG  (F1 to hide)\n\
                 window        : {:.0} x {:.0}\n\
                 scale S       : {:.4}\n\
                 background    : pos ({:.0}, {:.0})  size ({:.0}, {:.0})\n\
                 content       : pos ({:.0}, {:.0})  size ({:.0}, {:.0})\n\
                 content / bg  : {:.1}% x {:.1}%\n\
                 half-tile px  : {:.1} x {:.1}\n\
                 render target : {} x {}   aspect {:.3}\n\
                 -- calibration --\n\
                 native_px_per_tile  (Left/Right) : {:.2}\n\
                 content_top_frac    (Up/Down)    : {:.4}",
                c.window.x,
                c.window.y,
                c.scale,
                c.bg_pos.x,
                c.bg_pos.y,
                c.bg_size.x,
                c.bg_size.y,
                c.content_pos.x,
                c.content_pos.y,
                c.content_size.x,
                c.content_size.y,
                100.0 * c.content_size.x / c.bg_size.x.max(1.0),
                100.0 * c.content_size.y / c.bg_size.y.max(1.0),
                c.half_tile.x,
                c.half_tile.y,
                render_target_size().x,
                render_target_size().y,
                content_aspect(),
                calib.native_px_per_tile,
                calib.content_top_frac,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f32 = 0.5; // sub-pixel tolerance

    fn windows() -> Vec<Vec2> {
        vec![
            Vec2::new(2636.0, 1362.0), // native aspect
            Vec2::new(1920.0, 1080.0), // 16:9
            Vec2::new(3840.0, 1080.0), // ultra-wide (expect side bars)
            Vec2::new(600.0, 1200.0),  // tall & narrow (expect top/bottom bars)
            Vec2::new(1000.0, 1000.0), // square
            Vec2::new(400.0, 300.0),   // tiny
        ]
    }

    #[test]
    fn content_is_always_fully_visible() {
        let calib = LayoutCalibration::default();
        for win in windows() {
            let l = compute_layout(win, &calib);
            assert!(l.content_pos.x >= -EPS, "content off left for {win:?}");
            assert!(l.content_pos.y >= -EPS, "content off top for {win:?}");
            assert!(
                l.content_pos.x + l.content_size.x <= win.x + EPS,
                "content off right for {win:?}"
            );
            assert!(
                l.content_pos.y + l.content_size.y <= win.y + EPS,
                "content off bottom for {win:?}"
            );
        }
    }

    #[test]
    fn background_is_centered() {
        let calib = LayoutCalibration::default();
        for win in windows() {
            let l = compute_layout(win, &calib);
            let expected = (win - l.bg_size) * 0.5;
            assert!(
                (l.bg_pos - expected).length() < EPS,
                "bg not centered for {win:?}"
            );
        }
    }

    #[test]
    fn content_keeps_render_aspect() {
        let calib = LayoutCalibration::default();
        for win in windows() {
            let l = compute_layout(win, &calib);
            let aspect = l.content_size.x / l.content_size.y;
            assert!(
                (aspect - content_aspect()).abs() < 1e-3,
                "content aspect drifted for {win:?}: {aspect} vs {}",
                content_aspect()
            );
        }
    }

    #[test]
    fn handles_overlap_content_by_exactly_half_a_tile() {
        let calib = LayoutCalibration::default();
        let win = Vec2::new(1920.0, 1080.0);
        let l = compute_layout(win, &calib);
        let (htx, htz) = (l.half_tile.x, l.half_tile.y);
        let content_left = l.content_pos.x;
        let content_right = l.content_pos.x + l.content_size.x;
        let content_top = l.content_pos.y;
        let content_bottom = l.content_pos.y + l.content_size.y;

        // Left handle: from window edge to (content left + half tile).
        let (lpos, lsize) = handle_rect(Side::Left, &l, win);
        assert!(lpos.x.abs() < EPS && lpos.y.abs() < EPS);
        assert!((lsize.x - (content_left + htx)).abs() < EPS);
        assert!(
            (lsize.y - win.y).abs() < EPS,
            "left handle should be full height"
        );

        // Right handle: inner edge at content right - half tile, reaches the window edge.
        let (rpos, rsize) = handle_rect(Side::Right, &l, win);
        assert!((rpos.x - (content_right - htx)).abs() < EPS);
        assert!((rpos.x + rsize.x - win.x).abs() < EPS);
        assert!(
            (rsize.y - win.y).abs() < EPS,
            "right handle should be full height"
        );

        // Top handle: bottom edge overlaps content top by half a tile, spans between the side handles.
        let (tpos, tsize) = handle_rect(Side::Top, &l, win);
        assert!((tpos.y).abs() < EPS);
        assert!((tpos.y + tsize.y - (content_top + htz)).abs() < EPS);
        assert!((tpos.x - (content_left + htx)).abs() < EPS);
        assert!((tpos.x + tsize.x - (content_right - htx)).abs() < EPS);

        // Bottom handle: top edge overlaps content bottom by half a tile, reaches the window bottom.
        let (bpos, bsize) = handle_rect(Side::Bottom, &l, win);
        assert!((bpos.y - (content_bottom - htz)).abs() < EPS);
        assert!((bpos.y + bsize.y - win.y).abs() < EPS);
    }

    #[test]
    fn narrow_window_clamps_content_to_width() {
        let calib = LayoutCalibration::default();
        let win = Vec2::new(600.0, 1200.0); // very narrow
        let l = compute_layout(win, &calib);
        // Content is horizontally centered and fills the window width when width-limited.
        assert!(l.content_size.x <= win.x + EPS);
        assert!(
            (l.content_size.x - win.x).abs() < EPS,
            "expected width-limited fit"
        );
    }

    #[test]
    fn render_frame_contains_every_tile_diamond() {
        // Chunk (0,0) nominal centre; tiles are spawned in chunk-local space.
        let chunk_center = Vec3::new(
            map::chunk::SIZE_X as f32 * SPACING_X * 0.5,
            0.0,
            map::chunk::SIZE_Z as f32 * SPACING_Z * 0.5,
        );
        let focus = camera_focus(chunk_center);
        let half = grid_world_size() * 0.5; // world X width / world Z depth the ortho camera covers
        let (x_min, x_max) = (focus.x - half.x, focus.x + half.x);
        let (z_min, z_max) = (focus.z - half.y, focus.z + half.y);
        let diamond = SPACING_X / 2.0; // half-tile extent of a diamond in X and Z

        for z in 0..map::chunk::SIZE_Z as i32 {
            for x in 0..map::chunk::SIZE_X as i32 {
                let c = map::TileCoordinate::<map::tile::AbsoluteSpace>::new(x, z).to_vec();
                assert!(
                    c.x - diamond >= x_min - 1e-3,
                    "tile ({x},{z}) cropped on the left"
                );
                assert!(
                    c.x + diamond <= x_max + 1e-3,
                    "tile ({x},{z}) cropped on the right"
                );
                assert!(
                    c.z - diamond >= z_min - 1e-3,
                    "tile ({x},{z}) cropped on the top"
                );
                assert!(
                    c.z + diamond <= z_max + 1e-3,
                    "tile ({x},{z}) cropped on the bottom"
                );
            }
        }
    }
}
