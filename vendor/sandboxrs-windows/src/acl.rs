//! Atomic DACL snapshot / apply / restore for the dshr ACL journal (A-3).
//!
//! `icacls /inheritance:r` followed by three `/grant:r` calls rewrites the ACL
//! in four steps: a helper killed in between leaves the secret with an empty
//! or partly written DACL, and the original inherited ACEs are lost. This
//! module reads the whole DACL (SDDL for humans and the self-relative security
//! descriptor for an exact restore) and replaces it with one
//! `SetFileSecurityW(DACL_SECURITY_INFORMATION)` call.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Foundation::{
    CloseHandle, LocalFree, ERROR_ACCESS_DENIED, ERROR_SUCCESS, STILL_ACTIVE,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    GetSecurityDescriptorControl, GetSecurityDescriptorLength, SetFileSecurityW, ACL,
    DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_DACL_PROTECTED,
};
use windows_sys::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

/// Snapshot of a path's DACL taken before the helper changes it.
#[derive(Debug, Clone)]
pub struct DaclSnapshot {
    /// Human-readable DACL SDDL (`D:...`), including inherited ACEs as the
    /// system reports them. Stored in the journal for diagnosis/repair.
    pub sddl: String,
    /// Hex-encoded self-relative security descriptor. Restoring these bytes
    /// puts back the exact original DACL, including `SE_DACL_PROTECTED` and
    /// auto-inherited state, instead of only re-enabling inheritance.
    pub descriptor_hex: String,
    /// Whether the original DACL had inheritance disabled.
    pub protected: bool,
}

fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
    value.encode_wide().chain(std::iter::once(0)).collect()
}

