//! Fast non-inheritable metadata grant for ancestor directories.
//!
//! `icacls <dir> /grant ...` on Windows walks large directory trees and can
//! take minutes on a cold runner (`C:\` alone). The sandbox helper's startup
//! budget is 30 s, so grant the single non-inheritable ACE through a
//! self-relative security descriptor with `SetFileSecurityW`, which does not
//! trigger that walk.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::core::PWSTR;
use windows_sys::Win32::Foundation::{LocalFree, ERROR_SUCCESS};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, GetNamedSecurityInfoW, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    SetFileSecurityW, ACL, DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
};

/// SDDL ACE for `ALL RESTRICTED APPLICATION PACKAGES` (S-1-15-2-2) with
/// `SYNCHRONIZE | FILE_READ_ATTRIBUTES` (0x100080), non-inheritable: metadata
/// and traversal only, no listing or file reads.
const METADATA_ACE: &str = "(A;;0x100080;;;S-1-15-2-2)";

/// Adds a non-inheritable `SYNCHRONIZE | FILE_READ_ATTRIBUTES` ACE for the
/// AppContainer `ALL RESTRICTED APPLICATION PACKAGES` SID to a single
/// directory, without the tree walk `icacls` performs.
pub fn grant_ancestor_read_attributes(path: &Path) -> Result<(), String> {
    let wide_path: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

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
                "GetNamedSecurityInfoW: {}",
                std::io::Error::from_raw_os_error(status as i32)
            ));
        }

        let mut sddl: PWSTR = std::ptr::null_mut();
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
                "ConvertSecurityDescriptorToStringSecurityDescriptorW: {error}"
            ));
        }

        let mut len = 0usize;
        while *sddl.add(len) != 0 {
            len += 1;
        }
        let existing = String::from_utf16_lossy(std::slice::from_raw_parts(sddl, len));
        let new_sddl = match existing.strip_prefix("D:") {
            Some(_) if !existing.contains("NO_ACCESS_CONTROLS") => {
                format!("{existing}{METADATA_ACE}")
            }
            _ => {
                LocalFree(sddl.cast());
                LocalFree(descriptor);
                return Err(format!("unexpected DACL SDDL: {existing}"));
            }
        };
        let wide_sddl: Vec<u16> = new_sddl.encode_utf16().chain(std::iter::once(0)).collect();

        let mut new_descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        let mut new_size = 0u32;
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide_sddl.as_ptr(),
            1,
            &mut new_descriptor,
            &mut new_size,
        ) == 0
        {
            let error = std::io::Error::last_os_error();
            LocalFree(sddl.cast());
            LocalFree(descriptor);
            return Err(format!(
                "ConvertStringSecurityDescriptorToSecurityDescriptorW: {error}"
            ));
        }

        let ok = SetFileSecurityW(
            wide_path.as_ptr(),
            DACL_SECURITY_INFORMATION,
            new_descriptor,
        );
        let error = (ok == 0).then(std::io::Error::last_os_error);

        LocalFree(new_descriptor);
        LocalFree(sddl.cast());
        LocalFree(descriptor);

        match error {
            Some(error) => Err(format!("SetFileSecurityW: {error}")),
            None => Ok(()),
        }
    }
}
