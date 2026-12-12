#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod portable;
mod node_runtime;

use qrcode::{render::svg, QrCode};
use reqwest::blocking::{Client, ClientBuilder};
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    path::{Component, Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const REPO: &str = "jiaqiaogh/JobWoker";
const PORT: u16 = 8081;
const RELEASES: &str = "https://api.github.com/repos/jiaqiaogh/JobWoker/releases?per_page=30";

#[derive(Default)]
struct Launcher {
    busy: AtomicBool,
    child: Mutex<Option<Child>>,
}

#[derive(Serialize, Clone)]
struct ServerEvent {
    state: String,
    message: String,
    url: Option<String>,
    svg: Option<String>,
}

fn notify(app: &AppHandle, state: &str, message: &str, url: Option<String>) {
    let svg = url.as_deref().and_then(|s| {
        QrCode::new(s.as_bytes()).ok()
            .map(|q| q.render::<svg::Color>().min_dimensions(240, 240).build())
    });
    let _ = app.emit("server-status", ServerEvent {
        state: state.into(), message: message.into(), url, svg,
    });
}

fn client() -> Result<Client, String> {
    ClientBuilder::new()
        .user_agent("JobWoker-Launcher/0.1.2")
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

fn app_directory() -> Result<PathBuf, String> {
    let root = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "无法找到 Windows LOCALAPPDATA 目录".to_owned())?;
    let base = PathBuf::from(root).join("JobWoker");
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    Ok(base)
}

fn current_source_revision(http: &Client) -> Result<String, String> {
    let url = format!("https://api.github.com/repos/{REPO}/commits/SourceCode");
    let data: Value = http.get(&url).send().map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?
        .json().map_err(|e| e.to_string())?;
    let sha = data["sha"].as_str().ok_or("GitHub 未返回源码 SHA")?;
    if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("无效的 SourceCode Git SHA".into());
    }
    Ok(sha.to_owned())
}

fn unzip_project(bytes: &[u8], destination: &Path) -> Result<(), String> {
    let mut archive = zip::ZipArchive::new(io::Cursor::new(bytes))
        .map_err(|e| format!("源码压缩包无效：{e}"))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let enclosed = entry.enclosed_name()
            .ok_or_else(|| "源码压缩包含非法路径".to_string())?;
        let mut components = enclosed.components();
        components.next(); // GitHub zip includes a repository root directory.
        let mut relative = PathBuf::new();
        for c in components {
            if let Component::Normal(n) = c {
                relative.push(n);
            } else {
                return Err("源码压缩包路径非法".into());
            }
        }
        if relative.as_os_str().is_empty() { continue; }
        let out = destination.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut file = fs::File::create(&out).map_err(|e| e.to_string())?;
            io::copy(&mut entry, &mut file).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn run_npm(app: &AppHandle, runtime: &node_runtime::Runtime, staging: &Path, phase: &str, args: &[&str]) -> Result<(), String> {
    let log_path = app_directory()?.join(format!("npm-{phase}.log"));
    notify(app, "preparing", &format!("正在执行 npm {phase}…"), None);
    let mut npm = runtime.npm_command()
        .args(args)
        .args(["--no-audit", "--no-fund", "--loglevel", "verbose"])
        .current_dir(staging)
        .creation_flags(0x08000000)
        .stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("npm ci 启动失败：{e}"))?;
    let mut readers = Vec::new();
    let log = Arc::new(Mutex::new(fs::File::create(&log_path).map_err(|e| e.to_string())?));
    let tail = Arc::new(Mutex::new(std::collections::VecDeque::<String>::new()));
    for stream in [npm.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>), npm.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>)].into_iter().flatten() {
        let app = app.clone(); let log = log.clone(); let tail = tail.clone();
        readers.push(thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                if let Ok(mut f) = log.lock() { let _ = writeln!(f, "{line}"); }
                if let Ok(mut t) = tail.lock() { if t.len() >= 12 { t.pop_front(); } t.push_back(line.clone()); }
                let _ = app.emit("server-log", &line);
            }
        }));
    }
    let deadline = Instant::now() + Duration::from_secs(600);
    let result = loop {
        if let Some(status) = npm.try_wait().map_err(|e| e.to_string())? { break status; }
        if Instant::now() >= deadline {
            let _ = Command::new("taskkill").args(["/PID", &npm.id().to_string(), "/T", "/F"]).creation_flags(0x08000000).status();
            let _ = npm.kill(); let _ = npm.wait();
            return Err(format!("npm {phase} 超时（10分钟），日志：{}", log_path.display()));
        }
        thread::sleep(Duration::from_millis(250));
    };
    for reader in readers { let _ = reader.join(); }
    if !result.success() {
        let detail = tail.lock().map(|t| t.iter().filter(|l| l.contains("error") || l.contains("ERR!")).take(4).cloned().collect::<Vec<_>>().join("\n")).unwrap_or_default();
        return Err(format!("npm {phase} 失败：{result}\n{detail}\n日志：{}", log_path.display()));
    }
    Ok(())

}

