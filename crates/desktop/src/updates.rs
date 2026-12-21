//! Desktop updater: channel/status persistence, GitHub Release checks,
//! download, checksum verification and install.
//!
//! Extracted from the desktop root; the Tauri commands stay the same, they are
//! just registered through `updates::` in the handler table.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Settings window: the current updater state (channel, phase, typed error).
#[derive(Debug, PartialEq)]
pub(crate) struct Release {
    pub(crate) version: String,
    pub(crate) url: String,
    pub(crate) macos_zip: Option<String>,
    pub(crate) windows_setup: Option<String>,
    pub(crate) linux_tar: Option<String>,
    pub(crate) linux_deb_amd64: Option<String>,
    pub(crate) linux_deb_arm64: Option<String>,
    pub(crate) checksums: Option<String>,
    pub(crate) signature: Option<String>,
    pub(crate) public_key: Option<String>,
}
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdatePlatform {
    Macos,
    Windows,
    Linux,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateAssetKind {
    MacosZip,
    WindowsSetup,
    LinuxTar,
    LinuxDeb,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UpdateAsset {
    pub(crate) kind: UpdateAssetKind,
    pub(crate) url: String,
    pub(crate) name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateChannel {
    Stable,
    Beta,
    Nightly,
}

pub(crate) fn channel_path(home: &Path) -> PathBuf {
    home.join("desktop-update-channel")
}

/// Durable unlock for the prerelease Nightly channel. Unlocking is a separate
/// operator decision (five clicks on Current version -> warning confirmation)
/// and survives restarts; a nightly file without the marker stays locked.
pub(crate) fn nightly_unlock_path(home: &Path) -> PathBuf {
    home.join("desktop-update-nightly-unlocked")
}

pub(crate) fn nightly_unlocked(home: &Path) -> bool {
    std::fs::read_to_string(nightly_unlock_path(home))
        .ok()
        .is_some_and(|value| value.trim() == "1")
}

pub(crate) fn unlock_nightly(home: &Path) -> Result<(), String> {
    std::fs::write(nightly_unlock_path(home), "1\n").map_err(|error| error.to_string())
}

pub(crate) fn load_update_channel(home: &Path) -> UpdateChannel {
    match std::fs::read_to_string(channel_path(home)) {
        Ok(value) if value.trim() == "beta" => UpdateChannel::Beta,
        Ok(value) if value.trim() == "nightly" && nightly_unlocked(home) => UpdateChannel::Nightly,
        _ => UpdateChannel::Stable,
    }
}

pub(crate) fn save_update_channel(home: &Path, channel: UpdateChannel) -> Result<(), String> {
    let value = match channel {
        UpdateChannel::Stable => "stable",
        UpdateChannel::Beta => "beta",
        UpdateChannel::Nightly => {
            if !nightly_unlocked(home) {
                return Err(crate::error_nightly_locked(crate::ui_lang()));
            }
            "nightly"
        }
    };
    std::fs::write(channel_path(home), format!("{value}\n")).map_err(|error| error.to_string())
}

/// Durable updater state read by the Settings window. `errorKind` is a small
/// closed set (`network`, `disk`, `checksum`, `signature`, `asset`, `install`, `other`) so
/// the UI can tell "offline" from "no space" without parsing prose.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateStatus {
    pub(crate) channel: String,
    pub(crate) phase: String,
    #[serde(default)]
    pub(crate) version: Option<String>,
    #[serde(default)]
    pub(crate) detail: String,
    #[serde(default)]
    pub(crate) error_kind: Option<String>,
    #[serde(default)]
    pub(crate) updated_at: String,
    /// Nightly channel unlock (Desktop only; persisted next to the channel).
    #[serde(default)]
    pub(crate) unlocked: bool,
}

impl Default for UpdateStatus {
    fn default() -> Self {
        Self {
            channel: "stable".to_owned(),
            phase: "idle".to_owned(),
            version: None,
            detail: crate::update_not_checked(crate::ui_lang()).to_owned(),
            error_kind: None,
            updated_at: String::new(),
            unlocked: false,
        }
    }
}

pub(crate) fn update_status_path(home: &Path) -> PathBuf {
    home.join("desktop-update-state.json")
}

pub(crate) fn load_update_status(home: &Path) -> UpdateStatus {
    let mut status = std::fs::read_to_string(update_status_path(home))
        .ok()
        .and_then(|text| serde_json::from_str::<UpdateStatus>(&text).ok())
        .unwrap_or_default();
    // The channel file is the source of truth (the tray writes it too).
    status.unlocked = nightly_unlocked(home);
    status.channel = match load_update_channel(home) {
        UpdateChannel::Stable => "stable".to_owned(),
        UpdateChannel::Beta => "beta".to_owned(),
        UpdateChannel::Nightly => "nightly".to_owned(),
    };
    status
}

pub(crate) fn save_update_status(home: &Path, status: &UpdateStatus) -> Result<(), String> {
    let encoded = serde_json::to_vec_pretty(status).map_err(|error| error.to_string())?;
    std::fs::write(update_status_path(home), encoded).map_err(|error| error.to_string())
}

pub(crate) fn stamp_update_status(
    home: &Path,
    phase: &str,
    version: Option<String>,
    detail: impl Into<String>,
) -> UpdateStatus {
    let mut status = load_update_status(home);
    status.phase = phase.to_owned();
    status.version = version;
    status.detail = detail.into();
    status.error_kind = None;
    status.updated_at = jiff::Timestamp::now().to_string();
    let _ = save_update_status(home, &status);
    status
}

pub(crate) fn fail_update_status(home: &Path, message: &str) -> UpdateStatus {
    let mut status = load_update_status(home);
    status.phase = "error".to_owned();
    status.error_kind = Some(classify_update_error(message).to_owned());
    status.detail = message.to_owned();
    status.updated_at = jiff::Timestamp::now().to_string();
    let _ = save_update_status(home, &status);
    status
}

/// Maps updater failures onto the small set the Settings window renders.
pub(crate) fn classify_update_error(message: &str) -> &'static str {
    let lower = message.to_ascii_lowercase();
    if lower.contains("signature") {
        "signature"
    } else if lower.contains("checksum") {
        "checksum"
    } else if lower.contains("disk space") || lower.contains("no space") {
        "disk"
    } else if lower.contains("no macos zip")
        || lower.contains("no windows setup")
        || lower.contains("no linux desktop")
        || lower.contains("no sha256sums")
        || lower.contains("not listed in sha256sums")
        || lower.contains("no downloaded .app")
        || lower.contains("no downloaded windows installer")
        || lower.contains("no downloaded linux")
    {
        "asset"
    } else if lower.contains("curl")
        || lower.contains("http")
        || lower.contains("download failed")
        || lower.contains("network")
        || lower.contains("timed out")
        || lower.contains("github api")
    {
        "network"
    } else if lower.contains("install")
        || lower.contains("app bundle")
        || lower.contains("spawn updater")
        || lower.contains("not writable")
        || lower.contains("xdg-open")
    {
        "install"
    } else {
        "other"
    }
}

/// Free bytes from `df -k` (the macOS column is 1024-byte blocks); used as a
/// cheap preflight so a full disk becomes a typed error, not a truncated zip.
#[cfg(not(target_os = "windows"))]
pub(crate) fn available_disk_bytes(path: &Path) -> Option<u64> {
    let output = Command::new("df").args(["-k"]).arg(path).output().ok()?;
    if !output.status.success() {
        return None;
    }
    parse_df_available(&String::from_utf8_lossy(&output.stdout))
}

/// Windows has no `df`; ask PowerShell for the free space of the drive that
/// holds `path`. A failure is non-fatal (download proceeds and disk errors are
/// still reported by the download itself).
#[cfg(target_os = "windows")]
pub(crate) fn available_disk_bytes(path: &Path) -> Option<u64> {
    let escaped = path.display().to_string().replace('\'', "''");
    let script =
        format!("$p = Get-Item -LiteralPath '{escaped}'; (Get-PSDrive -Name $p.PSDrive.Name).Free");
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<u64>()
        .ok()
}

#[cfg(any(not(target_os = "windows"), test))]
pub(crate) fn parse_df_available(text: &str) -> Option<u64> {
    let line = text.lines().nth(1)?;
    let available = line.split_whitespace().nth(3)?;
    available.parse::<u64>().ok().map(|blocks| blocks * 1024)
}

const UPDATE_MIN_FREE_BYTES: u64 = 250 * 1024 * 1024;

pub(crate) fn check_with_status(home: &Path) -> Result<Option<Release>, String> {
    let lang = crate::ui_lang();
    stamp_update_status(home, "checking", None, crate::update_checking(lang));
    match check_for_updates(load_update_channel(home)) {
        Ok(Some(release)) => {
            stamp_update_status(
                home,
                "available",
                Some(release.version.clone()),
                crate::update_available(lang, &release.version),
            );
            Ok(Some(release))
        }
        Ok(None) => {
            stamp_update_status(
                home,
                "idle",
                None,
                crate::update_latest(lang, env!("CARGO_PKG_VERSION")),
            );
            Ok(None)
        }
        Err(error) => {
            fail_update_status(home, &error);
            Err(error)
        }
    }
}

pub(crate) fn download_with_status(home: &Path, release: &Release) -> Result<PathBuf, String> {
    let lang = crate::ui_lang();
    if let Some(free) = available_disk_bytes(home)
        && free < UPDATE_MIN_FREE_BYTES
    {
        let error = format!(
            "disk space: only {} MiB free, need at least {} MiB",
            free / (1024 * 1024),
            UPDATE_MIN_FREE_BYTES / (1024 * 1024)
        );
        fail_update_status(home, &error);
        return Err(error);
    }
    stamp_update_status(
        home,
        "downloading",
        Some(release.version.clone()),
        crate::update_downloading(lang, &release.version),
    );
    match download_update(home, release) {
        Ok(path) => {
            stamp_update_status(
                home,
                "ready",
                Some(release.version.clone()),
                crate::update_downloaded(lang, &release.version),
            );
            Ok(path)
        }
        Err(error) => {
            fail_update_status(home, &error);
            Err(error)
        }
    }
}

pub(crate) fn install_with_status(home: &Path) -> Result<PathBuf, String> {
    let lang = crate::ui_lang();
    stamp_update_status(home, "installing", None, crate::update_installing(lang));
    match install_downloaded_update(home) {
        Ok(bundle) => {
            stamp_update_status(
                home,
                "installing",
                None,
                crate::update_replacing(lang, &bundle.display().to_string()),
            );
            Ok(bundle)
        }
        Err(error) => {
            fail_update_status(home, &error);
            Err(error)
        }
    }
}

pub(crate) fn fetch_latest_release(channel: UpdateChannel) -> Result<Release, String> {
    let url = match channel {
        UpdateChannel::Stable => {
            "https://api.github.com/repos/maximusmakarov/dark-harness/releases/latest"
        }
        UpdateChannel::Beta | UpdateChannel::Nightly => {
            "https://api.github.com/repos/maximusmakarov/dark-harness/releases?per_page=20"
        }
    };
    let output = Command::new("curl")
        .args(["-fsSL", "-H", "User-Agent: dshr-desktop", url])
        .output()
        .map_err(|error| format!("curl: {error}"))?;
    if !output.status.success() {
        return Err(crate::update_github_error(
            crate::ui_lang(),
            String::from_utf8_lossy(&output.stderr).trim(),
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    match channel {
        UpdateChannel::Stable => {
            parse_release(&text).ok_or_else(|| "invalid release payload".to_owned())
        }
        UpdateChannel::Beta => {
            parse_beta_releases(&text).ok_or_else(|| "no release with assets found".to_owned())
        }
        UpdateChannel::Nightly => {
            parse_nightly_releases(&text).ok_or_else(|| "no nightly release with assets found".to_owned())
        }
    }
}

/// First prerelease with downloadable assets (the Nightly channel).
pub(crate) fn parse_nightly_releases(text: &str) -> Option<Release> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value.as_array()?.iter().find_map(|release| {
        if release["prerelease"].as_bool() != Some(true) {
            return None;
        }
        let assets = release["assets"].as_array()?;
        if assets.is_empty() {
            return None;
        }
        parse_release(&release.to_string())
    })
}

pub(crate) fn parse_beta_releases(text: &str) -> Option<Release> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    value.as_array()?.iter().find_map(|release| {
        let assets = release["assets"].as_array()?;
        if assets.is_empty() {
            return None;
        }
        parse_release(&release.to_string())
    })
}

pub(crate) fn parse_release(text: &str) -> Option<Release> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let tag = value["tag_name"].as_str()?.trim_start_matches('v');
    let url = value["html_url"].as_str()?;
    let mut macos_zip = None;
    let mut windows_setup = None;
    let mut linux_tar = None;
    let mut linux_deb_amd64 = None;
    let mut linux_deb_arm64 = None;
    let mut checksums = None;
    let mut signature = None;
    let mut public_key = None;
    for asset in value["assets"].as_array().into_iter().flatten() {
        let name = asset["name"].as_str().unwrap_or_default();
        let download = asset["browser_download_url"].as_str();
        if name.ends_with("-macos.zip") {
            macos_zip = download.map(ToOwned::to_owned);
        } else if name.ends_with("-setup.exe") {
            windows_setup = download.map(ToOwned::to_owned);
        } else if name.ends_with("-linux-desktop.tar.gz") {
            linux_tar = download.map(ToOwned::to_owned);
        } else if name.ends_with("_amd64.deb") {
            linux_deb_amd64 = download.map(ToOwned::to_owned);
        } else if name.ends_with("_arm64.deb") {
            linux_deb_arm64 = download.map(ToOwned::to_owned);
        } else if name == "SHA256SUMS" {
            checksums = download.map(ToOwned::to_owned);
        } else if name == "SHA256SUMS.sig" {
            signature = download.map(ToOwned::to_owned);
        } else if name == "SHA256SUMS.pub" {
            public_key = download.map(ToOwned::to_owned);
        }
    }
    Some(Release {
        version: tag.to_owned(),
        url: url.to_owned(),
        macos_zip,
        windows_setup,
        linux_tar,
        linux_deb_amd64,
        linux_deb_arm64,
        checksums,
        signature,
        public_key,
    })
}

fn asset_from_url(
    kind: UpdateAssetKind,
    url: Option<&String>,
    label: &str,
) -> Result<UpdateAsset, String> {
    let url = url.ok_or_else(|| format!("release has no {label} asset"))?;
    let name = url
        .rsplit('/')
        .next()
        .filter(|value| !value.is_empty())
        .unwrap_or(label)
        .to_owned();
    Ok(UpdateAsset {
        kind,
        url: url.clone(),
        name,
    })
}

/// Picks the release asset for a platform. Windows installs run the NSIS
/// per-user setup; Linux uses the `.deb` when running from a system location
/// and the portable desktop tarball otherwise.
pub(crate) fn choose_asset(
    release: &Release,
    platform: UpdatePlatform,
    linux_system_install: bool,
    arch: &str,
) -> Result<UpdateAsset, String> {
    match platform {
        UpdatePlatform::Macos => asset_from_url(
            UpdateAssetKind::MacosZip,
            release.macos_zip.as_ref(),
            "macOS zip",
        ),
        UpdatePlatform::Windows => asset_from_url(
            UpdateAssetKind::WindowsSetup,
            release.windows_setup.as_ref(),
            "Windows setup",
        ),
        UpdatePlatform::Linux => {
            let deb = match arch {
                "aarch64" => release.linux_deb_arm64.as_ref(),
                _ => release.linux_deb_amd64.as_ref(),
            };
            if linux_system_install && let Some(deb) = deb {
                return asset_from_url(UpdateAssetKind::LinuxDeb, Some(deb), "Linux deb");
            }
            if let Some(tar) = release.linux_tar.as_ref() {
                return asset_from_url(UpdateAssetKind::LinuxTar, Some(tar), "Linux desktop tar");
            }
            asset_from_url(UpdateAssetKind::LinuxDeb, deb, "Linux desktop")
        }
    }
}

pub(crate) fn current_platform() -> UpdatePlatform {
    #[cfg(target_os = "macos")]
    {
        UpdatePlatform::Macos
    }
    #[cfg(target_os = "windows")]
    {
        UpdatePlatform::Windows
    }
    #[cfg(target_os = "linux")]
    {
        UpdatePlatform::Linux
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        UpdatePlatform::Linux
    }
}

#[cfg(target_os = "linux")]
fn directory_is_writable(directory: &Path) -> bool {
    let probe = directory.join(format!(
        ".dshr-update-write-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

#[cfg(target_os = "linux")]
fn linux_system_install() -> bool {
    let Ok(executable) = std::env::current_exe() else {
        return false;
    };
    let path = executable.to_string_lossy();
    path.starts_with("/usr/")
        || path.starts_with("/opt/")
        || !executable.parent().is_some_and(directory_is_writable)
}

#[cfg(not(target_os = "linux"))]
fn linux_system_install() -> bool {
    false
}

pub(crate) fn download_update(home: &Path, release: &Release) -> Result<PathBuf, String> {
    let asset = choose_asset(
        release,
        current_platform(),
        linux_system_install(),
        std::env::consts::ARCH,
    )?;
    let directory = home.join("updates").join(&release.version);
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    let archive = directory.join(&asset.name);
    curl_to(&asset.url, &archive)?;
    let checksums_url = release
        .checksums
        .as_deref()
        .ok_or_else(|| "release has no SHA256SUMS asset".to_owned())?;
    let sums = directory.join("SHA256SUMS");
    curl_to(checksums_url, &sums)?;
    let text = std::fs::read_to_string(&sums).map_err(|error| error.to_string())?;
    verify_checksum(&text, &asset.name, &archive)?;
    verify_release_signature(&directory, release, &text)?;
    match asset.kind {
        UpdateAssetKind::MacosZip => unpack_macos(&archive, &directory),
        UpdateAssetKind::WindowsSetup | UpdateAssetKind::LinuxDeb => Ok(archive),
        UpdateAssetKind::LinuxTar => unpack_linux(&archive, &directory),
    }
}

pub(crate) fn verify_checksum(text: &str, name: &str, archive: &Path) -> Result<(), String> {
    let expected =
        checksum_for(text, name).ok_or_else(|| format!("{name} is not listed in SHA256SUMS"))?;
    let actual = sha256_file(archive)?;
    if !actual.eq_ignore_ascii_case(&expected) {
        return Err(format!(
            "checksum mismatch for {name}: expected {expected}, got {actual}"
        ));
    }
    Ok(())
}

/// Verifies `SHA256SUMS.sig` when the release publishes it. A public key set
/// in `DSHR_UPDATE_PUBLIC_KEY` is the strong mode: the signature becomes
/// mandatory and must match that pinned key. Without a pinned key the key
/// published in the same release is used (consistency check, not authenticity).
pub(crate) fn verify_release_signature(
    directory: &Path,
    release: &Release,
    checksums: &str,
) -> Result<(), String> {
    let pinned = std::env::var("DSHR_UPDATE_PUBLIC_KEY")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if let Some(public_key) = pinned {
        dshr_sign::validate_public_key(&public_key)
            .map_err(|error| format!("signature public key: {error}"))?;
        let signature_url = release.signature.as_deref().ok_or_else(|| {
            "release has no SHA256SUMS.sig asset (DSHR_UPDATE_PUBLIC_KEY is set)".to_owned()
        })?;
        let signature_path = directory.join("SHA256SUMS.sig");
        curl_to(signature_url, &signature_path)?;
        let signature = std::fs::read_to_string(&signature_path)
            .map_err(|error| format!("signature: {error}"))?;
        return verify_checksum_signature(checksums, &signature, &public_key);
    }
    let Some(signature_url) = release.signature.as_deref() else {
        // Unsigned releases are allowed by owner decision; the checksum and
        // provenance still apply.
        return Ok(());
    };
    let public_key_url = release
        .public_key
        .as_deref()
        .ok_or_else(|| "release has SHA256SUMS.sig but no SHA256SUMS.pub".to_owned())?;
    let signature_path = directory.join("SHA256SUMS.sig");
    curl_to(signature_url, &signature_path)?;
    let public_key_path = directory.join("SHA256SUMS.pub");
    curl_to(public_key_url, &public_key_path)?;
    let signature =
        std::fs::read_to_string(&signature_path).map_err(|error| format!("signature: {error}"))?;
    let public_key = std::fs::read_to_string(&public_key_path)
        .map_err(|error| format!("signature public key: {error}"))?;
    verify_checksum_signature(checksums, &signature, public_key.trim())
}

pub(crate) fn verify_checksum_signature(
    checksums: &str,
    signature: &str,
    public_key: &str,
) -> Result<(), String> {
    dshr_sign::verify_bytes(public_key.trim(), checksums.as_bytes(), signature.trim())
        .map_err(|error| format!("signature verification failed: {error}"))
}

pub(crate) fn unpack_macos(archive: &Path, directory: &Path) -> Result<PathBuf, String> {
    let unpacked = directory.join("app");
    std::fs::create_dir_all(&unpacked).map_err(|error| error.to_string())?;
    let status = Command::new("ditto")
        .args([
            "-x",
            "-k",
            &archive.display().to_string(),
            &unpacked.display().to_string(),
        ])
        .status()
        .map_err(|error| format!("ditto: {error}"))?;
    if !status.success() {
        return Err("unzip failed".to_owned());
    }
    find_app(&unpacked).ok_or_else(|| "unpacked archive has no .app".to_owned())
}

#[allow(dead_code)]
pub(crate) fn unpack_linux(archive: &Path, directory: &Path) -> Result<PathBuf, String> {
    let unpacked = directory.join("linux");
    std::fs::create_dir_all(&unpacked).map_err(|error| error.to_string())?;
    let status = Command::new("tar")
        .args([
            "-xzf",
            &archive.display().to_string(),
            "-C",
            &unpacked.display().to_string(),
        ])
        .status()
        .map_err(|error| format!("tar: {error}"))?;
    if !status.success() {
        return Err("tar extraction failed".to_owned());
    }
    find_program_dir(&unpacked, "dshr-desktop")
        .ok_or_else(|| "unpacked Linux archive has no dshr-desktop".to_owned())
}

#[allow(dead_code)]
pub(crate) fn find_program_dir(directory: &Path, name: &str) -> Option<PathBuf> {
    if directory.join(name).is_file() {
        return Some(directory.to_path_buf());
    }
    for entry in std::fs::read_dir(directory).ok()?.flatten() {
        let path = entry.path();
        if path.is_dir()
            && let Some(found) = find_program_dir(&path, name)
        {
            return Some(found);
        }
    }
    None
}

pub(crate) fn curl_to(url: &str, destination: &Path) -> Result<(), String> {
    let status = Command::new("curl")
        .args([
            "-fsSL",
            "-H",
            "User-Agent: dshr-desktop",
            url,
            "-o",
            &destination.display().to_string(),
        ])
        .status()
        .map_err(|error| format!("curl: {error}"))?;
    if !status.success() {
        return Err(format!("download failed: {url}"));
    }
    Ok(())
}

pub(crate) fn checksum_for(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let file = parts.next()?.trim_start_matches('*');
        (file == name && hash.len() == 64).then(|| hash.to_owned())
    })
}

pub(crate) fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut file =
        std::fs::File::open(path).map_err(|error| format!("open {}: {error}", path.display()))?;
    let mut context = ring::digest::Context::new(&ring::digest::SHA256);
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("read {}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        context.update(&buffer[..read]);
    }
    let digest = context.finish();
    Ok(digest
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub(crate) fn install_downloaded_update(home: &Path) -> Result<PathBuf, String> {
    #[cfg(target_os = "macos")]
    {
        install_macos(home)
    }
    #[cfg(target_os = "windows")]
    {
        install_windows(home)
    }
    #[cfg(target_os = "linux")]
    {
        install_linux(home)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = home;
        Err("silent install is not implemented on this platform".to_owned())
    }
}

#[cfg(target_os = "macos")]
fn install_macos(home: &Path) -> Result<PathBuf, String> {
    let source = newest_downloaded_app(home)
        .ok_or_else(|| "no downloaded .app found; use Download update… first".to_owned())?;
    let executable = std::env::current_exe().map_err(|error| format!("current exe: {error}"))?;
    let target = current_app_bundle(&executable)
        .ok_or_else(|| "the app is not running from a .app bundle".to_owned())?;
    if source == target {
        return Err("downloaded app is the running app".to_owned());
    }
    let helper = home.join("updates").join("install-update.sh");
    let Some(helper_parent) = helper.parent() else {
        return Err("update helper path has no parent".to_owned());
    };
    std::fs::create_dir_all(helper_parent).map_err(|error| error.to_string())?;
    let script = "#!/bin/sh\nPID=$1\nSOURCE=$2\nTARGET=$3\nwhile kill -0 \"$PID\" 2>/dev/null; do sleep 0.2; done\nrm -rf \"$TARGET\"\ncp -R \"$SOURCE\" \"$TARGET\"\nopen \"$TARGET\"\n".to_owned();
    std::fs::write(&helper, script).map_err(|error| error.to_string())?;
    set_executable(&helper)?;
    spawn_detached(
        "sh",
        &[
            helper.display().to_string(),
            std::process::id().to_string(),
            source.display().to_string(),
            target.display().to_string(),
        ],
    )?;
    Ok(target)
}

#[cfg(any(target_os = "windows", test))]
pub(crate) const WINDOWS_INSTALL_SCRIPT: &str = r#"@echo off
setlocal
set "PID=%~1"
set "SETUP=%~2"
set "TARGET=%~3"
:wait
tasklist /FI "PID eq %PID%" 2>nul | find "%PID%" >nul
if not errorlevel 1 (
  ping -n 2 127.0.0.1 >nul
  goto wait
)
start "" /wait "%SETUP%" /S
if exist "%LOCALAPPDATA%\dshr\dshr-desktop.exe" (
  start "" "%LOCALAPPDATA%\dshr\dshr-desktop.exe"
) else (
  if exist "%TARGET%" start "" "%TARGET%"
)
"#;

#[cfg(any(target_os = "linux", test))]
pub(crate) const LINUX_INSTALL_SCRIPT: &str = r#"#!/bin/sh
PID=$1
STAGE=$2
TARGET=$3
while kill -0 "$PID" 2>/dev/null; do sleep 0.2; done
DIR=$(dirname "$TARGET")
BIN=$(basename "$TARGET")
cp "$STAGE/dshr-desktop" "$DIR/$BIN" || exit 1
chmod 755 "$DIR/$BIN"
if [ -f "$STAGE/dshr" ]; then
  cp "$STAGE/dshr" "$DIR/dshr" || exit 1
  chmod 755 "$DIR/dshr"
fi
"$TARGET"
"#;

#[cfg(target_os = "windows")]
fn install_windows(home: &Path) -> Result<PathBuf, String> {
    let setup = newest_downloaded_installer(home).ok_or_else(|| {
        "no downloaded Windows installer found; use Download update… first".to_owned()
    })?;
    let target = std::env::current_exe().map_err(|error| format!("current exe: {error}"))?;
    let helper = home.join("updates").join("install-update.cmd");
    let Some(parent) = helper.parent() else {
        return Err("update helper path has no parent".to_owned());
    };
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    std::fs::write(&helper, WINDOWS_INSTALL_SCRIPT).map_err(|error| error.to_string())?;
    spawn_detached(
        "cmd",
        &[
            "/C".to_owned(),
            helper.display().to_string(),
            std::process::id().to_string(),
            setup.display().to_string(),
            target.display().to_string(),
        ],
    )?;
    Ok(setup)
}

#[cfg(target_os = "linux")]
fn install_linux(home: &Path) -> Result<PathBuf, String> {
    let deb = newest_downloaded_deb(home);
    let bundle = newest_downloaded_linux_bundle(home);
    let choose_deb = match (&deb, &bundle) {
        (Some(deb), Some(bundle)) => modified_time(deb) >= modified_time(bundle),
        (Some(_), None) => true,
        _ => false,
    };
    if choose_deb {
        let Some(deb) = deb else {
            return Err("no downloaded .deb package found; use Download update… first".to_owned());
        };
        let status = Command::new("xdg-open")
            .arg(&deb)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("xdg-open: {error}"))?;
        std::mem::forget(status);
        return Ok(deb);
    }
    let bundle = bundle
        .ok_or_else(|| "no downloaded Linux bundle found; use Download update… first".to_owned())?;
    let target = std::env::current_exe().map_err(|error| format!("current exe: {error}"))?;
    let Some(parent) = target.parent() else {
        return Err("current executable has no parent directory".to_owned());
    };
    if !directory_is_writable(parent) {
        return Err(
            "install directory is not writable; use the .deb package for a system install"
                .to_owned(),
        );
    }
    let helper = home.join("updates").join("install-update.sh");
    let Some(helper_parent) = helper.parent() else {
        return Err("update helper path has no parent".to_owned());
    };
    std::fs::create_dir_all(helper_parent).map_err(|error| error.to_string())?;
    std::fs::write(&helper, LINUX_INSTALL_SCRIPT).map_err(|error| error.to_string())?;
    set_executable(&helper)?;
    spawn_detached(
        "sh",
        &[
            helper.display().to_string(),
            std::process::id().to_string(),
            bundle.display().to_string(),
            target.display().to_string(),
        ],
    )?;
    Ok(bundle)
}

#[cfg(unix)]
fn set_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .map_err(|error| error.to_string())
}

#[cfg(not(unix))]
#[allow(dead_code)]
fn set_executable(_path: &Path) -> Result<(), String> {
    Ok(())
}

fn spawn_detached(program: &str, args: &[String]) -> Result<(), String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // No console flash while the helper waits for the GUI app to exit.
        command.creation_flags(0x0800_0000);
    }
    let child = command
        .spawn()
        .map_err(|error| format!("spawn updater: {error}"))?;
    // Detach: the helper waits for this process to exit.
    std::mem::forget(child);
    Ok(())
}

