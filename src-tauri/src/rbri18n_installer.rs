use crate::rbr_tools;
use std::fs::File;
use std::time::Duration;
use std::{fs, io::Write, path::Path};
use zip::ZipArchive;

const RBR_I18N_DLL: &str = "RBRi18n.dll";
const RBR_I18N_RUST_DLL: &str = "RBRi18n-rust.dll";

fn check_install_status(rbr_install_path: &str, dll_name: &str) -> Result<String, String> {
    let plugin_path = format!("{}/Plugins/{}", rbr_install_path, dll_name);
    if !fs::exists(plugin_path).map_err(|e| e.to_string())? {
        return Ok("未安装".to_string());
    }

    Ok("已安装".to_string())
}

fn get_plugin_version(rbr_install_path: &str, dll_name: &str) -> Result<String, String> {
    let dll_path = format!("{}/Plugins/{}", rbr_install_path, dll_name);
    rbr_tools::get_dll_product_version(dll_path)
}

async fn install_plugin_zip(
    rbr_install_path: String,
    zip_file_url: String,
    timeout_seconds: u64,
    temp_zip_file_name: &str,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_seconds))
        .build()
        .map_err(|e| e.to_string())?;
    // 1. 下载.zip压缩包
    let response = client
        .get(&zip_file_url)
        .send()
        .await
        .map_err(|e| format!("下载文件时出错: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("下载文件失败，状态码: {}", response.status()));
    }

    let zip_file = format!("{}/{}", rbr_install_path, temp_zip_file_name);
    if fs::exists(&zip_file).map_err(|e| e.to_string())? {
        fs::remove_file(&zip_file).map_err(|e| format!("删除旧压缩包时出错: {}", e))?;
    }
    let mut dest = File::create(&zip_file).map_err(|e| format!("创建文件时出错: {}", e))?;
    let content = response
        .bytes()
        .await
        .map_err(|e| format!("读取响应内容时出错: {}", e))?;
    dest.write_all(&content)
        .map_err(|e| format!("写入文件时出错: {}", e))?;

    // 2. 解压.zip压缩包
    let file = File::open(&zip_file).map_err(|e| format!("打开文件时出错: {}", e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("创建归档文件时出错: {}", e))?;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("获取归档文件时出错: {}", e))?;
        let outpath = match file.enclosed_name() {
            Some(path) => rbr_install_path.clone() + "/" + path.to_string_lossy().as_ref(),
            None => continue,
        };

        if file.is_dir() {
            // 创建目录
            std::fs::create_dir_all(&outpath).map_err(|e| format!("创建目录时出错: {}", e))?;
        } else {
            // 创建文件
            if let Some(parent) = Path::new(&outpath).parent() {
                std::fs::create_dir_all(parent).map_err(|e| format!("创建目录时出错: {}", e))?;
            }
            let mut outfile =
                File::create(&outpath).map_err(|e| format!("创建目录时出错: {}", e))?;
            std::io::copy(&mut file, &mut outfile).map_err(|e| format!("创建目录时出错: {}", e))?;
        }
    }
    // 删除压缩包
    fs::remove_file(&zip_file).map_err(|e| format!("删除压缩包时出错: {}", e))?;

    Ok(())
}

#[tauri::command]
pub fn check_rbri18n_install_status(rbr_install_path: String) -> Result<String, String> {
    check_install_status(&rbr_install_path, RBR_I18N_DLL)
}

#[tauri::command]
pub fn check_rbri18n_rust_install_status(rbr_install_path: String) -> Result<String, String> {
    check_install_status(&rbr_install_path, RBR_I18N_RUST_DLL)
}

#[tauri::command]
pub fn get_rbri18n_version_api(rbr_install_path: String) -> Result<String, String> {
    get_plugin_version(&rbr_install_path, RBR_I18N_DLL)
}

#[tauri::command]
pub fn get_rbri18n_rust_version_api(rbr_install_path: String) -> Result<String, String> {
    get_plugin_version(&rbr_install_path, RBR_I18N_RUST_DLL)
}

#[tauri::command]
pub async fn install_rbri18n(
    rbr_install_path: String,
    zip_file_url: String,
    timeout_seconds: u64,
) -> Result<(), String> {
    install_plugin_zip(
        rbr_install_path,
        zip_file_url,
        timeout_seconds,
        "rbri18n_temp.zip",
    )
    .await
}

#[tauri::command]
pub async fn install_rbri18n_rust(
    rbr_install_path: String,
    zip_file_url: String,
    timeout_seconds: u64,
) -> Result<(), String> {
    install_plugin_zip(
        rbr_install_path,
        zip_file_url,
        timeout_seconds,
        "rbri18n_rust_temp.zip",
    )
    .await
}
