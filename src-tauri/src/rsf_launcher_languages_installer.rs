use std::fs;
use std::path::Path;

fn get_languages_dir(rbr_install_path: &str) -> String {
    format!("{}/Languages", rbr_install_path)
}

#[tauri::command]
pub fn list_rsf_launcher_languages_files(rbr_install_path: String) -> Result<Vec<String>, String> {
    let languages_dir = get_languages_dir(&rbr_install_path);
    if !Path::new(&languages_dir).exists() {
        return Ok(vec![]);
    }
    let entries = fs::read_dir(&languages_dir)
        .map_err(|e| format!("read {} error: {}", languages_dir, e))?;
    let mut files = vec![];
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().map_err(|e| e.to_string())?.is_file() {
            files.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    Ok(files)
}

#[tauri::command]
pub fn write_rsf_launcher_languages_file(
    rbr_install_path: String,
    file_name: String,
    content: String,
) -> Result<(), String> {
    let languages_dir = get_languages_dir(&rbr_install_path);
    fs::create_dir_all(&languages_dir)
        .map_err(|e| format!("create dir {} error: {}", languages_dir, e))?;
    let file_path = format!("{}/{}", languages_dir, file_name);
    fs::write(&file_path, content).map_err(|e| format!("write {} error: {}", file_path, e))?;
    Ok(())
}