fn prepare_project(app: &AppHandle, http: &Client, runtime: &node_runtime::Runtime) -> Result<PathBuf, String> {
    let base = app_directory()?;
    let project = base.join("project");
    notify(app, "preparing", "正在查询 GitHub 源码版本…", None);
    let revision = current_source_revision(http)?;
    if project.join("revision.txt").is_file() &&
       fs::read_to_string(project.join("revision.txt")).unwrap_or_default() == revision &&
       project.join("node_modules").is_dir() {
        return Ok(project);
    }

    notify(app, "preparing", "正在下载 GitHub 最新 SourceCode…", None);
    let zip_url = format!("https://api.github.com/repos/{REPO}/zipball/{revision}");
    let response = http.get(&zip_url).send().map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| e.to_string())?;
    if response.content_length().is_some_and(|n| n > 40_000_000) {
        return Err("源码压缩包体积超过安全限制".into());
    }
    let total = response.content_length().unwrap_or(0);
    let mut response = response;
    let mut zip = Vec::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = response.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        zip.extend_from_slice(&buf[..n]);
        if zip.len() > 40_000_000 { return Err("源码压缩包过大".into()); }
        notify(app, "preparing", &format!("下载源码：{} / {} KB", zip.len()/1024, total/1024), None);
    }
    if zip.len() > 40_000_000 { return Err("源码压缩包过大".into()); }

    let staging = base.join("project.pending");
    if staging.exists() { fs::remove_dir_all(&staging).map_err(|e| e.to_string())?; }
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    unzip_project(&zip, &staging)?;
    if !staging.join("package-lock.json").exists() ||
       !staging.join("node_modules").exists() && !staging.join("package.json").exists() {
        return Err("下载的仓库缺少 Expo 项目依赖配置".into());
    }


    run_npm(app, runtime, &staging, "lock", &["install", "--package-lock-only", "--ignore-scripts"])?;
    run_npm(app, runtime, &staging, "ci", &["ci"])?;
    if !staging.join("node_modules").join("expo").is_dir() {
        return Err("npm ci 完成后未找到 Expo CLI".into());
    }
    fs::write(staging.join("revision.txt"), &revision).map_err(|e| e.to_string())?;

    let previous = base.join("project.previous");
    if previous.exists() { fs::remove_dir_all(&previous).map_err(|e| e.to_string())?; }
    if project.exists() { fs::rename(&project, &previous).map_err(|e| e.to_string())?; }
    if let Err(e) = fs::rename(&staging, &project) {
        if previous.exists() { let _ = fs::rename(&previous, &project); }
        return Err(format!("无法更新本地手机源码：{e}"));
    }
    if previous.exists() { let _ = fs::remove_dir_all(previous); }
    Ok(project)
}

fn stop_child(state: &Launcher) {
    if let Ok(mut lock) = state.child.lock() {
        if let Some(mut child) = lock.take() {
            let pid = child.id().to_string();
            let _ = Command::new("taskkill").args(["/PID", &pid, "/T", "/F"])
                .creation_flags(0x08000000).status();
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn capture_output<R: Read + Send + 'static>(stream: R, log: Arc<Mutex<fs::File>>, app: AppHandle) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            if let Ok(mut file) = log.lock() { let _ = writeln!(file, "{line}"); }
            let _ = app.emit("server-log", &line);
        }
    })
}

fn metro_ready(http: &Client) -> bool {
    http.get(format!("http://127.0.0.1:{PORT}/status")).send()
        .and_then(|r| r.error_for_status()).and_then(|r| r.text())
        .is_ok_and(|s| s.trim() == "packager-status:running")
}

