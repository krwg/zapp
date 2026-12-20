



use std::fs::{self, File};
use std::io::{copy, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use crate::engine::github::{
    asset_download_url, compare_semver, fetch_flowseal_latest, fetch_zapp_latest, FLOWSEAL_REPO,
    ZAPP_REPO,
};
use crate::engine::managed::EngineLayout;
use crate::error::{AppError, AppResult};
use crate::model::{UpdateChannel, UpdateChannelId, UpdateChannelStatus};
use crate::util::now_iso;
use tauri::AppHandle;
#[cfg(desktop)]
use tauri_plugin_updater::UpdaterExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct UpdateOutcome {
    pub channel: UpdateChannel,
    pub layout: Option<EngineLayout>,

    pub restart_required: bool,
}

pub struct UpdateManager {
    channels: Mutex<Vec<UpdateChannel>>,
    app_data: PathBuf,
}

impl UpdateManager {
    pub fn new(channels: Vec<UpdateChannel>, app_data: PathBuf) -> Self {
        Self {
            channels: Mutex::new(channels),
            app_data,
        }
    }

    pub fn list(&self) -> Vec<UpdateChannel> {
        self.channels
            .lock()
            .expect("updates lock")
            .iter()
            .filter(|c| c.id != UpdateChannelId::Strategies)
            .cloned()
            .collect()
    }

    pub fn check_all(&self) -> AppResult<Vec<UpdateChannel>> {
        let flowseal = fetch_flowseal_latest();
        let zapp = fetch_zapp_latest();
        let signed_probe = probe_signed_updater_manifest();
        let mut channels = self.channels.lock().expect("updates lock");
        channels.retain(|c| c.id != UpdateChannelId::Strategies);
        let now = now_iso();

        for channel in channels.iter_mut() {
            channel.last_checked_at = Some(now.clone());
            channel.last_error = None;
            match channel.id {
                UpdateChannelId::Engine | UpdateChannelId::Strategies => match &flowseal {
                    Ok(rel) => {
                        let latest = rel.version().to_string();
                        channel.latest_version = latest.clone();
                        channel.html_url = rel.html_url.clone().or_else(|| {
                            Some(format!(
                                "https://github.com/{FLOWSEAL_REPO}/releases/tag/{}",
                                rel.tag_name
                            ))
                        });
                        channel.release_notes = release_notes_from_github(
                            rel.body.as_deref(),
                            &format!("Flowseal {latest}"),
                        );
                        let missing = channel.current_version == "0.0.0"
                            || channel.current_version == "unknown";
                        channel.status = if missing
                            || compare_semver(&latest, &channel.current_version).is_gt()
                        {
                            UpdateChannelStatus::Available
                        } else {
                            UpdateChannelStatus::UpToDate
                        };
                    }
                    Err(e) => {
                        channel.status = UpdateChannelStatus::Error;
                        channel.last_error = Some(format!(
                            "Update check failed for {FLOWSEAL_REPO}: {e}\n\n\
                             Often rate-limited (GitHub 60 req/h/IP) or offline. Try again later."
                        ));
                        channel.html_url =
                            Some(format!("https://github.com/{FLOWSEAL_REPO}/releases"));
                    }
                },
                UpdateChannelId::Application => match &zapp {
                    Ok(rel) => {
                        let latest = rel.version().to_string();
                        channel.latest_version = latest.clone();
                        channel.html_url = rel.html_url.clone().or_else(|| {
                            Some(format!(
                                "https://github.com/{ZAPP_REPO}/releases/tag/{}",
                                rel.tag_name
                            ))
                        });
                        let mut notes = rel
                            .body
                            .clone()
                            .unwrap_or_else(|| format!("Release {latest} from {ZAPP_REPO}"));
                        match &signed_probe {
                            Ok(Some(manifest_ver)) => {
                                notes.push_str(&format!(
                                    "\n\nSigned updater manifest: latest.json present (v{manifest_ver})."
                                ));
                            }
                            Ok(None) => {
                                notes.push_str(
                                    "\n\nSigned updater: latest.json not published yet — install uses GitHub asset + SHA256.",
                                );
                            }
                            Err(e) => {
                                notes.push_str(&format!(
                                    "\n\nSigned updater probe failed ({e}) — install falls back to GitHub asset + SHA256."
                                ));
                            }
                        }
                        channel.release_notes = notes;
                        channel.status =
                            if compare_semver(&latest, &channel.current_version).is_gt() {
                                UpdateChannelStatus::Available
                            } else {
                                UpdateChannelStatus::UpToDate
                            };
                    }
                    Err(e) => {
                        channel.status = UpdateChannelStatus::Error;
                        channel.last_error = Some(format!(
                            "Update check failed for {ZAPP_REPO}: {e}\n\n\
                             Often rate-limited (GitHub 60 req/h/IP) or offline. Try again later."
                        ));
                        channel.html_url = Some(format!("https://github.com/{ZAPP_REPO}/releases"));
                    }
                },
            }
        }

        
        Ok(channels
            .iter()
            .filter(|c| c.id != UpdateChannelId::Strategies)
            .cloned()
            .collect())
    }

    pub fn update_channel(
        &self,
        id: UpdateChannelId,
        app: Option<&AppHandle>,
    ) -> AppResult<UpdateOutcome> {
        match id {
            UpdateChannelId::Engine | UpdateChannelId::Strategies => {
                self.update_flowseal_pack(UpdateChannelId::Engine)
            }
            UpdateChannelId::Application => self.update_application(app),
        }
    }

    pub fn mark_downloading(&self, id: UpdateChannelId) -> AppResult<()> {
        let mut channels = self.channels.lock().unwrap_or_else(|e| e.into_inner());
        let channel = channels
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| AppError::from("Update channel not found"))?;
        if channel.status == UpdateChannelStatus::UpToDate {
            return Ok(());
        }
        channel.status = UpdateChannelStatus::Downloading;
        channel.download_progress = Some(0);
        Ok(())
    }

    pub fn mark_error(&self, id: UpdateChannelId, message: String) {
        let mut channels = self.channels.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(channel) = channels.iter_mut().find(|c| c.id == id) {
            channel.status = UpdateChannelStatus::Error;
            channel.download_progress = None;
            channel.last_error = Some(message);
            if channel.html_url.is_none() {
                channel.html_url = Some(match id {
                    UpdateChannelId::Application => {
                        format!("https://github.com/{ZAPP_REPO}/releases")
                    }
                    UpdateChannelId::Engine | UpdateChannelId::Strategies => {
                        format!("https://github.com/{FLOWSEAL_REPO}/releases")
                    }
                });
            }
        }
    }


    pub fn ensure_engine_installed(
        &self,
        current: &EngineLayout,
    ) -> AppResult<Option<EngineLayout>> {
        let _ = crate::engine::pack::ensure_flowseal_sidecars(&current.root);
        if current.is_installed() && crate::engine::pack::pack_payloads_present(&current.root) {
            return Ok(None);
        }

        log::warn!(
            "engine pack incomplete at {} — forcing Flowseal install",
            current.root.display()
        );

        {
            let mut channels = self.channels.lock().expect("updates lock");
            if let Some(channel) = channels
                .iter_mut()
                .find(|c| c.id == UpdateChannelId::Engine)
            {
                channel.status = UpdateChannelStatus::Available;
                if channel.current_version == "0.0.0" || channel.current_version == "unknown" {
                    channel.latest_version = "pending".into();
                }
            }
        }

        let outcome = self.update_flowseal_pack(UpdateChannelId::Engine)?;
        Ok(outcome.layout)
    }


    pub fn auto_install_available(&self, app: Option<&AppHandle>) -> AppResult<Vec<UpdateOutcome>> {
        
        
        let pending: Vec<UpdateChannelId> = self
            .list()
            .into_iter()
            .filter(|c| {
                c.status == UpdateChannelStatus::Available
                    && matches!(c.id, UpdateChannelId::Application)
            })
            .map(|c| c.id)
            .collect();

        let mut outcomes = Vec::new();
        for id in pending {
            outcomes.push(self.update_channel(id, app)?);
        }
        Ok(outcomes)
    }

    fn update_flowseal_pack(&self, id: UpdateChannelId) -> AppResult<UpdateOutcome> {
        {
            let mut channels = self.channels.lock().expect("updates lock");
            let channel = channels
                .iter_mut()
                .find(|c| c.id == id)
                .ok_or_else(|| AppError::from("Update channel not found"))?;
            if channel.status == UpdateChannelStatus::UpToDate {
                return Ok(UpdateOutcome {
                    channel: channel.clone(),
                    layout: None,
                    restart_required: false,
                });
            }
            channel.status = UpdateChannelStatus::Downloading;
            channel.download_progress = Some(0);
        }

        let release = fetch_flowseal_latest().map_err(|e| {
            self.mark_error(id, e.to_string());
            e
        })?;
        let asset = release
            .preferred_zip_asset()
            .ok_or_else(|| AppError::from("No zip asset in Flowseal release"))?
            .clone();
        let version = release.version().to_string();
        let release_notes = release_notes_from_github(
            release.body.as_deref(),
            &format!("Flowseal {version}"),
        );
        let release_url = release.html_url.clone().or_else(|| {
            Some(format!(
                "https://github.com/{FLOWSEAL_REPO}/releases/tag/{}",
                release.tag_name
            ))
        });

        let downloads = self.app_data.join("downloads");
        fs::create_dir_all(&downloads).map_err(|e| AppError::from(e.to_string()))?;
        let archive_path = downloads.join(&asset.name);

        let expected = crate::engine::integrity::expected_asset_sha256(
            &asset,
            release.body.as_deref(),
        )
        .map_err(|e| {
            self.mark_error(id, e.to_string());
            e
        })?;

        download_with_progress(&asset_download_url(&asset), &archive_path, |pct| {
            let mut channels = self.channels.lock().expect("updates lock");
            if let Some(channel) = channels.iter_mut().find(|c| c.id == id) {
                channel.download_progress = Some(pct);
                channel.status = UpdateChannelStatus::Downloading;
                channel.last_error = None;
            }
        })
        .map_err(|e| {
            self.mark_error(id, e.to_string());
            e
        })?;

        if let Err(e) = crate::engine::integrity::verify_file_sha256(&archive_path, &expected) {
            self.mark_error(id, e.to_string());
            return Err(e);
        }

        self.install_flowseal_zip(
            &archive_path,
            Some(version),
            id,
            Some(release_notes),
            release_url,
        )
    }


    pub fn import_engine_zip(&self, archive: &Path) -> AppResult<UpdateOutcome> {
        {
            let mut channels = self.channels.lock().expect("updates lock");
            for channel in channels.iter_mut() {
                if matches!(
                    channel.id,
                    UpdateChannelId::Engine | UpdateChannelId::Strategies
                ) {
                    channel.status = UpdateChannelStatus::Installing;
                    channel.download_progress = Some(100);
                }
            }
        }
        if let Some(expected) = sidecar_sha256(archive) {
            if let Err(e) = crate::engine::integrity::verify_file_sha256(archive, &expected) {
                self.mark_error(UpdateChannelId::Engine, e.to_string());
                self.mark_error(UpdateChannelId::Strategies, e.to_string());
                return Err(e);
            }
        }
        self.install_flowseal_zip(archive, None, UpdateChannelId::Engine, None, None)
    }

    fn install_flowseal_zip(
        &self,
        archive_path: &Path,
        version_hint: Option<String>,
        id: UpdateChannelId,
        release_notes: Option<String>,
        release_url: Option<String>,
    ) -> AppResult<UpdateOutcome> {
        if let Err(e) = crate::engine::integrity::verify_zip_sanity(archive_path) {
            self.mark_error(id, e.to_string());
            return Err(e);
        }

        {
            let mut channels = self.channels.lock().expect("updates lock");
            if let Some(channel) = channels.iter_mut().find(|c| c.id == id) {
                channel.status = UpdateChannelStatus::Installing;
                channel.download_progress = Some(100);
            }
        }

        let staging_key = version_hint
            .clone()
            .unwrap_or_else(|| format!("import-{}", crate::util::now_iso().replace(':', "-")));
        let staging = self
            .app_data
            .join("downloads")
            .join("engine-staging")
            .join(&staging_key);
        if staging.exists() {
            fs::remove_dir_all(&staging).map_err(|e| AppError::from(e.to_string()))?;
        }
        fs::create_dir_all(&staging).map_err(|e| AppError::from(e.to_string()))?;
        if let Err(e) = extract_zip(archive_path, &staging) {
            self.mark_error(id, e.to_string());
            return Err(e);
        }

        let nested = match normalize_extracted_pack(&staging) {
            Ok(path) => path,
            Err(e) => {
                self.mark_error(id, e.to_string());
                return Err(e);
            }
        };
        let staged_root = match flatten_pack_to_version_dir(&staging, &nested) {
            Ok(path) => path,
            Err(e) => {
                self.mark_error(id, e.to_string());
                return Err(e);
            }
        };
        if let Err(e) = crate::engine::pack::ensure_flowseal_sidecars(&staged_root) {
            self.mark_error(id, e.to_string());
            return Err(e);
        }
        if !crate::engine::pack::pack_payloads_present(&staged_root) {
            let err = AppError::from(
                "Engine pack installed but bin/*.bin payloads are missing — re-download Engine",
            );
            self.mark_error(id, err.to_string());
            return Err(err);
        }

        let version = version_hint.unwrap_or_else(|| {
            crate::engine::discover::read_local_version(&staged_root)
        });

        let layout_root = match crate::helper::helper_install_engine(
            &self.app_data,
            &version,
            &staged_root,
        ) {
            Ok(dest) => {
                log::info!(
                    "engine installed to ProgramData via elevated helper: {}",
                    dest.display()
                );
                let _ = fs::remove_dir_all(&staging);
                dest
            }
            Err(e) => {
                log::warn!(
                    "elevated ProgramData install unavailable ({}); falling back to AppData",
                    e.log_line()
                );
                let dest = self.app_data.join("engine").join(&version);
                if dest.exists() {
                    fs::remove_dir_all(&dest).map_err(|err| AppError::from(err.to_string()))?;
                }
                copy_dir_recursive(&staged_root, &dest)?;
                let _ = fs::remove_dir_all(&staging);
                link_engine_current_near(&dest)?;
                dest
            }
        };

        if let Some(parent) = layout_root.parent() {
            crate::engine::pack::cleanup_old_engine_packs(parent, 2);
        }
        crate::engine::pack::cleanup_old_engine_packs(&self.app_data.join("engine"), 2);
        let layout = EngineLayout::from_pack(layout_root);
        let notes = release_notes.unwrap_or_else(|| {
            release_notes_from_github(None, &format!("Flowseal {version}"))
        });
        let url = release_url.or_else(|| {
            Some(format!(
                "https://github.com/{FLOWSEAL_REPO}/releases/tag/{version}"
            ))
        });

        let mut channels = self.channels.lock().expect("updates lock");
        for channel in channels.iter_mut() {
            if matches!(
                channel.id,
                UpdateChannelId::Engine | UpdateChannelId::Strategies
            ) {
                channel.status = UpdateChannelStatus::UpToDate;
                channel.current_version = version.clone();
                channel.latest_version = version.clone();
                channel.download_progress = None;
                channel.last_checked_at = Some(now_iso());
                channel.last_error = None;
                channel.release_notes = notes.clone();
                channel.html_url = url.clone();
            }
        }

        let channel = channels
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or_else(|| AppError::from("Update channel not found"))?;

        Ok(UpdateOutcome {
            channel,
            layout: Some(layout),
            restart_required: false,
        })
    }

    fn update_application(&self, app: Option<&AppHandle>) -> AppResult<UpdateOutcome> {
        {
            let mut channels = self.channels.lock().expect("updates lock");
            let channel = channels
                .iter_mut()
                .find(|c| c.id == UpdateChannelId::Application)
                .ok_or_else(|| AppError::from("Update channel not found"))?;
            if channel.status == UpdateChannelStatus::UpToDate {
                return Ok(UpdateOutcome {
                    channel: channel.clone(),
                    layout: None,
                    restart_required: false,
                });
            }
            channel.status = UpdateChannelStatus::Downloading;
            channel.download_progress = Some(0);
        }


        if let Some(handle) = app {
            match try_plugin_app_update(handle, self) {
                Ok(Some(outcome)) => return Ok(outcome),
                Ok(None) => log::info!("plugin updater: no signed update — falling back to GitHub installer"),
                Err(e) => log::warn!("plugin updater failed, falling back: {e}"),
            }
        }

        let release = fetch_zapp_latest()?;
        let asset = release
            .preferred_app_asset()
            .ok_or_else(|| {
                AppError::from(
                    "No installer asset in krwg/zapp release (.msi / .exe / .zip)",
                )
            })?
            .clone();
        let version = release.version().to_string();

        let downloads = self.app_data.join("downloads");
        fs::create_dir_all(&downloads).map_err(|e| AppError::from(e.to_string()))?;
        let dest = downloads.join(&asset.name);

        download_with_progress(&asset_download_url(&asset), &dest, |pct| {
            let mut channels = self.channels.lock().expect("updates lock");
            if let Some(channel) = channels
                .iter_mut()
                .find(|c| c.id == UpdateChannelId::Application)
            {
                channel.download_progress = Some(pct);
                channel.status = UpdateChannelStatus::Downloading;
            }
        })?;

        let expected = match crate::engine::integrity::expected_app_sha256(
            &asset,
            release.body.as_deref(),
        ) {
            Ok(h) => h,
            Err(e) => {
                self.mark_error(UpdateChannelId::Application, e.to_string());
                return Err(e);
            }
        };
        if let Err(e) = crate::engine::integrity::verify_file_sha256(&dest, &expected) {
            self.mark_error(UpdateChannelId::Application, e.to_string());
            return Err(e);
        }

        {
            let mut channels = self.channels.lock().expect("updates lock");
            if let Some(channel) = channels
                .iter_mut()
                .find(|c| c.id == UpdateChannelId::Application)
            {
                channel.status = UpdateChannelStatus::Installing;
                channel.download_progress = Some(100);
            }
        }

        if let Err(err) = launch_app_installer(&dest) {
            let mut channels = self.channels.lock().expect("updates lock");
            if let Some(channel) = channels
                .iter_mut()
                .find(|c| c.id == UpdateChannelId::Application)
            {
                channel.status = UpdateChannelStatus::Available;
                channel.download_progress = None;
            }
            return Err(err);
        }

        let mut channels = self.channels.lock().expect("updates lock");
        let channel = channels
            .iter_mut()
            .find(|c| c.id == UpdateChannelId::Application)
            .ok_or_else(|| AppError::from("Update channel not found"))?;

        channel.latest_version = version.clone();
        channel.release_notes = format!(
            "Installer launched ({}). Confirm UAC / finish setup, then reopen zapp.",
            asset.name
        );
        channel.download_progress = None;
        channel.last_checked_at = Some(now_iso());
        channel.status = UpdateChannelStatus::Available;

        Ok(UpdateOutcome {
            channel: channel.clone(),
            layout: None,
            restart_required: true,
        })
    }
}

