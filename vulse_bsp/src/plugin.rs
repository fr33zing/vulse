use bevy::{asset::embedded_asset, prelude::*};

use crate::{
    asset::{Bsp, BspLoader},
    entities::{BspEntityDebug, BspEntityRegistry},
    material::BspMaterialPlugin,
    scene::BspScenePlugin,
};

pub struct BspPlugin;

impl Plugin for BspPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shader/bsp_material.wesl");

        app.add_plugins((BspMaterialPlugin, BspScenePlugin))
            .init_resource::<BspEntityRegistry>()
            .init_asset::<Bsp>()
            .init_asset_loader::<BspLoader>();
    }
}

fn debug(mut gizmos: Gizmos, entities: Query<(&GlobalTransform, &BspEntityDebug)>) {
    entities.iter().for_each(|(transform, entity)| {
        gizmos.sphere(
            Isometry3d::from_translation(transform.translation()),
            0.25,
            Color::WHITE,
        );
    });
}
