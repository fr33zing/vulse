use bevy::{asset::embedded_asset, prelude::*};

use crate::{
    asset::{Bsp, BspLoader},
    material::BspMaterialPlugin,
    scene::BspScenePlugin,
};

pub struct BspPlugin;

impl Plugin for BspPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shader/bsp_material.wesl");

        app.add_plugins((BspMaterialPlugin, BspScenePlugin))
            .init_asset::<Bsp>()
            .init_asset_loader::<BspLoader>();
    }
}