#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn modified_time(path: &Path) -> std::time::SystemTime {
    std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .unwrap_or(std::time::UNIX_EPOCH)
}

#[cfg(any(target_os = "windows", target_os = "linux", test))]
fn newest_matching(directory: &Path, predicate: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    let entries = std::fs::read_dir(directory).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = newest_matching(&path, predicate) {
                let time = modified_time(&found);
                if best.as_ref().is_none_or(|(best_time, _)| time > *best_time) {
                    best = Some((time, found));
                }
            }
        } else if predicate(&path) {
            let time = modified_time(&path);
            if best.as_ref().is_none_or(|(best_time, _)| time > *best_time) {
                best = Some((time, path));
            }
        }
    }
    best.map(|(_, path)| path)
}

#[cfg(any(target_os = "windows", test))]
pub(crate) fn newest_downloaded_installer(home: &Path) -> Option<PathBuf> {
    newest_matching(&home.join("updates"), &|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with("-setup.exe"))
    })
}

#[cfg(any(target_os = "linux", test))]
pub(crate) fn newest_downloaded_deb(home: &Path) -> Option<PathBuf> {
    newest_matching(&home.join("updates"), &|path| {
        path.extension().and_then(|value| value.to_str()) == Some("deb")
    })
}

#[cfg(any(target_os = "linux", test))]
pub(crate) fn newest_downloaded_linux_bundle(home: &Path) -> Option<PathBuf> {
    let root = home.join("updates");
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in std::fs::read_dir(&root).ok()?.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(bundle) = find_program_dir(&path, "dshr-desktop") else {
            continue;
        };
        let time = modified_time(&bundle.join("dshr-desktop"));
        if best.as_ref().is_none_or(|(best_time, _)| time > *best_time) {
            best = Some((time, bundle));
        }
    }
    best.map(|(_, path)| path)
}