fn link_engine_current_near(root: &Path) -> AppResult<()> {
    let engine_prefix = root
        .parent()
        .ok_or_else(|| AppError::from("engine pack has no parent prefix"))?;
    let current = engine_prefix.join("current");
    let _ = fs::remove_dir_all(&current);
    let _ = fs::remove_file(&current);
    #[cfg(windows)]
    {
        let status = Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                current.to_str().unwrap_or_default(),
                root.to_str().unwrap_or_default(),
            ])
            .status()
            .map_err(|e| AppError::from(e.to_string()))?;
        if !status.success() {

            copy_dir_recursive(root, &current)?;
        }
    }
    #[cfg(not(windows))]
    {
        std::os::unix::fs::symlink(root, &current).map_err(|e| AppError::from(e.to_string()))?;
    }
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> AppResult<()> {
    fs::create_dir_all(dst).map_err(|e| AppError::from(e.to_string()))?;
    for entry in fs::read_dir(src).map_err(|e| AppError::from(e.to_string()))? {
        let entry = entry.map_err(|e| AppError::from(e.to_string()))?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(|e| AppError::from(e.to_string()))?;
        }
    }
    Ok(())
}



#[cfg(windows)]
fn launch_elevated(file: &Path, args: &[String]) -> AppResult<()> {
    let params = args
        .iter()
        .map(|a| {
            if a.chars().any(|c| c.is_whitespace() || c == '"') {
                format!("\"{}\"", a.replace('"', "\\\""))
            } else {
                a.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    let work = file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    match crate::win32::shell_execute_runas(file, &params, &work) {
        Ok(()) => Ok(()),
        Err(crate::win32::ElevateError::Cancelled) => Err(AppError::from(
            "Installer was not started: the UAC prompt was declined.",
        )),
        Err(crate::win32::ElevateError::Failed(msg)) => {
            Err(AppError::from(format!("Failed to launch installer: {msg}")))
        }
    }
}

fn launch_app_installer(path: &Path) -> AppResult<()> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    #[cfg(windows)]
    {
        if name.ends_with(".msi") {
            let msiexec = std::env::var("SystemRoot")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from(r"C:\Windows"))
                .join("System32")
                .join("msiexec.exe");
            return launch_elevated(
                &msiexec,
                &[
                    "/i".into(),
                    path.to_string_lossy().into_owned(),
                    "/qb".into(),
                ],
            );
        }

        if name.ends_with(".exe") {
            return launch_elevated(path, &[]);
        }

        if name.ends_with(".zip") {
            let staging = path
                .parent()
                .unwrap_or(Path::new("."))
                .join("zapp-app-update");
            if staging.exists() {
                let _ = fs::remove_dir_all(&staging);
            }
            fs::create_dir_all(&staging).map_err(|e| AppError::from(e.to_string()))?;
            extract_zip(path, &staging)?;

            let _exe = find_file(&staging, "zapp.exe")
                .ok_or_else(|| AppError::from("zapp.exe not found in release zip"))?;
            let current = std::env::current_exe()
                .map_err(|e| AppError::from(e.to_string()))?;
            let target_dir = current
                .parent()
                .ok_or_else(|| AppError::from("Cannot resolve install directory"))?
                .to_path_buf();

            let script = path
                .parent()
                .unwrap_or(Path::new("."))
                .join("apply-zapp-update.cmd");


            let body = format!(
                "@echo off\r\n\
                 setlocal\r\n\
                 set \"DST={dst}\"\r\n\
                 set \"SRC={src}\"\r\n\
                 :wait_zapp\r\n\
                 tasklist /FI \"IMAGENAME eq zapp.exe\" 2>nul | find /I \"zapp.exe\" >nul\r\n\
                 if not errorlevel 1 (\r\n\
                   timeout /t 1 /nobreak >nul\r\n\
                   goto wait_zapp\r\n\
                 )\r\n\
                 taskkill /F /IM winws2.exe >nul 2>&1\r\n\
                 taskkill /F /IM winws.exe >nul 2>&1\r\n\
                 timeout /t 1 /nobreak >nul\r\n\
                 xcopy /y /e /i \"%SRC%\\*\" \"%DST%\\\"\r\n\
                 if errorlevel 1 (\r\n\
                   echo zapp update: xcopy failed\r\n\
                   exit /b 1\r\n\
                 )\r\n\
                 start \"\" \"%DST%\\zapp.exe\"\r\n\
                 del \"%~f0\"\r\n",
                src = staging.display(),
                dst = target_dir.display(),
            );
            fs::write(&script, body).map_err(|e| AppError::from(e.to_string()))?;

            return launch_elevated(&script, &[]);
        }
    }

    #[cfg(not(windows))]
    {
        let _ = path;
        return Err(AppError::from("Application auto-update is Windows-only for now"));
    }

    Err(AppError::from(format!(
        "Unsupported application asset: {name}"
    )))
}


fn release_notes_from_github(body: Option<&str>, fallback_title: &str) -> String {
    match body.map(str::trim).filter(|s| !s.is_empty()) {
        Some(notes) => notes.to_string(),
        None => format!(
            "{fallback_title}\n\nNo release notes were published for this tag on GitHub."
        ),
    }
}

fn probe_signed_updater_manifest() -> AppResult<Option<String>> {
    let url = "https://github.com/krwg/zapp/releases/latest/download/latest.json";
    let client = reqwest::blocking::Client::builder()
        .user_agent("zapp/0.2 (+https://github.com/krwg/zapp)")
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|e| AppError::from(e.to_string()))?;
    let res = client
        .get(url)
        .send()
        .map_err(|e| AppError::from(e.to_string()))?;
    if res.status().as_u16() == 404 {
        return Ok(None);
    }
    if !res.status().is_success() {
        return Err(AppError::from(format!(
            "latest.json HTTP {}",
            res.status()
        )));
    }
    let body: serde_json::Value = res.json().map_err(|e| AppError::from(e.to_string()))?;
    let version = body
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .trim_start_matches('v')
        .to_string();
    if version.is_empty() {
        return Ok(None);
    }
    let platforms = body.get("platforms").and_then(|p| p.as_object());
    let win = platforms.and_then(|p| p.get("windows-x86_64"));
    let has_sig = win
        .and_then(|w| w.get("signature"))
        .and_then(|s| s.as_str())
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    let has_url = win
        .and_then(|w| w.get("url"))
        .and_then(|s| s.as_str())
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    if has_sig && has_url {
        Ok(Some(version))
    } else {
        Ok(None)
    }
}


