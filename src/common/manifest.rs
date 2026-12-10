use std::{fs::read_to_string, path::Path};

use anyhow::{Context, Result};
use serde::Deserialize;
use toml::from_str;

/// Struct representing the possible configurations of the project
#[derive(Deserialize)]
pub struct Manifest {
    /// Contains configuration for the project
    pub project: Project,
    /// Contains configuration for the build process
    pub build: Build,
}

/// Stores configurations tied to the project itself
#[derive(Deserialize)]
pub struct Project {
    /// The name of the project
    pub name: String,
}

/// Stores configurations tied to the build process
#[derive(Deserialize)]
pub struct Build {
    /// The C++ standard to use
    pub standard: String,
    /// The compiler to use during compilation
    pub compiler: String,
    /// Extra compiler flags to use during compilation
    pub flags: Option<Vec<String>>,
}

impl Manifest {
    /// Attempts to parse the manifest file in the specified project directory
    pub fn parse(project_dir: &Path) -> Result<Self> {
        let manifest_path: &Path = &project_dir.join("ignitec.toml");
        let toml_string: String =
            read_to_string(manifest_path).context("Failed to read manifest file.")?;

        from_str(&toml_string).context("Failed to parse toml file.")
    }
}