fn hex_encode(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

fn hex_decode(text: &str) -> Result<Vec<u8>, String> {
    if text.len() % 2 != 0 {
        return Err("odd-length hex descriptor".into());
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks(2) {
        let high = (pair[0] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex descriptor".to_owned())?;
        let low = (pair[1] as char)
            .to_digit(16)
            .ok_or_else(|| "invalid hex descriptor".to_owned())?;
        out.push(((high << 4) | low) as u8);
    }
    Ok(out)
}

/// Read the complete DACL of `path`: SDDL, exact descriptor bytes and whether
/// inheritance was disabled. Fails closed: a path whose DACL cannot be read is
/// never modified by the caller.
pub fn snapshot_dacl(path: &Path) -> Result<DaclSnapshot, String> {
    let wide_path = wide(path.as_os_str());
    // SAFETY: every pointer passed to Win32 is a live NUL-terminated buffer or
    // an output pointer written by the API before it is read; every allocation
    // returned by the API is released with LocalFree before returning.
    unsafe {
        let mut old_dacl: *mut ACL = std::ptr::null_mut();
        let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let status = GetNamedSecurityInfoW(
            wide_path.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut old_dacl,
            std::ptr::null_mut(),
            &mut descriptor,
        );
        if status != ERROR_SUCCESS {
            return Err(format!(
                "GetNamedSecurityInfoW {}: {}",
                path.display(),
                std::io::Error::from_raw_os_error(status as i32)
            ));
        }
        if descriptor.is_null() {
            return Err(format!(
                "GetNamedSecurityInfoW {}: no security descriptor",
                path.display()
            ));
        }

        let mut sddl: windows_sys::core::PWSTR = std::ptr::null_mut();
        let mut sddl_len = 0u32;
        if ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            1,
            DACL_SECURITY_INFORMATION,
            &mut sddl,
            &mut sddl_len,
        ) == 0
        {
            let error = std::io::Error::last_os_error();
            LocalFree(descriptor);
            return Err(format!(
                "ConvertSecurityDescriptorToStringSecurityDescriptorW {}: {error}",
                path.display()
            ));
        }
        let mut len = 0usize;
        while *sddl.add(len) != 0 {
            len += 1;
        }
        let sddl_text = String::from_utf16_lossy(std::slice::from_raw_parts(sddl, len));
        LocalFree(sddl.cast());

        let length = GetSecurityDescriptorLength(descriptor) as usize;
        let bytes = std::slice::from_raw_parts(descriptor.cast::<u8>(), length).to_vec();
        let mut control = 0u16;
        let mut revision = 0u32;
        let control_ok = GetSecurityDescriptorControl(descriptor, &mut control, &mut revision);
        LocalFree(descriptor);
        if control_ok == 0 {
            return Err(format!(
                "GetSecurityDescriptorControl {}: {}",
                path.display(),
                std::io::Error::last_os_error()
            ));
        }
        Ok(DaclSnapshot {
            sddl: sddl_text,
            descriptor_hex: hex_encode(&bytes),
            protected: control & SE_DACL_PROTECTED != 0,
        })
    }
}

/// Replace the whole DACL of `path` with `sddl` in one Windows API call. The
/// SDDL is parsed first so a malformed policy never reaches the filesystem.
pub fn apply_dacl_sddl(path: &Path, sddl: &str) -> Result<(), String> {
    let wide_path = wide(path.as_os_str());
    let wide_sddl: Vec<u16> = sddl.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: see `snapshot_dacl`; the descriptor is freed before returning.
    unsafe {
        let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let mut size = 0u32;
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide_sddl.as_ptr(),
            1,
            &mut descriptor,
            &mut size,
        ) == 0
        {
            return Err(format!(
                "ConvertStringSecurityDescriptorToSecurityDescriptorW {}: {}",
                path.display(),
                std::io::Error::last_os_error()
            ));
        }
        let ok = SetFileSecurityW(wide_path.as_ptr(), DACL_SECURITY_INFORMATION, descriptor);
        let error = (ok == 0).then(std::io::Error::last_os_error);
        LocalFree(descriptor);
        match error {
            Some(error) => Err(format!("SetFileSecurityW {}: {error}", path.display())),
            None => Ok(()),
        }
    }
}

/// Put back the exact DACL captured by [`snapshot_dacl`].
pub fn restore_dacl(path: &Path, descriptor_hex: &str) -> Result<(), String> {
    let mut bytes = hex_decode(descriptor_hex)?;
    if bytes.len() < 20 {
        return Err("security descriptor too short".into());
    }
    let wide_path = wide(path.as_os_str());
    // SAFETY: `bytes` is a decoded self-relative security descriptor captured
    // from `GetNamedSecurityInfoW`; the API only reads it.
    unsafe {
        let ok = SetFileSecurityW(
            wide_path.as_ptr(),
            DACL_SECURITY_INFORMATION,
            bytes.as_mut_ptr().cast::<std::ffi::c_void>(),
        );
        if ok == 0 {
            return Err(format!(
                "SetFileSecurityW (restore) {}: {}",
                path.display(),
                std::io::Error::last_os_error()
            ));
        }
    }
    Ok(())
}

/// Whether the path's current DACL mentions `sid` (explicit or inherited).
pub fn dacl_contains_sid(path: &Path, sid: &str) -> Result<bool, String> {
    let snapshot = snapshot_dacl(path)?;
    Ok(sddl_contains_sid(&snapshot.sddl, sid))
}

/// SDDL-level check: an ACE for `sid` is a `;`-separated field ending in the
/// SID. Kept public for the dshr doctor/repair diagnostics and unit tests.
pub fn sddl_contains_sid(sddl: &str, sid: &str) -> bool {
    sddl.split('(').skip(1).any(|ace| {
        ace.trim_end_matches(')')
            .rsplit(';')
            .next()
            .is_some_and(|field| field == sid)
    })
}

/// Whether `sid` is a per-run AppContainer profile SID.
///
/// Windows formats AppContainer profile SIDs as
/// `S-1-15-2-<seven hash-derived subauthorities>` (for example
/// `S-1-15-2-924644473-178518176-2172314229-...`). They do NOT start with
/// `S-1-15-2-1-`: `S-1-15-2-1` is the well-known ALL APPLICATION PACKAGES SID
/// and `S-1-15-2-2` is ALL RESTRICTED APPLICATION PACKAGES (the fixed
/// ancestor-metadata SID, never removed). Both are single-RID SIDs and are
/// excluded here.
///
/// A per-profile AppContainer SID has exactly **seven** hash-derived numeric
/// subauthorities after `S-1-15-2-`; requiring exactly seven keeps the
/// orphan-ACE cleanup from touching the ACL of another AppContainer profile or
/// another well-known `S-1-15-2-*` SID.
pub fn is_per_run_appcontainer_sid(sid: &str) -> bool {
    let Some(rest) = sid.strip_prefix("S-1-15-2-") else {
        return false;
    };
    let parts: Vec<&str> = rest.split('-').collect();
    parts.len() == 7
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Per-run AppContainer profile SIDs present in the DACL. The fixed
/// `S-1-15-2-2` ancestor-metadata SID and `S-1-15-2-1` are intentionally
/// excluded: they are never removed by restore/repair.
pub fn sddl_appcontainer_sids(sddl: &str) -> Vec<String> {
    let mut sids: Vec<String> = sddl
        .split('(')
        .skip(1)
        .filter_map(|ace| ace.trim_end_matches(')').rsplit(';').next())
        .filter(|sid| is_per_run_appcontainer_sid(sid))
        .map(ToOwned::to_owned)
        .collect();
    sids.sort();
    sids.dedup();
    sids
}

/// Whether the process `pid` is still running. Access denied is treated as
/// alive: never steal a workspace from a helper we cannot inspect.
pub fn process_is_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    // SAFETY: the handle is closed before returning; output pointers are live.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return std::io::Error::last_os_error().raw_os_error()
                == Some(ERROR_ACCESS_DENIED as i32);
        }
        let mut code = 0u32;
        let ok = GetExitCodeProcess(handle, &mut code);
        CloseHandle(handle);
        ok != 0 && code == STILL_ACTIVE as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_per_run_sids_and_ignores_well_known_sids() {
        // Real Windows format observed on Win11 24H2: the per-profile SID has
        // seven hash-derived subauthorities after `S-1-15-2-`, no `-1-`.
        let profile =
            "S-1-15-2-924644473-178518176-2172314229-363205045-3525289221-1526345951-3223340546";
        let sddl = format!(
            "D:PAI(A;OICI;FA;;;S-1-5-21-1-2-1001)(A;OICI;FA;;;{profile})(A;OICI;RX;;;S-1-15-2-1)(A;;0x100080;;;S-1-15-2-2)"
        );
        assert_eq!(sddl_appcontainer_sids(&sddl), vec![profile.to_owned()]);
        assert!(is_per_run_appcontainer_sid(profile));
        // ALL APPLICATION PACKAGES / ALL RESTRICTED APPLICATION PACKAGES.
        assert!(!is_per_run_appcontainer_sid("S-1-15-2-1"));
        assert!(!is_per_run_appcontainer_sid("S-1-15-2-2"));
        assert!(!is_per_run_appcontainer_sid("S-1-5-21-1-2-1001"));
        assert!(!is_per_run_appcontainer_sid("S-1-15-2-"));
        // Not a 7-subauthority profile SID: must not be treated as ours.
        assert!(!is_per_run_appcontainer_sid("S-1-15-2-123-456-789"));
        assert!(!is_per_run_appcontainer_sid("S-1-15-2-1-2-3-4-5-6"));
        assert!(!is_per_run_appcontainer_sid("S-1-15-2-1-2-3-4-5-6-7-8"));
        assert!(!is_per_run_appcontainer_sid("S-1-15-2-1-2-3-4-5-6-x"));
        assert!(sddl_contains_sid(&sddl, "S-1-15-2-2"));
        assert!(!sddl_contains_sid(&sddl, "S-1-15-2-9-9-9-9"));
        assert!(sddl_contains_sid(&sddl, "S-1-5-21-1-2-1001"));
    }
}