#[cfg(desktop)]
fn try_plugin_app_update(
    app: &AppHandle,
    manager: &UpdateManager,
) -> AppResult<Option<UpdateOutcome>> {
    let result = tauri::async_runtime::block_on(async {
        let updater = app
            .updater_builder()
            .build()
            .map_err(|e| AppError::from(format!("updater build: {e}")))?;
        match updater.check().await {
            Ok(Some(update)) => {
                {
                    let mut channels = manager.channels.lock().expect("updates lock");
                    if let Some(channel) = channels
                        .iter_mut()
                        .find(|c| c.id == UpdateChannelId::Application)
                    {
                        channel.status = UpdateChannelStatus::Downloading;
                        channel.latest_version = update.version.clone();
                        if let Some(notes) = update.body.clone() {
                            channel.release_notes = notes;
                        }
                    }
                }
                update
                    .download_and_install(
                        |chunk, total| {
                            let pct = total
                                .filter(|t| *t > 0)
                                .map(|t| ((chunk as f64 / t as f64) * 100.0) as u8)
                                .unwrap_or(0);
                            let mut channels = manager.channels.lock().expect("updates lock");
                            if let Some(channel) = channels
                                .iter_mut()
                                .find(|c| c.id == UpdateChannelId::Application)
                            {
                                channel.download_progress = Some(u32::from(pct.min(99)));
                                channel.status = UpdateChannelStatus::Downloading;
                            }
                        },
                        || {
                            let mut channels = manager.channels.lock().expect("updates lock");
                            if let Some(channel) = channels
                                .iter_mut()
                                .find(|c| c.id == UpdateChannelId::Application)
                            {
                                channel.status = UpdateChannelStatus::Installing;
                                channel.download_progress = Some(100);
                            }
                        },
                    )
                    .await
                    .map_err(|e| AppError::from(format!("updater install: {e}")))?;

                let mut channels = manager.channels.lock().expect("updates lock");
                let channel = channels
                    .iter_mut()
                    .find(|c| c.id == UpdateChannelId::Application)
                    .ok_or_else(|| AppError::from("Update channel not found"))?;
                channel.download_progress = None;
                channel.last_checked_at = Some(now_iso());
                channel.status = UpdateChannelStatus::Available;
                channel.release_notes = format!(
                    "Signed updater applied ({}). zapp will restart.",
                    channel.latest_version
                );
                Ok(Some(UpdateOutcome {
                    channel: channel.clone(),
                    layout: None,
                    restart_required: true,
                }))
            }
            Ok(None) => Ok(None),
            Err(e) => {
                let msg = e.to_string();

                if msg.contains("404")
                    || msg.contains("Not Found")
                    || msg.contains("error sending request")
                    || msg.contains("timed out")
                {
                    log::info!("plugin updater unavailable: {msg}");
                    return Ok(None);
                }
                Err(AppError::from(format!("updater check: {msg}")))
            }
        }
    })?;
    Ok(result)
}

