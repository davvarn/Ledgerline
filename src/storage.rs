use crate::models::BudgetProject;
use std::fs;
use std::path::PathBuf;

pub fn data_file_path() -> PathBuf {
    let mut path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    path.push("ledgerline_data.json");
    path
}

fn legacy_data_file_path() -> PathBuf {
    let mut path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    path.push("klarbudget_data.json");
    path
}

pub fn load_project() -> BudgetProject {
    let path = data_file_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(project) = serde_json::from_str::<BudgetProject>(&content) {
            return project;
        }
    }
    // Seamless migration from earlier klarbudget_data.json so no user data is ever lost
    let legacy = legacy_data_file_path();
    if let Ok(content) = fs::read_to_string(&legacy) {
        if let Ok(project) = serde_json::from_str::<BudgetProject>(&content) {
            let _ = save_project(&project);
            return project;
        }
    }
    BudgetProject::default()
}

pub fn save_project(project: &BudgetProject) -> Result<(), String> {
    let path = data_file_path();
    let json = serde_json::to_string_pretty(project)
        .map_err(|e| format!("Could not serialize budget data: {}", e))?;
    fs::write(&path, json).map_err(|e| format!("Could not save to {:?}: {}", path, e))
}
