use std::path::Path;

const SERVICE: &str = "studio.cactus.botlive";

#[cfg(windows)]
static DPAPI_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Prepara o fallback criptografado no Windows. Chamado pela inicialização do
/// aplicativo; nas demais plataformas é inofensivo.
pub fn init(base: &Path) {
    #[cfg(windows)]
    {
        let _ = DPAPI_DIR.set(base.join("secrets"));
    }
    #[cfg(not(windows))]
    {
        let _ = base;
    }
}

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
    #[cfg(windows)]
    if let Ok(value) = dpapi::get(&user) {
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
        // O Credential Manager pode estar cheio (erro 8). Nesse caso, o cofre
        // de arquivo criptografado com DPAPI mantém a autorização funcional.
        let local = if value.is_empty() {
            winlocal::delete(&user)
        } else {
            winlocal::set(&user, value)
        };
        let local_error = local.err().unwrap_or_default();
        if !value.is_empty() && local_error.is_empty() {
            return Ok(());
        }
        let file = if value.is_empty() {
            dpapi::delete(&user)
        } else {
            dpapi::set(&user, value)
        };
        let file_error = file.err().unwrap_or_default();
        if file_error.is_empty() {
            return Ok(());
        }
        if value.is_empty() && local_error.is_empty() {
            return Ok(());
        }
        return Err(format!(
            "Não foi possível salvar no cofre do sistema ({primary_error}; {local_error}; {file_error})"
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

#[cfg(windows)]
mod dpapi {
    use super::DPAPI_DIR;
    use sha2::{Digest, Sha256};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::ptr;
    use windows_sys::Win32::Foundation::{GetLastError, LocalFree};
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
    };

    fn file_at(dir: &Path, user: &str) -> PathBuf {
        let mut hash = Sha256::new();
        hash.update(user.as_bytes());
        dir.join(format!("{:x}.bin", hash.finalize()))
    }

    fn dir() -> Result<&'static Path, String> {
        DPAPI_DIR
            .get()
            .map(|path| path.as_path())
            .ok_or_else(|| "Pasta do cofre local não inicializada".into())
    }

    fn blob(bytes: &mut [u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_mut_ptr() }
    }

    pub(super) fn set(user: &str, value: &str) -> Result<(), String> {
        set_at(dir()?, user, value)
    }

    pub(super) fn get(user: &str) -> Result<String, String> {
        get_at(dir()?, user)
    }

    pub(super) fn delete(user: &str) -> Result<(), String> {
        delete_at(dir()?, user)
    }

    pub(super) fn set_at(dir: &Path, user: &str, value: &str) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|_| "Não foi possível criar a pasta do cofre local")?;
        let mut input = value.as_bytes().to_vec();
        let mut input_blob = blob(&mut input);
        let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: ptr::null_mut() };
        let ok = unsafe {
            CryptProtectData(
                &input_blob,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if ok == 0 {
            input.fill(0);
            return Err(format!("Windows error {}", unsafe { GetLastError() }));
        }
        let encrypted =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
        unsafe { LocalFree(output.pbData as *mut _) };
        input.fill(0);
        let destination = file_at(dir, user);
        let temp = destination.with_extension("tmp");
        fs::write(&temp, encrypted).map_err(|_| "Não foi possível gravar o cofre local")?;
        fs::rename(&temp, &destination).map_err(|_| "Não foi possível concluir o cofre local")?;
        Ok(())
    }

    pub(super) fn get_at(dir: &Path, user: &str) -> Result<String, String> {
        let mut input = fs::read(file_at(dir, user)).map_err(|_| "Credencial local não encontrada")?;
        let mut input_blob = blob(&mut input);
        let mut output = CRYPT_INTEGER_BLOB { cbData: 0, pbData: ptr::null_mut() };
        let ok = unsafe {
            CryptUnprotectData(
                &input_blob,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if ok == 0 {
            return Err(format!("Windows error {}", unsafe { GetLastError() }));
        }
        let plain =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
        unsafe { LocalFree(output.pbData as *mut _) };
        String::from_utf8(plain).map_err(|_| "Credencial local inválida".into())
    }

    pub(super) fn delete_at(dir: &Path, user: &str) -> Result<(), String> {
        match fs::remove_file(file_at(dir, user)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err("Não foi possível apagar a credencial local".into()),
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn dpapi_file_store_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let user = "profile:qa_secret";
        super::dpapi::set_at(dir.path(), user, "segredo de teste").unwrap();
        assert_eq!(super::dpapi::get_at(dir.path(), user).unwrap(), "segredo de teste");
        super::dpapi::delete_at(dir.path(), user).unwrap();
        assert!(super::dpapi::get_at(dir.path(), user).is_err());
    }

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
