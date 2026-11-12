use std::path::{Path, PathBuf};

pub struct ProjectStructure {
    pub project_root: PathBuf,
    pub source_directory: PathBuf,
    pub include_directory: PathBuf,
    pub target_directory: PathBuf,
}

impl ProjectStructure {
    /// Takes the project root and calculates the paths to all the necessary project directories once
    /// for easy reuse
    pub fn from_root(root: &Path) -> anyhow::Result<Self> {
        let source: PathBuf = root.join("src");
        if !source.is_dir() {
            anyhow::bail!("Cannot find source directory.");
        }

        let include: PathBuf = root.join("include");
        if !include.is_dir() {
            anyhow::bail!("Cannot find include directory.");
        }

        let target: PathBuf = root.join("target");
        if !target.is_dir() {
            anyhow::bail!("Cannot find target directory.");
        }

        Ok(Self {
            project_root: root.to_owned(),
            source_directory: source,
            include_directory: include,
            target_directory: target,
        })
    }

    /// Returns the location of the profile-specific target directory (target/<profile>/)
    pub fn get_profiled_target(&self, profile: &str) -> PathBuf {
        self.target_directory.join(profile)
    }

    /// Returns the location of the profile-specific object directory (target/<profile>/objects)
    pub fn get_profiled_object(&self, profile: &str) -> PathBuf {
        self.target_directory.join(profile).join("objects")
    }
}
