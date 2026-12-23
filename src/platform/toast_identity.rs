use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{E_OUTOFMEMORY, PROPERTYKEY, RPC_E_CHANGED_MODE};
use windows::Win32::Storage::FileSystem::{GetLongPathNameW, WIN32_FIND_DATAW};
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemAlloc,
    CoTaskMemFree, CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::System::Variant::VT_LPWSTR;
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    FOLDERID_Programs, IShellLinkW, KNOWN_FOLDER_FLAG, SHGetKnownFolderPath,
    SetCurrentProcessExplicitAppUserModelID,
};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, PWSTR};

const LOG: &str = "gpui_starter::toast_identity";
const SHORTCUT_NAME: &str = "gpui-starter.lnk";

// why: the windows crate ships System.AppUserModel_ID only behind an oversized feature.
const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
    pid: 5,
};

// why: the windows crate does not generate the IShellLink coclass CLSID const.
const CLSID_SHELL_LINK: GUID = GUID::from_u128(0x00021401_0000_0000_c000_000000000046);

pub fn ensure_toast_identity(app_id: &str) -> Result<(), String> {
    // why: Windows silently drops toasts whose AppUserModelID has no Start Menu shortcut.
    unsafe {
        if let Err(err) = SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(app_id)) {
            tracing::warn!(target: LOG, error = %err, "explicit process AUMID rejected");
        }
    }

    let programs = programs_dir()?;
    let exe = std::env::current_exe().map_err(|err| format!("current_exe: {err}"))?;
    ensure_shortcut_at(&programs, app_id, &exe)
}

fn programs_dir() -> Result<PathBuf, String> {
    unsafe {
        let pwstr = SHGetKnownFolderPath(&FOLDERID_Programs, KNOWN_FOLDER_FLAG(0), None)
            .map_err(|err| format!("SHGetKnownFolderPath(Programs): {err}"))?;
        let decoded = pwstr_to_string(pwstr);
        CoTaskMemFree(Some(pwstr.as_ptr().cast()));
        decoded.map(PathBuf::from)
    }
}

pub(crate) fn ensure_shortcut_at(programs: &Path, app_id: &str, exe: &Path) -> Result<(), String> {
    let shortcut = programs.join(SHORTCUT_NAME);
    with_com(|| {
        if shortcut_matches(&shortcut, app_id, exe)? {
            return Ok(());
        }
        write_shortcut(&shortcut, app_id, exe)
    })
}

fn with_com(work: impl FnOnce() -> Result<(), windows::core::Error>) -> Result<(), String> {
    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    // why: S_FALSE still needs a balancing uninit; RPC_E_CHANGED_MODE is a foreign apartment to leave alone.
    let balance = hr.is_ok();
    if !balance && hr != RPC_E_CHANGED_MODE {
        return Err(format!("CoInitializeEx: {hr}"));
    }
    let result = work();
    if balance {
        unsafe { CoUninitialize() };
    }
    result.map_err(|err| err.to_string())
}

fn shortcut_matches(
    shortcut: &Path,
    app_id: &str,
    exe: &Path,
) -> Result<bool, windows::core::Error> {
    let Ok(link) = load_shortcut(shortcut) else {
        return Ok(false);
    };

    let mut buffer = [0u16; 1024];
    let mut find_data = WIN32_FIND_DATAW::default();
    unsafe { link.GetPath(&mut buffer, &mut find_data, 0)? };
    let target = pwstr_to_string(PWSTR(buffer.as_mut_ptr()))
        .map(PathBuf::from)
        .unwrap_or_default();
    if !same_path(&target, exe) {
        return Ok(false);
    }

    let store: IPropertyStore = link.cast()?;
    let mut propvar = unsafe { store.GetValue(&PKEY_APP_USER_MODEL_ID)? };
    let aumid = propvariant_string(&propvar);
    unsafe { PropVariantClear(&mut propvar)? };
    Ok(aumid.as_deref() == Some(app_id))
}

