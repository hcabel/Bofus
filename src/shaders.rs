use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderRef},
};

pub fn init(app: &mut App, args: &super::ProcessArgs) {
    if args.show_grid {
        app.add_plugins(MaterialPlugin::<GridMaterial>::default())
            .init_asset::<GridMaterial>();
    }
    app.add_plugins(MaterialPlugin::<PlayerShadowMaterial>::default())
        .init_asset::<PlayerShadowMaterial>();
}

// --- Grid Material ---

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct GridMaterial {
    #[uniform(0)]
    pub color: LinearRgba,
    #[uniform(1)]
    pub thickness: f32,
}

impl Material for GridMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/grid.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

// --- Player shadow Material ---

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PlayerShadowMaterial {}

impl Material for PlayerShadowMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/player_shadow.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}
