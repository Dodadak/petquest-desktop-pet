
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use std::collections::HashMap;
use std::path::PathBuf;

const MAGIC: &[u8] = b"PQDLC1";
const A: [u8; 32] = [0xf3, 0x4c, 0x18, 0x14, 0x3f, 0xd3, 0x6d, 0x22, 0x4b, 0xca, 0xb7, 0x40, 0x51, 0xbc, 0x38, 0xb7, 0xb4, 0xcd, 0xa1, 0xa3, 0x38, 0x0e, 0x9f, 0x65, 0x25, 0x37, 0xad, 0x37, 0xa3, 0xcc, 0x48, 0xcb];
const B: [u8; 32] = [0x92, 0xaa, 0x15, 0xb7, 0x39, 0x89, 0x93, 0xea, 0xbc, 0x72, 0xe8, 0x3b, 0xe6, 0x2d, 0xa2, 0x25, 0x48, 0xa1, 0x5f, 0x30, 0xcf, 0x28, 0xe4, 0x02, 0xef, 0x83, 0xf8, 0x47, 0x5e, 0xff, 0xf7, 0x90];

pub fn unpack(data: &[u8]) -> Option<HashMap<String, Vec<u8>>> {
    if data.len() <= MAGIC.len() + 12 + 16 || &data[..MAGIC.len()] != MAGIC {
        return None;
    }
    let key: Vec<u8> = A.iter().zip(B.iter()).map(|(a, b)| a ^ b).collect();
    let cipher = Aes256Gcm::new_from_slice(&key).ok()?;
    let nonce = Nonce::from_slice(&data[MAGIC.len()..MAGIC.len() + 12]);
    let plain = cipher.decrypt(nonce, &data[MAGIC.len() + 12..]).ok()?;
    let mut at = 0;
    let mut take = |n: usize| -> Option<&[u8]> {
        let s = plain.get(at..at + n)?;
        at += n;
        Some(s)
    };
    let count = u32::from_le_bytes(take(4)?.try_into().ok()?);
    let mut files = HashMap::new();
    for _ in 0..count {
        let nl = u16::from_le_bytes(take(2)?.try_into().ok()?) as usize;
        let name = String::from_utf8(take(nl)?.to_vec()).ok()?;
        let size = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
        files.insert(name, take(size)?.to_vec());
    }
    Some(files)
}

#[derive(Default)]
pub struct DlcFiles {
    root: Option<PathBuf>,
    pak: HashMap<String, Vec<u8>>,
}

impl DlcFiles {
    pub fn load(root: Option<PathBuf>) -> DlcFiles {
        let pak = root.as_ref().and_then(|r| std::fs::read(r.join("dlc.pak")).ok()).and_then(|d| unpack(&d)).unwrap_or_default();
        DlcFiles { root, pak }
    }

    pub fn data(&self, path: &str) -> Option<Vec<u8>> {
        self.root.as_ref().and_then(|r| std::fs::read(r.join(path)).ok()).or_else(|| self.pak.get(path).cloned())
    }

    pub fn packed_names(&self, dir: &str) -> Vec<String> {
        let prefix = format!("{dir}/");
        self.pak.keys().filter_map(|k| k.strip_prefix(&prefix).map(str::to_string)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn unpacks_mac_pak() {
        let root = Path::new("../PetQuest-Mak/DLC");
        let Ok(data) = std::fs::read(root.join("dlc.pak")) else { return };
        let files = unpack(&data).expect("맥 dlc.pak을 풀지 못함");
        assert!(!files.is_empty());
        for (name, body) in &files {
            if let Ok(orig) = std::fs::read(root.join(name)) {
                assert_eq!(&orig, body, "{name}");
            }
        }
        let mut bad = data.clone();
        let last = bad.len() - 1;
        bad[last] ^= 1;
        assert!(unpack(&bad).is_none());
    }

    #[test]
    fn loose_files_win_over_pak() {
        let dir = std::env::temp_dir().join(format!("petquest-dlc-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("toys")).unwrap();
        std::fs::write(dir.join("toys/a.json"), b"loose").unwrap();
        let mut f = DlcFiles::load(Some(dir.clone()));
        f.pak.insert("toys/a.json".into(), b"packed".to_vec());
        f.pak.insert("toys/b.json".into(), b"only-packed".to_vec());
        assert_eq!(f.data("toys/a.json").unwrap(), b"loose");
        assert_eq!(f.data("toys/b.json").unwrap(), b"only-packed");
        assert!(f.data("toys/c.json").is_none());
        std::fs::remove_dir_all(&dir).ok();
    }
}
