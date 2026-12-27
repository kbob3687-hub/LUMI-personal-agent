//! User-scoped Windows DPAPI. An unreadable file is never overwritten in
//! the background. Only an explicit reset leaves the read-only state.
use super::wide_os;
use lumi::journal::Journal;
use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::*,
    Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW},
};
use zeroize::{Zeroize, Zeroizing};

fn transform(bytes: &[u8], encrypt: bool) -> Result<Zeroizing<Vec<u8>>, &'static str> {
    if bytes.is_empty() || bytes.len() > 524288 {
        return Err("记录大小异常，已停止写入。");
    }
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    // SAFETY: input is an immutable, live byte buffer. DPAPI allocates output
    // with LocalAlloc. We copy it once, clear it, and free it in this scope.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &input,
                null(),
                null(),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null_mut(),
                null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if ok == 0 || output.pbData.is_null() {
            return Err("Windows 无法保护或解锁记录，已停止写入。");
        }
        let owned = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
        let result = Zeroizing::new(owned.to_vec());
        owned.zeroize();
        LocalFree(output.pbData.cast());
        Ok(result)
    }
}

pub struct Vault {
    root: PathBuf,
    locked: bool,
}
impl Vault {
    pub fn personal() -> Result<Self, &'static str> {
        use std::os::windows::fs::MetadataExt;
        use std::path::{Component, Prefix};
        use windows_sys::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_REPARSE_POINT, GetDriveTypeW,
        };
        use windows_sys::Win32::System::WindowsProgramming::{
            DRIVE_FIXED, DRIVE_RAMDISK, DRIVE_REMOVABLE,
        };
        let local = std::env::var_os("LOCALAPPDATA").ok_or("找不到本地应用数据目录。")?;
        let root = PathBuf::from(local).join("LUMI");
        let disk = match root.components().next() {
            Some(Component::Prefix(prefix)) if root.is_absolute() => match prefix.kind() {
                Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => letter,
                _ => return Err("为避免在网络位置保存个人记录，请使用本地应用数据目录。"),
            },
            _ => return Err("本地目录路径无效。"),
        };
        let drive = [disk as u16, 58, 92, 0];
        if !matches!(
            unsafe { GetDriveTypeW(drive.as_ptr()) },
            DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_RAMDISK
        ) {
            return Err("应用数据目录不在本地磁盘上。");
        }
        if fs::symlink_metadata(&root)
            .is_ok_and(|m| m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
        {
            return Err("LUMI 的存档目录被重定向，已停止访问。");
        }
        Ok(Self::at(root))
    }
    pub fn at(root: PathBuf) -> Self {
        Self {
            root,
            locked: false,
        }
    }
    fn file(&self) -> PathBuf {
        self.root.join("life.lumi")
    }
    fn staged(&self) -> PathBuf {
        self.root.join("life.pending")
    }
    pub fn load(&mut self) -> Result<Journal, &'static str> {
        let r = self.read();
        self.locked = r.is_err();
        r
    }
    fn read(&self) -> Result<Journal, &'static str> {
        let file = self.file();
        let meta = match fs::symlink_metadata(&file) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Journal::default()),
            Err(_) => return Err("无法读取本地状态。"),
            Ok(meta) => meta,
        };
        if !meta.is_file() || meta.len() > 524288 {
            return Err("本地记录异常，未覆盖原文件。");
        }
        let encrypted = fs::read(file).map_err(|_| "无法读取本地记录。")?;
        let clear = transform(&encrypted, false)?;
        Journal::decode(&clear)
    }
    pub fn save(&self, data: &Journal) -> Result<(), &'static str> {
        if self.locked {
            return Err("记录只读，未覆盖原文件。");
        }
        let clear = Zeroizing::new(serde_json::to_vec(data).map_err(|_| "无法整理本地记录。")?);
        let encrypted = transform(&clear, true)?;
        fs::create_dir_all(&self.root).map_err(|_| "无法建立本地记录目录。")?;
        let staged = self.staged();
        unlink(&staged)?;
        let attempt = || -> Result<(), &'static str> {
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&staged)
                .map_err(|_| "无法创建本地记录。")?;
            file.write_all(&encrypted)
                .and_then(|_| file.sync_all())
                .map_err(|_| "保存失败，请检查磁盘空间。")?;
            drop(file);
            let from = wide_os(staged.as_os_str());
            let to = wide_os(self.file().as_os_str());
            // SAFETY: both paths are NUL-terminated and on the same volume.
            if unsafe {
                MoveFileExW(
                    from.as_ptr(),
                    to.as_ptr(),
                    MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
                )
            } == 0
            {
                return Err("无法替换本地记录。");
            }
            Ok(())
        };
        let r = attempt();
        if r.is_err() {
            let _ = unlink(&staged);
        }
        r
    }
    pub fn clear(&mut self) -> Result<(), &'static str> {
        unlink(&self.staged())?;
        unlink(&self.file())?;
        self.locked = false;
        Ok(())
    }
}
fn unlink(path: &Path) -> Result<(), &'static str> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => Err("无法清理本地记录，请检查文件是否被占用。"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protected_atomic_roundtrip_and_forget() {
        let dir = std::env::temp_dir().join(format!(
            "lumi-vault-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut v = Vault::at(dir.clone());
        let mut j = v.load().unwrap();
        let note = "a-unique-note-on-a-local-desktop";
        j.notes.remember(note).unwrap();
        j.learning.authorize("aaa.exe,bbb.exe").unwrap();
        v.save(&j).unwrap();
        let blob = fs::read(v.file()).unwrap();
        assert!(!String::from_utf8_lossy(&blob).contains(note));
        assert_eq!(v.load().unwrap().notes.items(), [note]);
        j.notes.clear();
        v.save(&j).unwrap();
        assert!(v.load().unwrap().notes.items().is_empty());
        assert!(!v.staged().exists());
        fs::write(v.file(), [1, 2, 3, 4]).unwrap();
        assert!(v.load().is_err());
        assert!(v.save(&j).is_err());
        assert_eq!(fs::read(v.file()).unwrap(), [1, 2, 3, 4]);
        v.clear().unwrap();
        assert!(!v.file().exists());
        fs::remove_dir(dir).unwrap();
    }
}