#[cfg(not(desktop))]
fn try_plugin_app_update(
    _app: &AppHandle,
    _manager: &UpdateManager,
) -> AppResult<Option<UpdateOutcome>> {
    Ok(None)
}

fn find_file(root: &Path, name: &str) -> Option<PathBuf> {
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
            {
                return Some(path);
            }
        }
    }
    None
}

fn download_with_progress(
    url: &str,
    dest: &Path,
    mut on_progress: impl FnMut(u32),
) -> AppResult<()> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("zapp/0.2")
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| AppError::from(e.to_string()))?;

    let mut response = client
        .get(url)
        .send()
        .map_err(|e| AppError::from(format!("Download failed: {e}")))?;

    if !response.status().is_success() {
        return Err(AppError::from(format!(
            "Download HTTP {}",
            response.status()
        )));
    }

    let total = response.content_length().unwrap_or(0);
    let mut file = File::create(dest).map_err(|e| AppError::from(e.to_string()))?;
    let mut downloaded: u64 = 0;
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let n = {
            use std::io::Read;
            response
                .read(&mut buffer)
                .map_err(|e| AppError::from(e.to_string()))?
        };
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n])
            .map_err(|e| AppError::from(e.to_string()))?;
        downloaded += n as u64;
        if total > 0 {
            on_progress(((downloaded * 100) / total).min(99) as u32);
        } else {
            on_progress(((downloaded / (256 * 1024)) % 90 + 5) as u32);
        }
    }

    on_progress(100);
    Ok(())
}

