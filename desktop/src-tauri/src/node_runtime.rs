use super::{app_directory, notify, unzip_project};
use reqwest::blocking::Client;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, io::Read, path::PathBuf, process::Command, time::Duration};
use std::os::windows::process::CommandExt;
use tauri::AppHandle;

pub struct Runtime {
    node: PathBuf,
    npm: PathBuf,
    path: std::ffi::OsString,
}

impl Runtime {
    pub fn node_command(&self) -> Command {
        let mut cmd = Command::new(&self.node);
        cmd.env("PATH", &self.path).creation_flags(0x08000000);
        cmd
    }
    pub fn npm_command(&self) -> Command {
        let mut cmd = self.node_command();
        cmd.arg(&self.npm);
        cmd
    }
}

fn inspect(node: PathBuf) -> Option<Runtime> {
    let dir = node.parent()?;
    let npm = dir.join("node_modules/npm/bin/npm-cli.js");
    if !node.is_file() || !npm.is_file() { return None; }
    let paths = std::iter::once(dir.to_path_buf())
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>());
    let path = std::env::join_paths(paths).ok()?;
    let runtime = Runtime { node, npm, path };
    let output = runtime.node_command().arg("--version").output().ok()?;
    let version = semver::Version::parse(String::from_utf8_lossy(&output.stdout).trim().trim_start_matches('v')).ok()?;
    if !output.status.success() || version < semver::Version::new(20, 19, 4) { return None; }
    if !runtime.npm_command().arg("--version").output().ok()?.status.success() { return None; }
    Some(runtime)
}

fn system_node() -> Option<Runtime> {
    let out = Command::new("where.exe").arg("node.exe").creation_flags(0x08000000).output().ok()?;
    if !out.status.success() { return None; }
    String::from_utf8_lossy(&out.stdout).lines().find_map(|line| inspect(PathBuf::from(line.trim())))
}

pub fn ensure(app: &AppHandle) -> Result<Runtime, String> {
    if let Some(runtime) = system_node() {
        notify(app, "preparing", "已检测到系统 Node.js 和 npm", None);
        return Ok(runtime);
    }
    let base = app_directory()?.join("runtime");
    let installed = base.join("node");
    if let Some(runtime) = inspect(installed.join("node.exe")) {
        notify(app, "preparing", "复用已部署的 Node.js 和 npm", None);
        return Ok(runtime);
    }
    notify(app, "preparing", "正在查询官方 Node.js LTS x64…", None);
    let http = Client::builder().timeout(Duration::from_secs(300))
        .user_agent("JobWoker-Launcher").build().map_err(|e| e.to_string())?;
    let index: Vec<Value> = http.get("https://nodejs.org/dist/index.json").send()
        .and_then(|r| r.error_for_status()).and_then(|r| r.json()).map_err(|e| e.to_string())?;
    let version = index.iter().filter(|v| v["lts"].is_string())
        .filter(|v| v["files"].as_array().is_some_and(|a| a.iter().any(|f| f.as_str()==Some("win-x64-zip"))))
        .filter_map(|v| semver::Version::parse(v["version"].as_str()?.strip_prefix('v')?).ok())
        .filter(|v| v.major == 22 && *v >= semver::Version::new(22, 0, 0))
        .max().ok_or("未找到 Node.js 22 LTS Windows x64 官方便携包")?;
    let filename = format!("node-v{version}-win-x64.zip");
    let url = format!("https://nodejs.org/dist/v{version}");
    let sums = http.get(format!("{url}/SHASUMS256.txt")).send()
        .and_then(|r| r.error_for_status()).and_then(|r| r.text()).map_err(|e| e.to_string())?;
    let hash = sums.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        let hash = fields.next()?;
        (fields.next()? == filename.as_str() && hash.len()==64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hash)
    }).ok_or("官方 SHA256 清单缺少对应文件")?;
    let mut response = http.get(format!("{url}/{filename}")).send()
        .and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    let total = response.content_length().unwrap_or(0);
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 65536];
    loop {
        let n = response.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        bytes.extend_from_slice(&buffer[..n]);
        if bytes.len() > 150_000_000 { return Err("Node.js 下载包过大".into()); }
        notify(app, "preparing", &format!("下载 Node.js v{version}：{} / {} KB", bytes.len()/1024, total/1024), None);
    }
    if format!("{:x}", Sha256::digest(&bytes)) != hash.to_ascii_lowercase() {
        return Err("Node.js 官方 SHA256 校验失败".into());
    }
    notify(app, "preparing", "校验通过，正在解压 Node.js 和 npm…", None);
    let staging = base.join("node.pending");
    if staging.exists() { fs::remove_dir_all(&staging).map_err(|e| e.to_string())?; }
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    unzip_project(&bytes, &staging)?;
    inspect(staging.join("node.exe")).ok_or("Node.js 或 npm 部署验证失败")?;
    if installed.exists() { fs::remove_dir_all(&installed).map_err(|e| e.to_string())?; }
    fs::rename(&staging, &installed).map_err(|e| e.to_string())?;
    let runtime = inspect(installed.join("node.exe")).ok_or("Node.js 部署后验证失败")?;
    notify(app, "preparing", &format!("Node.js v{version} 和 npm 部署完成"), None);
    Ok(runtime)
}
