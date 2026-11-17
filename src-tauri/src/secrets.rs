const SERVICE: &str = "studio.cactus.botlive";

fn user(profile: &str, key: &str) -> String {
    format!("{profile}:{key}")
}

/// Cofre padrão (keyring). No Windows, se ele recusar a gravação, o fallback
/// usa o mesmo Credential Manager com persistência local — o `keyring` fixa
/// `CRED_PERSIST_ENTERPRISE`, que falha em contas sem sessão de roaming.
pub fn get(profile: &str, key: &str) -> Result<String, String> {
    let user = user(profile, key);
    if let Ok(entry) = keyring::Entry::new(SERVICE, &user) {
        if let Ok(value) = entry.get_password() {
            return Ok(value);
        }
    }
    #[cfg(windows)]
    if let Ok(value) = winlocal::get(&user) {
        return Ok(value);
    }
    Err("Credencial não configurada. Conecte sua conta ou salve a chave nas configurações.".into())
}

pub fn set(profile: &str, key: &str, value: &str) -> Result<(), String> {
    let user = user(profile, key);
    let primary = keyring::Entry::new(SERVICE, &user).and_then(|entry| {
        if value.is_empty() {
            entry.delete_credential()
        } else {
            entry.set_password(value)
        }
    });
    if primary.is_ok() {
        return Ok(());
    }
    let primary_error = primary.err().map(|e| e.to_string()).unwrap_or_default();
    #[cfg(windows)]
    {
        let fallback = if value.is_empty() {
            winlocal::delete(&user)
        } else {
            winlocal::set(&user, value)
        };
        if fallback.is_ok() {
            return Ok(());
        }
        let fallback_error = fallback.err().unwrap_or_default();
        return Err(format!(
            "Não foi possível salvar no cofre do sistema ({primary_error}; {fallback_error})"
        ));
    }
    #[cfg(not(windows))]
    {
        let _ = primary_error;
        Err("Não foi possível salvar no cofre do sistema".into())
    }
}

pub fn clear(profile: &str) {
    for k in [
        "bot_token",
        "bot_refresh",
        "channel_token",
        "channel_refresh",
        "ai_key",
        "ai_origin",
        "client_secret",
        "discord_webhook",
        "discord_token",
        "bot_expires",
        "channel_expires",
        "obsidian_key",
        "obs_password",
        "vm_key",
        "spotify_token",
        "spotify_refresh",
        "spotify_expires",
        "pulsoid_token",
    ] {
        let _ = set(profile, k, "");
    }
}

#[cfg(windows)]
mod winlocal {
    use std::ptr;
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_NOT_FOUND, FILETIME};
    use windows_sys::Win32::Security::Credentials::{
        CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_TYPE_GENERIC,
        CRED_PERSIST_LOCAL_MACHINE,
    };

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Mesmo target_name usado pelo keyring (`user.service`), para os dois
    /// caminhos lerem e apagarem a mesma credencial.
    fn target(user: &str) -> Vec<u16> {
        wide(&format!("{user}.{}", super::SERVICE))
    }

    fn code() -> String {
        format!("Windows error {}", unsafe { GetLastError() })
    }

    pub(super) fn set(user: &str, value: &str) -> Result<(), String> {
        let mut target = target(user);
        let mut username = wide(user);
        let mut comment = wide("BotLive");
        let mut alias = wide("");
        let mut blob: Vec<u8> = value.encode_utf16().flat_map(|unit| unit.to_le_bytes()).collect();
        let mut credential = CREDENTIALW {
            Flags: 0,
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            Comment: comment.as_mut_ptr(),
            LastWritten: FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 },
            CredentialBlobSize: blob.len() as u32,
            CredentialBlob: blob.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            AttributeCount: 0,
            Attributes: ptr::null_mut(),
            TargetAlias: alias.as_mut_ptr(),
            UserName: username.as_mut_ptr(),
        };
        let ok = unsafe { CredWriteW(&credential as *const CREDENTIALW, 0) };
        blob.fill(0);
        if ok != 0 {
            Ok(())
        } else {
            Err(code())
        }
    }

    pub(super) fn get(user: &str) -> Result<String, String> {
        let target = target(user);
        let mut raw: *mut CREDENTIALW = ptr::null_mut();
        let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut raw) };
        if ok == 0 {
            return Err(code());
        }
        let credential = unsafe { *raw };
        if credential.CredentialBlobSize == 0 {
            unsafe { CredFree(raw as *mut _) };
            return Ok(String::new());
        }
        let bytes = unsafe {
            std::slice::from_raw_parts(credential.CredentialBlob, credential.CredentialBlobSize as usize)
        };
        let mut units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        let result = String::from_utf16(&units).map_err(|_| "Credencial inválida no cofre".to_string());
        units.fill(0);
        unsafe { CredFree(raw as *mut _) };
        result
    }

    pub(super) fn delete(user: &str) -> Result<(), String> {
        let target = target(user);
        let ok = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
        if ok != 0 {
            return Ok(());
        }
        let error = unsafe { GetLastError() };
        if error == ERROR_NOT_FOUND {
            Ok(())
        } else {
            Err(format!("Windows error {error}"))
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn windows_local_store_roundtrip() {
        let profile = uuid::Uuid::new_v4().to_string();
        let user = super::user(&profile, "qa_secret");
        super::winlocal::set(&user, "segredo de teste").unwrap();
        assert_eq!(super::winlocal::get(&user).unwrap(), "segredo de teste");
        super::winlocal::delete(&user).unwrap();
        assert!(super::winlocal::get(&user).is_err());
    }
}