fn extract_zip(archive: &Path, dest: &Path) -> AppResult<()> {
    let file = File::open(archive).map_err(|e| AppError::from(e.to_string()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| AppError::from(e.to_string()))?;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| AppError::from(e.to_string()))?;
        let outpath = match file.enclosed_name() {
            Some(path) => dest.join(path),
            None => continue,
        };

        if file.name().ends_with('/') {
            fs::create_dir_all(&outpath).map_err(|e| AppError::from(e.to_string()))?;
        } else {
            if let Some(parent) = outpath.parent() {
                fs::create_dir_all(parent).map_err(|e| AppError::from(e.to_string()))?;
            }
            let mut outfile = File::create(&outpath).map_err(|e| AppError::from(e.to_string()))?;
            copy(&mut file, &mut outfile).map_err(|e| AppError::from(e.to_string()))?;
        }
    }

    thread::sleep(Duration::from_millis(100));
    Ok(())
}

fn normalize_extracted_pack(dest: &Path) -> AppResult<PathBuf> {
    if crate::engine::pack::is_engine_pack(dest) {
        return Ok(dest.to_path_buf());
    }

    let entries: Vec<_> = fs::read_dir(dest)
        .map_err(|e| AppError::from(e.to_string()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();

    for entry in &entries {
        if crate::engine::pack::is_engine_pack(entry) {
            return Ok(entry.clone());
        }
    }

    Err(AppError::from(
        "Extracted archive does not contain bin/winws2.exe or bin/winws.exe",
    ))
}


fn flatten_pack_to_version_dir(dest: &Path, nested: &Path) -> AppResult<PathBuf> {
    if nested == dest {
        return Ok(dest.to_path_buf());
    }

    let entries: Vec<_> = fs::read_dir(nested)
        .map_err(|e| AppError::from(e.to_string()))?
        .flatten()
        .map(|e| e.path())
        .collect();

    for entry in entries {
        let name = entry
            .file_name()
            .ok_or_else(|| AppError::from("Invalid pack entry"))?;
        let target = dest.join(name);
        if target.exists() {
            if target.is_dir() {
                let _ = fs::remove_dir_all(&target);
            } else {
                let _ = fs::remove_file(&target);
            }
        }
        if fs::rename(&entry, &target).is_err() {
            if entry.is_dir() {
                copy_dir_recursive(&entry, &target)?;
                let _ = fs::remove_dir_all(&entry);
            } else {
                fs::copy(&entry, &target).map_err(|e| AppError::from(e.to_string()))?;
                let _ = fs::remove_file(&entry);
            }
        }
    }

    let _ = fs::remove_dir_all(nested);

    if crate::engine::pack::resolve_engine_binary(dest).is_none() {
        return Err(AppError::from(
            "Flattened engine pack is missing bin/winws2.exe or bin/winws.exe",
        ));
    }

    Ok(dest.to_path_buf())
}

fn sidecar_sha256(archive: &Path) -> Option<String> {
    let mut candidates = Vec::new();
    if let Some(name) = archive.file_name().and_then(|s| s.to_str()) {
        candidates.push(archive.with_file_name(format!("{name}.sha256")));
        candidates.push(archive.with_extension("sha256"));
    }
    for path in candidates {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let first = text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty() && !line.starts_with('#'))?;
        let token = first.split_whitespace().next().unwrap_or(first);
        if let Some(hex) = crate::engine::integrity::parse_sha256_digest(token) {
            return Some(hex);
        }
    }
    None
}
