use std::sync::Arc;

use anyhow::{anyhow, bail};
use avian3d::collision::collider::Collider;
use bevy::{ecs::error, platform::collections::HashMap, prelude::*};

use crate::{
    convert::{tb_angle_to_bevy, tb_light_to_bevy, tb_to_bevy},
    Bsp, BspMaterial,
};

pub type BspModel = (Handle<Mesh>, Handle<BspMaterial>);

#[derive(Component, Debug)]
pub struct BspEntityDebug(String);

#[derive(Component, Debug)]
pub struct BspEntity {
    pub classname: String,
    pub model: Option<BspModel>,
    pub properties: BspEntityProperties,
}

#[derive(Debug)]
pub struct BspEntityProperties {
    properties: HashMap<String, String>,
}

pub struct BspEntityProperty<'a>(&'a str);

#[derive(Resource)]
pub struct BspEntityRegistry {
    pub registers: HashMap<
        String,
        Arc<Box<dyn Fn(&mut Commands, &BspEntity) -> anyhow::Result<()> + Send + Sync>>,
    >,
}

impl BspEntityProperties {
    pub fn required(&self, key: &str) -> anyhow::Result<BspEntityProperty<'_>> {
        let property = self
            .properties
            .get(key)
            .ok_or_else(|| anyhow!("entity missing required property: {key}"))?;
        Ok(BspEntityProperty(property.as_str()))
    }

    pub fn optional(&self, key: &str) -> Option<BspEntityProperty<'_>> {
        self.properties
            .get(key)
            .map(|value| BspEntityProperty(value))
    }

    pub fn origin(&self) -> anyhow::Result<Transform> {
        Ok(Transform::from_translation(tb_to_bevy(
            self.required("origin")?.as_vector()?,
        )))
    }
}

impl<'a> BspEntityProperty<'a> {
    pub fn as_integer(&self) -> anyhow::Result<u32> {
        Ok(self.0.parse::<u32>()?)
    }

    pub fn as_float(&self) -> anyhow::Result<f32> {
        Ok(self.0.parse::<f32>()?)
    }

    pub fn as_vector(&self) -> anyhow::Result<Vec3> {
        let components = self.0.splitn(3, " ").collect::<Vec<_>>();
        Ok(Vec3::new(
            components[0].parse::<f32>()?,
            components[1].parse::<f32>()?,
            components[2].parse::<f32>()?,
        ))
    }

    pub fn as_color(&self) -> anyhow::Result<Color> {
        let components = self.0.splitn(3, " ").collect::<Vec<_>>();
        Ok(Color::srgb_u8(
            components[0].parse::<u8>()?,
            components[1].parse::<u8>()?,
            components[2].parse::<u8>()?,
        ))
    }
}

impl BspEntityRegistry {
    pub fn register<F>(&mut self, classname: &str, spawn_fn: F)
    where
        F: Fn(&mut Commands, &BspEntity) -> anyhow::Result<()> + 'static + Send + Sync,
    {
        self.registers
            .insert(classname.into(), Arc::new(Box::new(spawn_fn)));
    }

    pub fn spawn(
        &self,
        commands: &mut Commands,
        bsp: &Bsp,
        properties: &HashMap<String, String>,
    ) -> anyhow::Result<()> {
        let classname = properties.get("classname").expect("classname is required");

        let model = (if classname == "worldspawn" {
            Some(0)
        } else {
            properties.get("model").and_then(|m| {
                let m = if m.starts_with("*") {
                    &m[1..].to_string()
                } else {
                    m
                };
                m.parse::<usize>().ok()
            })
        })
        .map(|m| bsp.meshes[m].clone());

        let entity = BspEntity {
            classname: classname.clone(),
            model,
            properties: BspEntityProperties {
                properties: properties.clone(),
            },
        };

        let Some(spawn_fn) = self.registers.get(classname) else {
            //bail!("entity has no spawn function: {classname}"); // TODO
            return Ok(());
        };

        spawn_fn(commands, &entity)
    }

    pub fn spawn_all(&self, commands: &mut Commands, bsp: &Bsp) {
        for entity in &bsp.entities {
            if let Err(err) = self.spawn(commands, bsp, &entity) {
                error!("{err}");
            }
        }
    }
}

impl Default for BspEntityRegistry {
    fn default() -> Self {
        let mut entities = Self {
            registers: Default::default(),
        };

        entities.register("worldspawn", |commands, entity| {
            let Some(ref model) = entity.model else {
                bail!("worldspawn entity has no model");
            };
            let (mesh, material) = model.clone();
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(material)));

            Ok(())
        });

        entities.register("light", |commands, entity| {
            let mut light = PointLight {
                shadow_maps_enabled: false,
                contact_shadows_enabled: false,
                affects_lightmapped_mesh_diffuse: false,
                ..default()
            };

            light.intensity = tb_light_to_bevy(entity.properties.required("light")?.as_float()?);
            if let Some(property) = entity.properties.optional("_color") {
                light.color = property.as_color()?;
            }

            commands.spawn((
                light,
                entity.properties.origin()?,
                BspEntityDebug("light".into()),
            ));

            Ok(())
        });

        entities
    }
}