fn verify_ios_manifest(http: &Client, url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| e.to_string())?;
    let mut manifest = reqwest::Url::parse(&format!("http://127.0.0.1:{PORT}/")).map_err(|e| e.to_string())?;
    manifest.set_path(parsed.path());
    let response = http.get(manifest)
        .header("expo-platform", "ios")
        .header("expo-protocol-version", "0")
        .header("accept", "application/expo+json, application/json")
        .send().map_err(|e| e.to_string())?;
    let status = response.status();
    let body = response.text().map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("iOS Manifest HTTP {status}: {}", body.chars().take(600).collect::<String>()));
    }
    let data: Value = serde_json::from_str(&body).map_err(|e| format!("iOS Manifest JSON 无效：{e}"))?;
    if data["launchAsset"]["url"].as_str().is_none() {
        return Err("iOS Manifest 缺少 launchAsset.url".into());
    }
    Ok(())
}

fn discover_qr(runtime: &node_runtime::Runtime, project: &Path, dev_client: bool) -> Result<String, String> {
    // Resolve the installed SDK 54 CLI, not a separately installed or newer CLI.
    let script = r#"const path = require('path');
const root = path.dirname(require.resolve('expo/package.json'));
const cli = path.dirname(require.resolve('@expo/cli/package.json', {paths:[root]}));
const {UrlCreator} = require(path.join(cli,'build/src/start/server/UrlCreator.js'));
const {expo} = require(path.join(process.cwd(),'app.json'));
const creator = new UrlCreator({hostType:'lan',scheme:expo.scheme},{port:8081});
const url = process.argv[1] === 'dev' ? creator.constructDevClientUrl() : creator.constructUrl({scheme:'exp'});
if (!url) throw new Error('Expo did not resolve a development URL');
console.log(url);"#;
    let output = runtime.node_command().args(["-e", script, if dev_client { "dev" } else { "go" }]).current_dir(project)
        .output().map_err(|e| e.to_string())?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()); }
    let url = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let parsed = reqwest::Url::parse(&url).map_err(|e| e.to_string())?;
    let manifest = if dev_client {
        let inner = parsed.query_pairs().find(|(k,_)| k == "url")
            .ok_or("Expo URI missing manifest URL")?.1;
        reqwest::Url::parse(&inner).map_err(|e| e.to_string())?
    } else {
        if parsed.scheme() != "exp" { return Err("Expo Go URI must use exp://".into()); }
        parsed
    };
    if manifest.host_str().is_none_or(|h| h == "localhost" || h == "127.0.0.1" || h == "::1") {
        return Err("Expo 返回了本机回环地址，手机无法访问".into());
    }
    Ok(url)
}

#[tauri::command]
fn fit_window(window: tauri::WebviewWindow, height: f64) -> Result<(), String> {
    if !height.is_finite() { return Err("Invalid height".into()); }
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    let width = window.inner_size().map_err(|e| e.to_string())?.width as f64 / scale;
    let max_height = window.current_monitor().map_err(|e| e.to_string())?
        .map(|m| m.size().height as f64 / scale - 100.0).unwrap_or(900.0).max(300.0);
    window.set_size(tauri::LogicalSize::new(width, height.max(300.0).min(max_height)))
        .map_err(|e| e.to_string())
}

