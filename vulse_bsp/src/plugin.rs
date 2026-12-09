use bevy::{asset::embedded_asset, prelude::*};

use crate::{
    asset::{Bsp, BspLoader},
    material::BspMaterialPlugin,
    scene::BspScenePlugin,
};

pub const MATERIAL_SHADER_ASSET_PATH: &str = "embedded://vulse_bsp/bsp_material.wesl";

pub struct BspPlugin;

impl Plugin for BspPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "bsp_material.wesl");

        app.add_plugins((BspMaterialPlugin, BspScenePlugin));

        app.init_asset::<Bsp>().init_asset_loader::<BspLoader>();
    }
}
