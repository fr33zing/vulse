use std::path::PathBuf;

use bevy::ecs::resource::Resource;
use clap::{Parser, Subcommand};

#[derive(Parser, Resource)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[arg(long, value_name = "FILE")]
    pub map: Option<PathBuf>,
}
