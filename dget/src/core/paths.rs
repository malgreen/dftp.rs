use std::{fs, path::PathBuf};

use directories::ProjectDirs;

use crate::error::{
    DgetError::{self, PathError},
    PathErrorKind,
};

pub fn get_register_file_path() -> Result<PathBuf, DgetError> {
    let Some(project_dirs) = build_project_dirs() else {
        return Err(PathError(PathErrorKind::CantGetProjectDirs));
    };

    fs::create_dir_all(project_dirs.data_dir())?;

    Ok(project_dirs.data_dir().join("register.toml"))
}

fn build_project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("org", "", env!("CARGO_PKG_NAME"))
}
