use bevy::{platform::collections::HashMap, prelude::*};

use crate::{Bsp, BspMaterial};

pub type BspModel = (Handle<Mesh>, Handle<BspMaterial>);

#[derive(Component)]
pub struct BspEntity {
    classname: String,
    model: Option<BspModel>,
    properties: HashMap<String, String>,
}

pub struct EntityRegistry {
    pub registers: HashMap<String, Box<dyn Fn(&mut Commands, &BspEntity)>>,
}

impl EntityRegistry {
    pub fn register<F>(&mut self, classname: &str, spawn_fn: F)
    where
        F: Fn(&mut Commands, &BspEntity) + 'static,
    {
        self.registers.insert(classname.into(), Box::new(spawn_fn));
    }

    pub fn spawn(&self, commands: &mut Commands, bsp: &Bsp, properties: &HashMap<String, String>) {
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
            properties: properties.clone(),
        };

        let Some(spawn_fn) = self.registers.get(classname) else {
            error!("entity has no spawn function: {classname}"); // TODO
            return;
        };

        spawn_fn(commands, &entity);
    }

    pub fn spawn_all(&self, commands: &mut Commands, bsp: &Bsp) {
        for entity in &bsp.entities {
            self.spawn(commands, bsp, &entity);
        }
    }
}

impl Default for EntityRegistry {
    fn default() -> Self {
        let mut out = Self {
            registers: Default::default(),
        };

        out.register("worldspawn", |commands, entity| {
            let Some(ref model) = entity.model else {
                error!("worldspawn entity has no model");
                return;
            };
            let (mesh, material) = model.clone();
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(material)));
        });

        out
    }
}