fn launch_worker(app: AppHandle, state: Arc<Launcher>, restart: bool, dev_client: bool) {
    let result = (|| -> Result<(), String> {
        if restart { stop_child(&state); }
        {
            let mut holder = state.child.lock().map_err(|e| e.to_string())?;
            if let Some(child) = holder.as_mut() {
                if child.try_wait().map_err(|e| e.to_string())?.is_none() {
                    notify(&app, "running", "开发服务已经运行，请点击重启开发服务", None);
                    return Ok(());
                }
            }
            holder.take();
        }
        if std::net::TcpStream::connect(("127.0.0.1", PORT)).is_ok() {
            return Err("8081 端口被其他程序占用，请先关闭占用程序".into());
        }
        notify(&app, "preparing", "正在检查 Node.js 和 npm…", None);
        let runtime = node_runtime::ensure(&app)?;
        let http = client()?;
        let project = prepare_project(&app, &http, &runtime)?;
        notify(&app, "starting", "正在启动 Expo SDK 54 开发服务…", None);

        let log_path = app_directory()?.join("expo.log");
        let logs = Arc::new(Mutex::new(fs::File::create(&log_path).map_err(|e| e.to_string())?));
        let mut child = runtime.node_command();
        child.arg("node_modules/expo/bin/cli")
            .args(["start", if dev_client { "--dev-client" } else { "--go" }, "--port", "8081"])
            .current_dir(&project)
            .env("FORCE_COLOR", "0")
            .stdout(Stdio::piped()).stderr(Stdio::piped())
            .creation_flags(0x08000000);
        if dev_client { child.args(["--host", "lan"]); } else { child.arg("--offline"); }
        let mut child = child.spawn().map_err(|e| format!("Expo 启动失败：{e}"))?;
        let mut readers = Vec::new();
        if let Some(stdout) = child.stdout.take() {
            readers.push(capture_output(stdout, logs.clone(), app.clone()));
        }
        if let Some(stderr) = child.stderr.take() {
            readers.push(capture_output(stderr, logs.clone(), app.clone()));
        }
        {
            let mut holder = state.child.lock().map_err(|e| e.to_string())?;
            *holder = Some(child);
        }
        let qr_http = ClientBuilder::new().no_proxy().timeout(Duration::from_secs(2)).build().map_err(|e| e.to_string())?;
        let deadline = Instant::now() + Duration::from_secs(90);
        while Instant::now() < deadline {
            {
                let mut holder = state.child.lock().map_err(|e| e.to_string())?;
                if let Some(proc) = holder.as_mut() {
                    if let Some(exit) = proc.try_wait().map_err(|e| e.to_string())? {
                        holder.take();
                        for reader in readers.drain(..) { let _ = reader.join(); }
                        let output = fs::read_to_string(&log_path).unwrap_or_default();
                        let detail = output.lines().rev().find(|line| line.contains("CommandError") || line.contains("Error:"))
                            .or_else(|| output.lines().rev().find(|line| !line.trim().is_empty())).unwrap_or("无错误输出");
                        return Err(format!("Expo 进程已退出：{exit}。{}；日志：{}", detail.chars().take(600).collect::<String>(), log_path.display()));
                    }
                } else {
                    return Err("开发服务已停止".into());
                }
            }
            if metro_ready(&qr_http) {
                match discover_qr(&runtime, &project, dev_client) {
                    Ok(url) => {
                        if !dev_client {
                            notify(&app, "starting", "正在验证 iPhone Manifest…", None);
                            let manifest_http = ClientBuilder::new().no_proxy().timeout(Duration::from_secs(30)).build().map_err(|e| e.to_string())?;
                            if let Err(e) = verify_ios_manifest(&manifest_http, &url) {
                                notify(&app, "running", &format!("Metro 已运行，但 iPhone Manifest 验证失败：{e}；日志：{}", log_path.display()), None);
                                return Ok(());
                            }
                        }
                        notify(&app, "ready", "● Expo 开发服务正在运行，可以手机扫码", Some(url));
                    },
                    Err(e) => notify(&app, "running", &format!("Metro 已运行，但链接获取失败：{e}；日志：{}", log_path.display()), None),
                }
                return Ok(());
            }
            thread::sleep(Duration::from_secs(1));
        }
        Err(format!("Metro 启动超时；日志：{}", log_path.display()))
    })();
    if let Err(message) = result {
        notify(&app, "error", &message, None);
        stop_child(&state);
    }
    state.busy.store(false, Ordering::SeqCst);
}

fn start_job(app: AppHandle, restart: bool, dev_client: bool) -> Result<(), String> {
    let state = app.state::<Arc<Launcher>>().inner().clone();
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("已有一个开发服务操作正在运行".into());
    }
    thread::spawn(move || launch_worker(app, state, restart, dev_client));
    Ok(())
}

#[tauri::command]
fn start_server(app: AppHandle, dev_client: bool) -> Result<(), String> { start_job(app, false, dev_client) }

#[tauri::command]
fn restart_server(app: AppHandle, dev_client: bool) -> Result<(), String> { start_job(app, true, dev_client) }

#[tauri::command]
fn get_version() -> String { env!("CARGO_PKG_VERSION").to_owned() }

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
    size: u64,
}
#[derive(Serialize)]
struct Update {
    version: String,
}
struct Candidate {
    version: Version,
    download_url: String,
    sha256: String,
    size: u64,
}

