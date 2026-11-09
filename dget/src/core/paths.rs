use std::path::PathBuf;

use directories::ProjectDirs;

pub fn get_register_file_path() -> Option<PathBuf> {
    let Some(project_dirs) = build_project_dirs() else {
        return None;
    };

    Some(project_dirs.data_dir().join("register.toml"))
}

fn build_project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("org", "", env!("CARGO_PKG_NAME"))
}