#[cfg(any(target_os = "macos", test))]
pub(crate) fn newest_downloaded_app(home: &Path) -> Option<PathBuf> {
    let root = home.join("updates");
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    let entries = std::fs::read_dir(&root).ok()?;
    for entry in entries.flatten() {
        let Some(app) = find_app(&entry.path()) else {
            continue;
        };
        let modified = std::fs::metadata(&app)
            .and_then(|metadata| metadata.modified())
            .unwrap_or(std::time::UNIX_EPOCH);
        if best.as_ref().is_none_or(|(time, _)| modified > *time) {
            best = Some((modified, app));
        }
    }
    best.map(|(_, path)| path)
}

#[cfg(any(target_os = "macos", test))]
pub(crate) fn current_app_bundle(executable: &Path) -> Option<PathBuf> {
    let mut path = executable;
    while let Some(parent) = path.parent() {
        if path.extension().and_then(|value| value.to_str()) == Some("app") {
            return Some(path.to_path_buf());
        }
        path = parent;
    }
    None
}

pub(crate) fn find_app(directory: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(directory).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) == Some("app") {
            return Some(path);
        }
        if path.is_dir()
            && let Some(found) = find_app(&path)
        {
            return Some(found);
        }
    }
    None
}

pub(crate) fn check_for_updates(channel: UpdateChannel) -> Result<Option<Release>, String> {
    let release = fetch_latest_release(channel)?;
    if is_newer(env!("CARGO_PKG_VERSION"), &release.version) {
        Ok(Some(release))
    } else {
        Ok(None)
    }
}

pub(crate) fn is_newer(current: &str, latest: &str) -> bool {
    fn version(value: &str) -> (u64, u64, u64) {
        let mut parts = value
            .trim_start_matches('v')
            .split(['.', '-', '+'])
            .take(3)
            .map(|part| part.parse().unwrap_or(0));
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    }
    version(latest) > version(current)
}
