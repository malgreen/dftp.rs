use std::{fs, path::PathBuf};

use directories::ProjectDirs;

use crate::error::{
    DgetError::{self, PathError},
    PathErrorKind,
};

pub struct Paths {
    pub project_dirs: ProjectDirs,
    pub register_file_path: PathBuf,
    pub query_dir_path: PathBuf,
    pub transfer_dir_path: PathBuf,
    pub chunks_dir_path: PathBuf,
    pub downloads_dir: PathBuf,
}

impl Paths {
    pub fn new() -> Result<Self, DgetError> {
        let Some(project_dirs) = ProjectDirs::from("org", "", env!("CARGO_PKG_NAME")) else {
            return Err(PathError(PathErrorKind::CantGetProjectDirs));
        };

        fs::create_dir_all(project_dirs.data_dir())?;
        let register_file_path = project_dirs.data_dir().join("register.toml");

        let query_dir_path = project_dirs.data_dir().join("query");
        fs::create_dir_all(&query_dir_path)?;

        let transfer_dir_path = project_dirs.data_dir().join("transfer");
        fs::create_dir_all(&transfer_dir_path)?;

        let chunks_dir_path = project_dirs.data_dir().join("chunks");
        fs::create_dir_all(&chunks_dir_path)?;

        let downloads_dir = project_dirs.data_dir().join("downloads");
        fs::create_dir_all(&downloads_dir)?;

        Ok(Paths {
            project_dirs,
            register_file_path,
            query_dir_path,
            transfer_dir_path,
            chunks_dir_path,
            downloads_dir,
        })
    }
}
