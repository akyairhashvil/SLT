use directories::ProjectDirs;

pub fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from("com", "akyairhashvil", "slt")
}

pub fn config_dir() -> Option<std::path::PathBuf> {
    project_dirs().map(|p| p.config_dir().to_path_buf())
}

pub fn data_dir() -> Option<std::path::PathBuf> {
    project_dirs().map(|p| p.data_dir().to_path_buf())
}

pub fn cache_dir() -> Option<std::path::PathBuf> {
    project_dirs().map(|p| p.cache_dir().to_path_buf())
}
