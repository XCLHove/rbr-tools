#[tauri::command]
pub fn check_rsf_install_status(rbr_install_path: String) -> Result<String, String> {
    let rbr_config_path = get_config_path(rbr_install_path);
    if !std::fs::exists(rbr_config_path).map_err(|e| e.to_string())? {
        return Ok("未安装".to_string());
    }

    Ok("已安装".to_string())
}

#[tauri::command]
pub fn read_rsf_config(rbr_install_path: String) -> Result<String, String> {
    let rbr_config_path = get_config_path(rbr_install_path);
    match std::fs::read_to_string(rbr_config_path.clone()) {
        Ok(contents) => Ok(contents),
        Err(error) => Err(format!("read {} error: {}", rbr_config_path, error)),
    }
}

#[tauri::command]
pub fn write_rsf_config(rbr_install_path: String, content: String) -> Result<(), String> {
    let rbr_config_path = get_config_path(rbr_install_path);
    match std::fs::write(rbr_config_path.clone(), content) {
        Ok(_) => Ok(()),
        Err(error) => Err(format!("write {} error: {}", rbr_config_path, error)),
    }
}

fn get_config_path(rbr_install_path: String) -> String {
    format!("{}/RallySimFans.ini", rbr_install_path)
}