fn load_shortcut(shortcut: &Path) -> Result<IShellLinkW, windows::core::Error> {
    let link: IShellLinkW = unsafe { CoCreateInstance(&CLSID_SHELL_LINK, None, CLSCTX_ALL)? };
    let persist: IPersistFile = link.cast()?;
    unsafe { persist.Load(&HSTRING::from(shortcut.as_os_str()), STGM_READ)? };
    Ok(link)
}

fn write_shortcut(shortcut: &Path, app_id: &str, exe: &Path) -> Result<(), windows::core::Error> {
    let link: IShellLinkW = unsafe { CoCreateInstance(&CLSID_SHELL_LINK, None, CLSCTX_ALL)? };
    let exe_path = HSTRING::from(exe.as_os_str());
    unsafe {
        link.SetPath(&exe_path)?;
        link.SetDescription(&HSTRING::from("GPUI Starter"))?;
        if let Some(dir) = exe.parent() {
            link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
        }
        link.SetIconLocation(&exe_path, 0)?;
    }

    let store: IPropertyStore = link.cast()?;
    let mut propvar = propvariant_from_str(app_id)?;
    unsafe {
        store.SetValue(&PKEY_APP_USER_MODEL_ID, &propvar)?;
        PropVariantClear(&mut propvar)?;
    }

    let persist: IPersistFile = link.cast()?;
    unsafe { persist.Save(&HSTRING::from(shortcut.as_os_str()), true)? };
    tracing::info!(
        target: LOG,
        shortcut = %shortcut.display(),
        "start-menu shortcut with toast AUMID written"
    );
    Ok(())
}

fn propvariant_from_str(text: &str) -> Result<PROPVARIANT, windows::core::Error> {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let bytes = wide.len() * std::mem::size_of::<u16>();
    let buffer = unsafe { CoTaskMemAlloc(bytes) };
    if buffer.is_null() {
        return Err(windows::core::Error::from_hresult(E_OUTOFMEMORY));
    }
    unsafe {
        std::ptr::copy_nonoverlapping(wide.as_ptr().cast::<u8>(), buffer.cast::<u8>(), bytes);
        let mut propvar = PROPVARIANT::default();
        let inner = &mut *propvar.Anonymous.Anonymous;
        inner.vt = VT_LPWSTR;
        inner.Anonymous.pwszVal = PWSTR(buffer.cast());
        Ok(propvar)
    }
}

fn propvariant_string(propvar: &PROPVARIANT) -> Option<String> {
    unsafe {
        let inner = &*propvar.Anonymous.Anonymous;
        if inner.vt != VT_LPWSTR {
            return None;
        }
        pwstr_to_string(inner.Anonymous.pwszVal).ok()
    }
}

fn pwstr_to_string(pwstr: PWSTR) -> Result<String, String> {
    let mut len = 0usize;
    unsafe {
        while *pwstr.0.add(len) != 0 {
            len += 1;
        }
        String::from_utf16(std::slice::from_raw_parts(pwstr.0, len))
            .map_err(|err| format!("non-UTF16 path: {err}"))
    }
}

// why: shell APIs persist long paths while TEMP and current_exe can be 8.3 short forms.
pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    comparable(a) == comparable(b)
}

fn comparable(path: &Path) -> String {
    let raw = path.to_string_lossy();
    match long_form(&raw) {
        Some(long) => long.to_lowercase(),
        None => raw.to_lowercase(),
    }
}

// why: GetLongPathNameW returns the needed size, null included, when the buffer is too small.
fn long_form(path: &str) -> Option<String> {
    let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    let mut buffer = [0u16; 1024];
    let len = unsafe { GetLongPathNameW(PCWSTR::from_raw(wide.as_ptr()), Some(&mut buffer)) };
    if len == 0 || len as usize >= buffer.len() {
        return None;
    }
    String::from_utf16(&buffer[..len as usize]).ok()
}

#[cfg(test)]
#[path = "toast_identity.test.rs"]
mod toast_identity_test;