fn newest_release() -> Result<Option<Candidate>, String> {
    let current = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    let releases: Vec<Release> = client()?.get(RELEASES).send()
        .map_err(|e| e.to_string())?.error_for_status()
        .map_err(|e| e.to_string())?.json().map_err(|e| e.to_string())?;
    let mut found: Vec<Candidate> = Vec::new();
    for release in releases {
        if release.draft || release.prerelease { continue; }
        let Ok(version) = Version::parse(release.tag_name.trim_start_matches('v')) else { continue; };
        if version <= current { continue; }
        let filename = format!("JobWoker_{version}_x64.exe");
        let expected = format!("https://github.com/{REPO}/releases/download/{}/{}", release.tag_name, filename);
        if let Some(asset) = release.assets.iter().find(|a| a.name == filename &&
            a.browser_download_url == expected && a.size <= 200_000_000) {
            if let Some(hash) = asset.digest.as_deref().and_then(|s| s.strip_prefix("sha256:")) {
                if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                    found.push(Candidate {
                        version, download_url: expected, sha256: hash.to_ascii_lowercase(), size: asset.size,
                    });
                }
            }
        }
    }
    Ok(found.into_iter().max_by(|a,b| a.version.cmp(&b.version)))
}

#[tauri::command]
async fn check_update() -> Result<Option<Update>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        newest_release().map(|v| v.map(|c| Update{version:c.version.to_string()}))
    }).await.map_err(|e| e.to_string())?
}

#[derive(Serialize, Clone)]
struct DownloadProgress {
    downloaded: u64,
    total: u64,
    message: String,
}

fn download_and_replace(app: AppHandle, version: String) -> Result<(), String> {
    let selected = newest_release()?
        .ok_or("没有找到更新；可能已经是最新版本")?;
    if selected.version.to_string() != version {
        return Err("GitHub 发布版本已变化，请重新检查更新".into());
    }
    let mut response = client()?.get(&selected.download_url).send()
        .map_err(|e| e.to_string())?.error_for_status().map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 65536];
    loop {
        let size = response.read(&mut buffer).map_err(|e| e.to_string())?;
        if size == 0 { break; }
        bytes.extend_from_slice(&buffer[..size]);
        if bytes.len() > 200_000_000 { return Err("更新文件超过安全限制".into()); }
        let _ = app.emit("update-progress", DownloadProgress {
            downloaded: bytes.len() as u64,
            total: selected.size,
            message: format!("正在下载 v{version}（{}%）", if selected.size == 0 { 0 } else {
                (bytes.len() as u64 * 100 / selected.size).min(100)
            }),
        });
    }
    if bytes.len() as u64 != selected.size { return Err("下载文件长度不匹配".into()); }
    if format!("{:x}", Sha256::digest(&bytes)) != selected.sha256 {
        return Err("更新 SHA256 校验失败，已拒绝替换 EXE".into());
    }
    let target = std::env::current_exe().map_err(|e| e.to_string())?;
    let folder = target.parent().ok_or("无法确定 EXE 所在目录")?;
    let stage = folder.join(format!("jobwoker-update-{version}"));
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let staged = stage.join("JobWoker.exe");
    fs::write(&staged, bytes).map_err(|e| e.to_string())?;
    // RAYBURST portable two-phase replacement: the verified new EXE
    // waits for this process to exit, replaces the target, relaunches and cleans.
    let app_state = app.state::<Arc<Launcher>>().inner().clone();
    stop_child(&app_state);
    Command::new(&staged)
        .args(["--replace-portable", &target.to_string_lossy(), &std::process::id().to_string()])
        .spawn().map_err(|e| format!("更新程序启动失败：{e}"))?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn install_update(app: AppHandle, version: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || download_and_replace(app, version))
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_repository() -> Result<(), String> {
    Command::new("cmd")
        .args(["/C", "start", "", "https://github.com/jiaqiaogh/JobWoker"])
        .creation_flags(0x08000000)
        .spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(windows)]
use std::os::windows::process::CommandExt;

fn main() {
    if let Err(e) = portable::prepare() {
        eprintln!("JobWoker portable update error: {e}");
        std::process::exit(1);
    }
    tauri::Builder::default()
        .manage(Arc::new(Launcher::default()))
        .invoke_handler(tauri::generate_handler![
            get_version, start_server, restart_server, check_update, install_update, open_repository, fit_window
        ])
        .run(tauri::generate_context!())
        .expect("JobWoker Windows launcher startup failed");
}
